//! CPU material points with transient grid transfers and derived cell queries.

use super::Backend;
use super::BackendKind;
use crate::diagnostics::Ledger;
use crate::foundation::{Aabb, Error, Handle, Result, Vec3};
use crate::world::{Capabilities, Edit, Event, Sample};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VoxelCoord {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Debug, Clone)]
pub struct Voxel {
    pub material: Handle, // dominant (largest-mass) material
    pub density: f64,
    pub velocity: Vec3,
    pub temp_c: f64,
    pub phase_liquid: f64, // 0..1 liquid fraction
    pub porosity: f64,
    /// Per-species mass inventory (kg) in this voxel. No species is ever dropped
    /// by overwrite or merge; dominant material follows the largest entry.
    pub stock: Vec<(Handle, f64)>,
}

#[derive(Debug)]
pub struct VolumetricSparse {
    cell: f64,
    voxels: HashMap<VoxelCoord, Voxel>,
    bodies: HashMap<Handle, BodyState>,
    next_body: u32,
    body_gen: u32,
    ledger: Ledger,
    queue: Vec<Event>,
    pressure: HashMap<VoxelCoord, f64>,
    pending_fields: Vec<(Aabb, Vec3)>,
    pending_heat: Vec<(Aabb, f64)>, // watts, applied W*dt at step
    pending_source: Vec<(Aabb, Handle, f64)>, // kg/s, applied rate*dt at step
    pending_sink: Vec<(Aabb, Handle, f64)>,
    rigid_plane: Option<(Vec3, Vec3)>,
    gravity: Vec3, // arbitrary accel vector (default -z 9.81); no hard-coded axis
    particles: Vec<crate::particles::Particle>, // MPM particle state (integrated cycle)
}

#[derive(Debug, Clone)]
struct BodyState {
    pose: Vec3,
    size: Vec3,
    mass_kg: f64,
    vel: Vec3,
    push: Vec3,
    mu: f64,
    rot: Vec3,
    vel_ang: Vec3,
}

impl VolumetricSparse {
    pub fn new(cell_m: f64) -> Self {
        assert!(cell_m > 0.0);
        Self {
            cell: cell_m,
            voxels: HashMap::new(),
            bodies: HashMap::new(),
            next_body: 0,
            body_gen: 1,
            ledger: Ledger::default(),
            queue: vec![],
            pressure: HashMap::new(),
            pending_fields: vec![],
            pending_heat: vec![],
            pending_source: vec![],
            pending_sink: vec![],
            rigid_plane: None,
            gravity: Vec3::new(0.0, 0.0, -B),
            particles: vec![],
        }
    }
    pub fn voxel_count(&self) -> usize {
        self.voxels.len()
    }
    pub fn body_count(&self) -> usize {
        self.bodies.len()
    }
    pub fn body_pose(&self, h: Handle) -> Option<Vec3> {
        self.bodies.get(&h).map(|b| b.pose)
    }
    pub fn body_vel(&self, h: Handle) -> Option<Vec3> {
        self.bodies.get(&h).map(|b| b.vel)
    }
    pub fn body_rot(&self, h: Handle) -> Option<Vec3> {
        self.bodies.get(&h).map(|b| b.rot)
    }
    pub fn raw_inventory_kg(&self) -> f64 {
        self.particles.iter().map(|p| p.mass).sum()
    }
    pub fn matter_totals(&self) -> crate::diagnostics::MatterTotals {
        let mut t = crate::diagnostics::MatterTotals {
            mass_kg: 0.0,
            material_kg: HashMap::new(),
            momentum: Vec3::ZERO,
            angular_momentum: Vec3::ZERO,
            kinetic_j: 0.0,
            gravitational_j: 0.0,
            sensible_j: 0.0,
        };
        for p in &self.particles {
            t.mass_kg += p.mass;
            for &(h, m) in &p.stock {
                *t.material_kg.entry(h).or_default() += m;
            }
            let mv = p.vel.scale(p.mass);
            t.momentum = t.momentum.add(mv);
            t.angular_momentum = t.angular_momentum.add(p.pos.cross(mv));
            t.kinetic_j += 0.5 * mv.dot(p.vel);
            t.gravitational_j -= p.mass * self.gravity.dot(p.pos);
            t.sensible_j += p.mass * 4186.0 * p.temp_c;
        }
        t
    }
    pub fn pending_counts(&self) -> (usize, usize, usize, usize) {
        (
            self.pending_fields.len(),
            self.pending_heat.len(),
            self.pending_source.len(),
            self.pending_sink.len(),
        )
    }
    pub fn set_gravity(&mut self, g: Vec3) {
        self.gravity = g;
    }
    pub fn gravity(&self) -> Vec3 {
        self.gravity
    }
    pub fn particle_count(&self) -> usize {
        self.particles.len()
    }
    pub fn particles(&self) -> &[crate::particles::Particle] {
        &self.particles
    }
    pub fn step_mpm(&mut self, dt: f64) {
        self.pressure.clear();
        if self.particles.is_empty() {
            self.rebuild_voxels_from_particles();
            return;
        }
        use crate::particles::{evolve_f, g2p_vel, grid_mass, p2g, weights_and_grads};
        let mom0 = p2g(&self.particles, self.cell);
        let masses = grid_mass(&self.particles, self.cell);
        let db = crate::materials::earth_db();
        let grads: Vec<[[f64; 3]; 3]> = self
            .particles
            .iter()
            .map(|p| {
                let mut g = [[0.0; 3]; 3];
                for (node, _, grad) in weights_and_grads(p.pos, self.cell) {
                    let v = mom0[&node].scale(1.0 / masses[&node]).sub(p.vel);
                    for (row, component) in g.iter_mut().zip([v.x, v.y, v.z]) {
                        for j in 0..3 {
                            row[j] += component * grad[j];
                        }
                    }
                }
                g
            })
            .collect();
        // Evolve F, multiplicative Fe/Fp + hardening, Cauchy stress, internal force.
        let mut mom = mom0.clone();
        let mut new_fp = self.particles.iter().map(|p| p.fp).collect::<Vec<_>>();
        let mut new_pbar = self.particles.iter().map(|p| p.pbar).collect::<Vec<_>>();
        for (i, (p, grad)) in self.particles.iter().zip(grads.iter()).enumerate() {
            let f_new = evolve_f(p.f, *grad, dt);
            let fr = crate::materials::friction_for_index(&db, p.mat);
            if p.liq == 1.0 {
                continue;
            }
            let mu = (fr * 1e6).max(1e3);
            let lam = mu * 0.5;
            let y = crate::materials::yield_for_index(&db, p.mat).unwrap_or(0.0);
            let h = 0.0; // perfect plasticity until hardening is calibrated
            let (fp_new, _fe, sig, pbar_new) =
                crate::constitutive::return_mapping_mult_h(f_new, p.fp, mu, lam, y, h, p.pbar);
            new_fp[i] = fp_new;
            new_pbar[i] = pbar_new;
            // Current volume for Cauchy stress. Unregistered materials use initial cell volume.
            let rho = db
                .defs
                .iter()
                .find(|d| d.arrangement_index == Some(p.mat as usize))
                .and_then(|d| d.value("density"));
            let v_p =
                rho.map_or(self.cell.powi(3), |r| p.mass / r) * crate::constitutive::det3(f_new);
            for (node, _w, gw) in weights_and_grads(p.pos, self.cell) {
                let mut imp = [0.0; 3];
                for a in 0..3 {
                    for b in 0..3 {
                        imp[a] += sig[a][b] * gw[b];
                    }
                }
                let e = mom.entry(node).or_insert(Vec3::ZERO);
                *e = Vec3::new(
                    e.x - v_p * imp[0] * dt,
                    e.y - v_p * imp[1] * dt,
                    e.z - v_p * imp[2] * dt,
                );
            }
        }
        // G2P with stress-corrected grid momentum, then advect + commit F/Ep.
        for p in &mut self.particles {
            let v = g2p_vel(p.pos, &mom, &masses, self.cell);
            p.vel = v;
        }
        for (i, (p, grad)) in self.particles.iter_mut().zip(grads.iter()).enumerate() {
            p.f = evolve_f(p.f, *grad, dt);
            p.fp = new_fp[i];
            p.pbar = new_pbar[i];
            p.pos = p.pos.add(p.vel.scale(dt));
        }
        self.rebuild_voxels_from_particles();
    }

    fn rebuild_voxels_from_particles(&mut self) {
        let ps = &self.particles;
        let cell_vol = self.cell.powi(3);
        let mut map: HashMap<VoxelCoord, Voxel> = HashMap::new();
        for p in ps {
            let k = self.vox(p.pos);
            let e = map.entry(k).or_insert_with(|| Voxel {
                material: Handle::new(p.mat, 1),
                density: 0.0,
                velocity: Vec3::ZERO,
                temp_c: p.temp_c,
                phase_liquid: p.liq,
                porosity: p.porc,
                stock: vec![],
            });
            let m_old = e.density * cell_vol;
            e.temp_c = (e.temp_c * m_old + p.temp_c * p.mass) / (m_old + p.mass);
            e.phase_liquid = (e.phase_liquid * m_old + p.liq * p.mass) / (m_old + p.mass);
            e.porosity = (e.porosity * m_old + p.porc * p.mass) / (m_old + p.mass);
            e.velocity = e
                .velocity
                .scale(m_old)
                .add(p.vel.scale(p.mass))
                .scale(1.0 / (m_old + p.mass));
            for (h, mk) in &p.stock {
                match e.stock.iter().position(|(eh, _)| *eh == *h) {
                    Some(i) => e.stock[i].1 += *mk,
                    None => e.stock.push((*h, *mk)),
                }
            }
            // Particles without explicit stock carry mass as their material's species.
            if p.stock.is_empty() {
                let h = Handle::new(p.mat, 1);
                match e.stock.iter().position(|(eh, _)| *eh == h) {
                    Some(i) => e.stock[i].1 += p.mass,
                    None => e.stock.push((h, p.mass)),
                }
            }
            e.density = e.stock.iter().map(|(_, m)| *m).sum::<f64>() / cell_vol;
            e.material = e.stock.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
        }
        self.voxels = map;
    }
    /// Remove particles inside a region (Remove edit + Sink drain).
    fn drop_particles_in(&mut self, region: &Aabb) -> f64 {
        let mut kg = 0.0;
        self.particles.retain(|p| {
            if region.contains(p.pos) {
                kg += p.stock.iter().map(|(_, m)| *m).sum::<f64>();
                false
            } else {
                true
            }
        });
        kg
    }

    fn vox(&self, at: Vec3) -> VoxelCoord {
        VoxelCoord {
            x: (at.x / self.cell).floor() as i32,
            y: (at.y / self.cell).floor() as i32,
            z: (at.z / self.cell).floor() as i32,
        }
    }

    /// Diagnostic accessor: pressure at a position (Pa), for hydrostatic profile validation.
    pub fn pressure_at(&self, at: Vec3) -> f64 {
        self.pressure.get(&self.vox(at)).copied().unwrap_or(0.0)
    }

    /// Legacy diagnostic only. Never feed projected samples back into matter.
    pub fn project(&mut self, dt: f64) -> f64 {
        self.project_with(dt, 0.9, 200, 1e-6)
    }

    pub fn project_with(&mut self, dt: f64, omega: f64, max_iter: usize, tol: f64) -> f64 {
        if self.voxels.is_empty() {
            return 0.0;
        }
        let mut keys: Vec<VoxelCoord> = self.voxels.keys().copied().collect();
        keys.sort_by_key(|k| (k.x, k.y, k.z));
        let cell = self.cell;
        let vel = |vox: &HashMap<VoxelCoord, Voxel>, k: VoxelCoord| -> Vec3 {
            vox.get(&k).map(|v| v.velocity).unwrap_or(Vec3::ZERO)
        };
        // D (negative adjoint of backward G): (Dv)_i = Σ (v_i - v_{i+1})/dx
        let mut rhs: HashMap<VoxelCoord, f64> = HashMap::new();
        let mut max_div = 0.0f64;
        for &k in &keys {
            let s = vel(&self.voxels, k);
            let ex = vel(&self.voxels, VoxelCoord { x: k.x + 1, ..k });
            let ey = vel(&self.voxels, VoxelCoord { y: k.y + 1, ..k });
            let ez = vel(&self.voxels, VoxelCoord { z: k.z + 1, ..k });
            let div = ((s.x - ex.x) + (s.y - ey.y) + (s.z - ez.z)) / cell;
            max_div = max_div.max(div.abs());
            rhs.insert(k, div / dt);
        }
        // Variable-density weighted Jacobi: A = D M⁻¹ Dᵀ with M=rho (div by rho).
        // Missing neighbors = Neumann (zero-gradient: velocity mirrors, pressure mirrors),
        // not zero. Honestly returns post-correction divergence.
        let keys_vec = keys.clone();
        for _ in 0..max_iter {
            let old = self.pressure.clone();
            for &k in &keys {
                let mut lap = 0.0;
                let mut n = 0;
                for (dx, dy, dz) in [
                    (1, 0, 0),
                    (-1, 0, 0),
                    (0, 1, 0),
                    (0, -1, 0),
                    (0, 0, 1),
                    (0, 0, -1),
                ] {
                    let nk = VoxelCoord {
                        x: k.x + dx,
                        y: k.y + dy,
                        z: k.z + dz,
                    };
                    let q = old
                        .get(&nk)
                        .copied()
                        .unwrap_or(old.get(&k).copied().unwrap_or(0.0)); // mirror at boundary
                    lap += q;
                    n += 1;
                }
                let diag = n as f64;
                let rho_k: f64 = self
                    .voxels
                    .get(&k)
                    .map(|v| v.density.max(1.0))
                    .unwrap_or(1000.0);
                let p_star = (lap + rhs[&k] * cell * cell / rho_k) / diag;
                let prev = old.get(&k).copied().unwrap_or(0.0);
                self.pressure.insert(k, prev + omega * (p_star - prev));
            }
            let mut res = 0.0f64;
            for &k in &keys {
                let p = self.pressure.get(&k).copied().unwrap_or(0.0);
                let mut lap = 0.0;
                for (dx, dy, dz) in [
                    (1, 0, 0),
                    (-1, 0, 0),
                    (0, 1, 0),
                    (0, -1, 0),
                    (0, 0, 1),
                    (0, 0, -1),
                ] {
                    let nk = VoxelCoord {
                        x: k.x + dx,
                        y: k.y + dy,
                        z: k.z + dz,
                    };
                    lap += self.pressure.get(&nk).copied().unwrap_or(p);
                }
                let lp = (6.0 * p - lap) / (cell * cell);
                let rho_k: f64 = self
                    .voxels
                    .get(&k)
                    .map(|v| v.density.max(1.0))
                    .unwrap_or(1000.0);
                res = res.max((lp - rhs[&k] / rho_k).abs());
            }
            if res < tol {
                break;
            }
        }
        for &k in &keys_vec {
            let rho: f64 = self
                .voxels
                .get(&k)
                .map(|v| v.density.max(1.0))
                .unwrap_or(1000.0);
            let p = |a: VoxelCoord| {
                self.pressure
                    .get(&a)
                    .copied()
                    .unwrap_or(self.pressure.get(&k).copied().unwrap_or(0.0))
            };
            let g = Vec3::new(
                p(k) - p(VoxelCoord { x: k.x - 1, ..k }),
                p(k) - p(VoxelCoord { y: k.y - 1, ..k }),
                p(k) - p(VoxelCoord { z: k.z - 1, ..k }),
            )
            .scale(1.0 / cell);
            if let Some(v) = self.voxels.get_mut(&k) {
                v.velocity = v.velocity.sub(g.scale(dt / rho));
            }
        }
        // Return post-correction max divergence (can be checked, not pre-state).
        let mut after = 0.0f64;
        for &k in &keys {
            let s = self.voxels[&k].velocity;
            let gx = self
                .voxels
                .get(&VoxelCoord { x: k.x + 1, ..k })
                .map(|v| v.velocity.x)
                .unwrap_or(s.x);
            let gy = self
                .voxels
                .get(&VoxelCoord { y: k.y + 1, ..k })
                .map(|v| v.velocity.y)
                .unwrap_or(s.y);
            let gz = self
                .voxels
                .get(&VoxelCoord { z: k.z + 1, ..k })
                .map(|v| v.velocity.z)
                .unwrap_or(s.z);
            after = after.max(((s.x - gx) + (s.y - gy) + (s.z - gz)).abs() / cell);
        }
        self.rebuild_voxels_from_particles();
        let _ = max_div;
        after
    }

    /// Stationary rigid-body half-space. The normal points into the allowed region.
    pub fn set_rigid_plane(&mut self, point: Vec3, normal: Vec3) -> Result<()> {
        let n = normal.norm();
        if !point.is_finite() || !n.is_finite() || n == 0.0 {
            return Err(Error::Invalid(point));
        }
        self.rigid_plane = Some((point, normal.scale(1.0 / n)));
        Ok(())
    }
    /// Last undrained impulse, if contact actually occurred.
    pub fn contact_body(&mut self, body: Handle) -> Option<Vec3> {
        self.queue.iter().rev().find_map(|e| match e {
            Event::Contact {
                body: h, impulse, ..
            } if *h == body => Some(*impulse),
            _ => None,
        })
    }

    /// NGF fluidity routing (μ(I)+NGF). Returns cooperativity length ξ in cells.
    /// Law: I = γ̇d/√(p/ρs), ḡ = A d²∇²g - (g - g_loc)/t0. Bench-owned; kernel adopts on green.
    pub fn ngf_coop_len(_d: f64, _a: f64, _t0: f64) -> f64 {
        f64::NAN
    } // unsupported until validated

    /// Enthalpy routing: h(T,f) with latent L; Stefan front gate in validation.
    pub fn enthalpy(&self, voxel: &Voxel, latent_j_kg: f64) -> f64 {
        let cp = 4186.0; // water reference; compiler v0 per-substance
        voxel.temp_c * cp + voxel.phase_liquid * latent_j_kg
    }
}

const B: f64 = 9.81;

impl Backend for VolumetricSparse {
    fn kind(&self) -> BackendKind {
        BackendKind::VolumetricSparse
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities::volumetric_scaffold()
    }
    fn apply_edit(&mut self, e: &Edit) -> Result<()> {
        match e {
            Edit::AddMatter {
                region,
                material,
                mass_kg,
                temp_c,
                phase,
            } => {
                // Fill sparse voxels intersecting region, mass-proportional.
                let lo = region.min;
                let hi = region.max;
                if !lo.is_finite()
                    || !hi.is_finite()
                    || hi.x <= lo.x
                    || hi.y <= lo.y
                    || hi.z <= lo.z
                    || !mass_kg.is_finite()
                    || *mass_kg <= 0.0
                    || !temp_c.unwrap_or(20.0).is_finite()
                    || !(0.0..=1.0).contains(&phase.unwrap_or(1.0))
                {
                    return Err(Error::Invalid(lo));
                }
                let span = hi.sub(lo);
                let volume = span.x * span.y * span.z;
                let x0 = (lo.x / self.cell).floor() as i32;
                let x1 = (hi.x / self.cell).ceil() as i32;
                let y0 = (region.min.y / self.cell).floor() as i32;
                let y1 = (region.max.y / self.cell).ceil() as i32;
                let z0 = (region.min.z / self.cell).floor() as i32;
                let z1 = (region.max.z / self.cell).ceil() as i32;
                for x in x0..x1 {
                    for y in y0..y1 {
                        for z in z0..z1 {
                            let clip = |i: i32, l: f64, h: f64| {
                                let a = l.max(i as f64 * self.cell);
                                let b = h.min((i as f64 + 1.0) * self.cell);
                                ((a + b) * 0.5, b - a)
                            };
                            let (cx, dx) = clip(x, lo.x, hi.x);
                            let (cy, dy) = clip(y, lo.y, hi.y);
                            let (cz, dz) = clip(z, lo.z, hi.z);
                            let kg = mass_kg * (dx * dy * dz / volume);
                            if kg <= 0.0 {
                                continue;
                            }
                            let mut p = crate::particles::Particle::new(
                                kg,
                                Vec3::new(cx, cy, cz),
                                Vec3::ZERO,
                            )
                            .with_mat(material.index())
                            .with_liq(phase.unwrap_or(1.0));
                            p.stock.push((*material, kg));
                            p.temp_c = temp_c.unwrap_or(20.0);
                            self.particles.push(p);
                        }
                    }
                }
                self.rebuild_voxels_from_particles();
                self.ledger.added_kg += mass_kg;
                Ok(())
            }
            Edit::Remove { region } => {
                self.ledger.taken_kg += self.drop_particles_in(region);
                self.rebuild_voxels_from_particles();
                Ok(())
            }
            Edit::Source {
                region,
                material,
                rate_kg_s,
            } => {
                if !rate_kg_s.is_finite() || *rate_kg_s < 0.0 {
                    return Err(Error::NonFinite("rate".into()));
                }
                self.pending_source.push((*region, *material, *rate_kg_s));
                Ok(())
            }
            Edit::Sink {
                region,
                material,
                rate_kg_s,
            } => {
                if !rate_kg_s.is_finite() || *rate_kg_s < 0.0 {
                    return Err(Error::NonFinite("rate".into()));
                }
                self.pending_sink.push((*region, *material, *rate_kg_s));
                Ok(())
            }
            Edit::ForceField { region, accel } => {
                if region.min.x > region.max.x
                    || region.min.y > region.max.y
                    || region.min.z > region.max.z
                {
                    return Err(Error::Invalid(region.center()));
                }
                if !accel.is_finite() {
                    return Err(Error::NonFinite("accel".into()));
                }
                self.pending_fields.push((*region, *accel));
                Ok(())
            }
            Edit::Heat { region, watts } => {
                if !watts.is_finite() {
                    return Err(Error::NonFinite("watts".into()));
                }
                self.pending_heat.push((*region, *watts));
                Ok(())
            }
            Edit::SpawnBody {
                pose,
                size,
                mass_kg,
                mu,
            } => {
                if !pose.is_finite()
                    || !size.is_finite()
                    || size.x <= 0.0
                    || size.y <= 0.0
                    || size.z <= 0.0
                    || *mu < 0.0
                    || !mass_kg.is_finite()
                    || *mass_kg <= 0.0
                    || !mu.is_finite()
                {
                    return Err(Error::NonFinite("body".into()));
                }
                let h = Handle::new(self.next_body, self.body_gen);
                self.next_body = self.next_body.checked_add(1).ok_or(Error::Invalid(*pose))?;
                self.bodies.insert(
                    h,
                    BodyState {
                        pose: *pose,
                        size: *size,
                        mass_kg: *mass_kg,
                        vel: Vec3::ZERO,
                        push: Vec3::ZERO,
                        mu: *mu,
                        rot: Vec3::ZERO,
                        vel_ang: Vec3::ZERO,
                    },
                );
                Ok(())
            }
            Edit::SetBodyPush { body, force } => {
                if !force.is_finite() {
                    return Err(Error::Invalid(*force));
                }
                if let Some(b) = self.bodies.get_mut(body) {
                    b.push = *force;
                    Ok(())
                } else {
                    Err(Error::StaleHandle(*body))
                }
            }
            Edit::SetBodyFriction { body, mu } => {
                if *mu < 0.0 || !mu.is_finite() {
                    return Err(Error::NonFinite("mu".into()));
                }
                if let Some(b) = self.bodies.get_mut(body) {
                    b.mu = *mu;
                    Ok(())
                } else {
                    Err(Error::StaleHandle(*body))
                }
            }
            Edit::SetWeather { .. } => Ok(()),
        }
    }
    fn step(&mut self, dt: f64) -> Result<bool> {
        if !dt.is_finite() {
            return Err(Error::NonFinite("dt".into()));
        }
        if dt <= 0.0 {
            return Err(Error::Invalid(Vec3::ZERO));
        }
        self.pressure.clear();
        for (region, mat, rate) in self.pending_source.drain(..) {
            let kg = rate * dt;
            if kg == 0.0 {
                continue;
            }
            let mut p = crate::particles::Particle::new(kg, region.center(), Vec3::ZERO)
                .with_mat(mat.index());
            p.stock.push((mat, kg));
            self.particles.push(p);
            self.ledger.source_kg += kg;
        }
        for (region, mat, rate) in self.pending_sink.drain(..) {
            let mut remaining = rate * dt;
            for p in self.particles.iter_mut().filter(|p| region.contains(p.pos)) {
                if remaining <= 0.0 {
                    break;
                }
                if let Some((_, m)) = p.stock.iter_mut().find(|(h, _)| *h == mat) {
                    let kg = remaining.min(*m);
                    *m -= kg;
                    remaining -= kg;
                    self.ledger.sink_kg += kg;
                    p.stock.retain(|(_, m)| *m > 0.0);
                    p.mass = p.stock.iter().map(|(_, m)| m).sum();
                    if let Some((h, _)) = p.stock.first() {
                        p.mat = h.index();
                    }
                }
            }
        }
        self.particles.retain(|p| p.mass > 0.0);
        for (region, watts) in self.pending_heat.drain(..) {
            let mass: f64 = self
                .particles
                .iter()
                .filter(|p| region.contains(p.pos))
                .map(|p| p.mass)
                .sum();
            if mass > 0.0 {
                for p in self.particles.iter_mut().filter(|p| region.contains(p.pos)) {
                    p.temp_c += watts * dt / (4186.0 * mass);
                }
                self.ledger.heat_in_j += watts * dt;
            }
        }
        for p in &mut self.particles {
            let mut a = self.gravity;
            for (r, f) in &self.pending_fields {
                if r.contains(p.pos) {
                    a = a.add(*f);
                }
            }
            p.vel = p.vel.add(a.scale(dt));
        }
        self.pending_fields.clear();
        self.step_mpm(dt);
        let mut keys: Vec<_> = self.bodies.keys().copied().collect();
        keys.sort_by_key(|h| h.index());
        for h in keys {
            let b = self.bodies.get_mut(&h).unwrap();
            let dv = self.gravity.add(b.push.scale(1.0 / b.mass_kg)).scale(dt);
            let travel = b.vel.add(dv.scale(0.5)).scale(dt);
            b.vel = b.vel.add(dv);
            let contact = self
                .rigid_plane
                .and_then(|(point, n)| b.plane_impulse(point, n, travel));
            if let Some((impulse, stuck)) = contact {
                self.queue.push(Event::Contact {
                    body: h,
                    impulse,
                    stuck,
                });
                b.pose = b.pose.add(b.vel.scale(dt));
            } else {
                b.pose = b.pose.add(travel);
            }
            b.rot = b.rot.add(b.vel_ang.scale(dt));
        }
        Ok(self
            .particles
            .iter()
            .all(|p| p.pos.is_finite() && p.vel.is_finite()))
    }
    fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.queue)
    }
    fn point_query(&self, at: Vec3) -> Option<Sample> {
        let k = self.vox(at);
        let v = self.voxels.get(&k)?;
        Some(Sample {
            material: v.material,
            density_kg_m3: v.density,
            celsius: Some(v.temp_c),
            frozen_frac: Some(1.0 - v.phase_liquid),
            porosity: Some(v.porosity),
            velocity: Some(v.velocity),
            is_air: false,
        })
    }
    fn region_query(&self, r: Aabb) -> Vec<Sample> {
        let x0 = (r.min.x / self.cell).floor() as i32;
        let x1 = (r.max.x / self.cell).ceil() as i32;
        let y0 = (r.min.y / self.cell).floor() as i32;
        let y1 = (r.max.y / self.cell).ceil() as i32;
        let z0 = (r.min.z / self.cell).floor() as i32;
        let z1 = (r.max.z / self.cell).ceil() as i32;
        let mut out = vec![];
        for x in x0..x1 {
            for y in y0..y1 {
                for z in z0..z1 {
                    if let Some(v) = self.voxels.get(&VoxelCoord { x, y, z }) {
                        out.push(Sample {
                            material: v.material,
                            density_kg_m3: v.density,
                            celsius: Some(v.temp_c),
                            frozen_frac: Some(1.0 - v.phase_liquid),
                            porosity: Some(v.porosity),
                            velocity: Some(v.velocity),
                            is_air: false,
                        });
                    }
                }
            }
        }
        out
    }
    fn handle_alive(&self, h: Handle) -> bool {
        self.bodies.contains_key(&h)
    }
    fn inventory_kg(&self) -> f64 {
        self.raw_inventory_kg()
    }
    fn ledger(&self) -> Ledger {
        self.ledger.clone()
    }
    fn snapshot_blob(&self) -> Vec<u8> {
        let mut out = b"MBP3".to_vec();
        out.extend_from_slice(&self.cell.to_le_bytes());
        out.extend_from_slice(&self.ledger.added_kg.to_le_bytes());
        out.extend_from_slice(&self.ledger.taken_kg.to_le_bytes());
        out.extend_from_slice(&self.ledger.source_kg.to_le_bytes());
        out.extend_from_slice(&self.ledger.sink_kg.to_le_bytes());
        out.extend_from_slice(&self.ledger.heat_in_j.to_le_bytes());
        out.extend_from_slice(&self.next_body.to_le_bytes());
        out.extend_from_slice(&self.body_gen.to_le_bytes());
        out.extend_from_slice(&(self.bodies.len() as u32).to_le_bytes());
        let mut bs: Vec<(Handle, BodyState)> =
            self.bodies.iter().map(|(h, b)| (*h, b.clone())).collect();
        bs.sort_by_key(|(h, _)| h.index());
        for (h, b) in bs {
            out.extend_from_slice(&h.index().to_le_bytes());
            out.extend_from_slice(&h.generation().to_le_bytes());
            out.extend_from_slice(&b.pose.x.to_le_bytes());
            out.extend_from_slice(&b.pose.y.to_le_bytes());
            out.extend_from_slice(&b.pose.z.to_le_bytes());
            out.extend_from_slice(&b.size.x.to_le_bytes());
            out.extend_from_slice(&b.size.y.to_le_bytes());
            out.extend_from_slice(&b.size.z.to_le_bytes());
            out.extend_from_slice(&b.mass_kg.to_le_bytes());
            out.extend_from_slice(&b.vel.x.to_le_bytes());
            out.extend_from_slice(&b.vel.y.to_le_bytes());
            out.extend_from_slice(&b.vel.z.to_le_bytes());
            out.extend_from_slice(&b.push.x.to_le_bytes());
            out.extend_from_slice(&b.push.y.to_le_bytes());
            out.extend_from_slice(&b.push.z.to_le_bytes());
            out.extend_from_slice(&b.mu.to_le_bytes());
            out.extend_from_slice(&b.rot.x.to_le_bytes());
            out.extend_from_slice(&b.rot.y.to_le_bytes());
            out.extend_from_slice(&b.rot.z.to_le_bytes());
            out.extend_from_slice(&b.vel_ang.x.to_le_bytes());
            out.extend_from_slice(&b.vel_ang.y.to_le_bytes());
            out.extend_from_slice(&b.vel_ang.z.to_le_bytes());
        }
        // Authoritative particle state: mass, position, velocity, F, Fp, pbar, material, phase, thermals, stocks.
        out.extend_from_slice(&(self.particles.len() as u32).to_le_bytes());
        for p in &self.particles {
            out.extend_from_slice(&p.mass.to_le_bytes());
            out.extend_from_slice(&p.pos.x.to_le_bytes());
            out.extend_from_slice(&p.pos.y.to_le_bytes());
            out.extend_from_slice(&p.pos.z.to_le_bytes());
            out.extend_from_slice(&p.vel.x.to_le_bytes());
            out.extend_from_slice(&p.vel.y.to_le_bytes());
            out.extend_from_slice(&p.vel.z.to_le_bytes());
            for i in 0..3 {
                for j in 0..3 {
                    out.extend_from_slice(&p.f[i][j].to_le_bytes());
                }
            }
            for i in 0..3 {
                for j in 0..3 {
                    out.extend_from_slice(&p.fp[i][j].to_le_bytes());
                }
            }
            out.extend_from_slice(&p.pbar.to_le_bytes());
            out.extend_from_slice(&p.mat.to_le_bytes());
            out.extend_from_slice(&p.liq.to_le_bytes());
            out.extend_from_slice(&p.temp_c.to_le_bytes());
            out.extend_from_slice(&p.porc.to_le_bytes());
            let mut st = p.stock.clone();
            st.sort_by_key(|(h, _)| h.index());
            out.extend_from_slice(&(st.len() as u32).to_le_bytes());
            for (h, mk) in st {
                out.extend_from_slice(&h.index().to_le_bytes());
                out.extend_from_slice(&h.generation().to_le_bytes());
                out.extend_from_slice(&mk.to_le_bytes());
            }
        }
        fn vector(out: &mut Vec<u8>, v: Vec3) {
            for x in [v.x, v.y, v.z] {
                out.extend_from_slice(&x.to_le_bytes());
            }
        }
        vector(&mut out, self.gravity);
        out.push(self.rigid_plane.is_some() as u8);
        if let Some((point, normal)) = self.rigid_plane {
            vector(&mut out, point);
            vector(&mut out, normal);
        }
        for n in [
            self.pending_fields.len(),
            self.pending_heat.len(),
            self.pending_source.len(),
            self.pending_sink.len(),
        ] {
            out.extend_from_slice(&(n as u32).to_le_bytes());
        }
        for &(r, a) in &self.pending_fields {
            vector(&mut out, r.min);
            vector(&mut out, r.max);
            vector(&mut out, a);
        }
        for &(r, w) in &self.pending_heat {
            vector(&mut out, r.min);
            vector(&mut out, r.max);
            out.extend_from_slice(&w.to_le_bytes());
        }
        for &(r, h, w) in self.pending_source.iter().chain(&self.pending_sink) {
            vector(&mut out, r.min);
            vector(&mut out, r.max);
            out.extend_from_slice(&h.index().to_le_bytes());
            out.extend_from_slice(&h.generation().to_le_bytes());
            out.extend_from_slice(&w.to_le_bytes());
        }
        out
    }
    fn restore(&mut self, blob: &[u8]) -> Result<()> {
        let mut candidate = Self::new(self.cell);
        candidate.decode_state(blob)?;
        *self = candidate;
        Ok(())
    }
}
impl VolumetricSparse {
    fn decode_state(&mut self, blob: &[u8]) -> Result<()> {
        struct R<'a> {
            b: &'a [u8],
            off: usize,
        }
        impl<'a> R<'a> {
            fn u32(&mut self) -> Result<u32> {
                self.b
                    .get(self.off..self.off + 4)
                    .map(|s| {
                        let v = u32::from_le_bytes(s.try_into().unwrap());
                        self.off += 4;
                        v
                    })
                    .ok_or_else(|| Error::Snapshot("truncated".into()))
            }
            fn vector(&mut self) -> Result<Vec3> {
                Ok(Vec3::new(self.f()?, self.f()?, self.f()?))
            }
            fn region(&mut self) -> Result<Aabb> {
                Ok(Aabb::new(self.vector()?, self.vector()?))
            }
            fn f(&mut self) -> Result<f64> {
                self.b
                    .get(self.off..self.off + 8)
                    .map(|s| {
                        let v = f64::from_le_bytes(s.try_into().unwrap());
                        self.off += 8;
                        v
                    })
                    .filter(|x| x.is_finite())
                    .ok_or_else(|| Error::Snapshot("truncated".into()))
            }
        }
        if !blob.starts_with(b"MBP3") {
            return Err(Error::Snapshot("backend version".into()));
        }
        let mut r = R { b: blob, off: 4 };
        self.cell = r.f()?;
        if self.cell <= 0.0 {
            return Err(Error::Snapshot("cell".into()));
        }
        self.ledger.added_kg = r.f()?;
        self.ledger.taken_kg = r.f()?;
        self.ledger.source_kg = r.f()?;
        self.ledger.sink_kg = r.f()?;
        self.ledger.heat_in_j = r.f()?;
        self.next_body = r.u32()?;
        self.body_gen = r.u32()?.max(1);
        let nb = r.u32()? as usize;
        if nb > 256 {
            return Err(Error::Snapshot("body count absurd".into()));
        }
        self.bodies.clear();
        for _ in 0..nb {
            let h = Handle::new(r.u32()?, r.u32()?);
            let pose = Vec3::new(r.f()?, r.f()?, r.f()?);
            let size = Vec3::new(r.f()?, r.f()?, r.f()?);
            let mass_kg = r.f()?;
            let vel = Vec3::new(r.f()?, r.f()?, r.f()?);
            let push = Vec3::new(r.f()?, r.f()?, r.f()?);
            let mu = r.f()?;
            let rot = Vec3::new(r.f()?, r.f()?, r.f()?);
            let vel_ang = Vec3::new(r.f()?, r.f()?, r.f()?);
            if mass_kg <= 0.0 || mu < 0.0 || size.x <= 0.0 || size.y <= 0.0 || size.z <= 0.0 {
                return Err(Error::Snapshot("body mass".into()));
            }
            self.bodies.insert(
                h,
                BodyState {
                    pose,
                    size,
                    mass_kg,
                    vel,
                    push,
                    mu,
                    rot,
                    vel_ang,
                },
            );
            if h.index() >= self.next_body {
                return Err(Error::Snapshot("body index".into()));
            }
        }

        self.particles.clear();
        {
            let npp = r.u32()? as usize;
            if npp > 1_000_000 {
                return Err(Error::Snapshot("particle count absurd".into()));
            }
            for _ in 0..npp {
                let mass = r.f()?;
                let pos = Vec3::new(r.f()?, r.f()?, r.f()?);
                let vel = Vec3::new(r.f()?, r.f()?, r.f()?);
                let mut f = [[0.0; 3]; 3];
                for i in 0..3 {
                    for j in 0..3 {
                        f[i][j] = r.f()?;
                    }
                }
                let mut fp = [[0.0; 3]; 3];
                for i in 0..3 {
                    for j in 0..3 {
                        fp[i][j] = r.f()?;
                    }
                }
                let pbar = r.f()?;
                let mat = r.u32()?;
                let liq = r.f()?;
                let temp_c = r.f()?;
                let porc = r.f()?;
                let ns = r.u32()? as usize;
                if ns > 64 {
                    return Err(Error::Snapshot("p stock absurd".into()));
                }
                let mut stock = vec![];
                for _ in 0..ns {
                    stock.push((Handle::new(r.u32()?, r.u32()?), r.f()?));
                }
                let total: f64 = stock.iter().map(|(_, m)| m).sum();
                if mass <= 0.0
                    || !(0.0..=1.0).contains(&liq)
                    || stock.iter().any(|(_, m)| *m <= 0.0)
                    || !total.is_finite()
                    || (total - mass).abs() > 1e-12 * mass
                    || [pos.x, pos.y, pos.z]
                        .iter()
                        .any(|x| (x / self.cell).abs() > i32::MAX as f64 - 2.0)
                {
                    return Err(Error::Snapshot("particle inventory or position".into()));
                }
                let mut p = crate::particles::Particle::new(mass, pos, vel)
                    .with_mat(mat)
                    .with_liq(liq);
                p.f = f;
                p.fp = fp;
                p.pbar = pbar;
                p.temp_c = temp_c;
                p.porc = porc;
                p.stock = stock;
                self.particles.push(p);
            }
        }
        self.gravity = r.vector()?;
        match blob.get(r.off) {
            Some(0) => r.off += 1,
            Some(1) => {
                r.off += 1;
                let point = r.vector()?;
                let normal = r.vector()?;
                if (normal.norm() - 1.0).abs() > 1e-12 {
                    return Err(Error::Snapshot("plane normal".into()));
                }
                self.rigid_plane = Some((point, normal));
            }
            _ => return Err(Error::Snapshot("plane".into())),
        }
        let counts = [r.u32()?, r.u32()?, r.u32()?, r.u32()?];
        for _ in 0..counts[0] {
            self.pending_fields.push((r.region()?, r.vector()?));
        }
        for _ in 0..counts[1] {
            self.pending_heat.push((r.region()?, r.f()?));
        }
        for (list, n) in [
            (&mut self.pending_source, counts[2]),
            (&mut self.pending_sink, counts[3]),
        ] {
            for _ in 0..n {
                let region = r.region()?;
                let h = Handle::new(r.u32()?, r.u32()?);
                let rate = r.f()?;
                if rate < 0.0 {
                    return Err(Error::Snapshot("negative rate".into()));
                }
                list.push((region, h, rate));
            }
        }
        if r.off != blob.len() {
            return Err(Error::Snapshot("trailing bytes".into()));
        }
        self.rebuild_voxels_from_particles();
        Ok(())
    }
}

impl BodyState {
    // Single contact at the centroid of the supporting feature. First-order
    // speculative contact, zero restitution. No positional projection.
    fn plane_impulse(&mut self, point: Vec3, n: Vec3, travel: Vec3) -> Option<(Vec3, bool)> {
        let (sx, cx) = self.rot.x.sin_cos();
        let (sy, cy) = self.rot.y.sin_cos();
        let (sz, cz) = self.rot.z.sin_cos();
        let axes = [
            Vec3::new(cz * cy, sz * cy, -sy),
            Vec3::new(cz * sy * sx - sz * cx, sz * sy * sx + cz * cx, cy * sx),
            Vec3::new(cz * sy * cx + sz * sx, sz * sy * cx - cz * sx, cy * cx),
        ];
        let lengths = [self.size.x, self.size.y, self.size.z];
        let mut r = Vec3::ZERO;
        for (axis, l) in axes.iter().zip(lengths) {
            let d = axis.dot(n);
            if d != 0.0 {
                r = r.sub(axis.scale(0.5 * l * d.signum()));
            }
        }
        if self.pose.add(travel).add(r).sub(point).dot(n) > 0.0 {
            return None;
        }
        let mass = self.mass_kg;
        let inv_inertia = |v: Vec3| {
            let mut w = Vec3::ZERO;
            for i in 0..3 {
                let inertia =
                    mass * (lengths[(i + 1) % 3].powi(2) + lengths[(i + 2) % 3].powi(2)) / 12.0;
                w = w.add(axes[i].scale(v.dot(axes[i]) / inertia));
            }
            w
        };
        let inv_mass = |d: Vec3| 1.0 / mass + d.dot(inv_inertia(r.cross(d)).cross(r));
        let vn = self.vel.add(self.vel_ang.cross(r)).dot(n);
        if vn >= 0.0 {
            return None;
        }
        let jn = -vn / inv_mass(n);
        let normal = n.scale(jn);
        let after = self
            .vel
            .add(normal.scale(1.0 / mass))
            .add(self.vel_ang.add(inv_inertia(r.cross(normal))).cross(r));
        let slip = after.sub(n.scale(after.dot(n)));
        let speed = slip.norm();
        let mut impulse = normal;
        let mut stuck = true;
        if speed > 0.0 {
            let t = slip.scale(1.0 / speed);
            let stop = speed / inv_mass(t);
            stuck = stop <= self.mu * jn;
            impulse = normal.sub(t.scale(stop.min(self.mu * jn)));
        }
        self.vel = self.vel.add(impulse.scale(1.0 / mass));
        self.vel_ang = self.vel_ang.add(inv_inertia(r.cross(impulse)));
        Some((impulse, stuck))
    }
}

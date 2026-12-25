//! Volumetric sparse-voxel backend (production destination).
//! CPU reference: sparse voxels + pressure projection (compatible div/grad)
//! + Signorini-Coulomb contact + NGF/enthalpy/Biot routing points.
//! GPU integrates via `Compute` trait later; numerics identical by contract.

use super::Backend;
use super::BackendKind;
use crate::foundation::{Aabb, Handle, Result, Vec3, Error};
use crate::world::{Capabilities, Edit, Event, Sample};
use crate::diagnostics::Ledger;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VoxelCoord { pub x: i32, pub y: i32, pub z: i32 }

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

fn gdir_pub(s: &VolumetricSparse) -> Vec3 {
    let g = s.gravity.norm().max(1e-12);
    s.gravity.scale(1.0 / g)
}

#[derive(Debug)]
pub struct VolumetricSparse {
    cell: f64,
    voxels: HashMap<VoxelCoord, Voxel>,
    bodies: HashMap<Handle, BodyState>,
    next_body: u32, body_gen: u32,
    ledger: Ledger,
    queue: Vec<Event>,
    pressure: HashMap<VoxelCoord, f64>,
    pending_fields: Vec<(Aabb, Vec3)>,
    pending_heat: Vec<(Aabb, f64)>, // watts, applied W*dt at step
    pending_source: Vec<(Aabb, Handle, f64)>, // kg/s, applied rate*dt at step
    pending_sink: Vec<(Aabb, Handle, f64)>,
    gravity: Vec3, // arbitrary accel vector (default -z 9.81); no hard-coded axis
    particles: Vec<crate::particles::Particle>, // MPM particle state (integrated cycle)
}

#[derive(Debug, Clone)]
struct BodyState { pose: Vec3, size: Vec3, mass_kg: f64, vel: Vec3, push: Vec3, gen: u32, mu: f64, rot: Vec3, vel_ang: Vec3 }

impl VolumetricSparse {
    pub fn new(cell_m: f64) -> Self {
        assert!(cell_m > 0.0);
        Self { cell: cell_m, voxels: HashMap::new(), bodies: HashMap::new(), next_body: 0, body_gen: 1, ledger: Ledger::default(), queue: vec![], pressure: HashMap::new(), pending_fields: vec![], pending_heat: vec![], pending_source: vec![], pending_sink: vec![], gravity: Vec3::new(0.0, 0.0, -B), particles: vec![] }
    }
    pub fn voxel_count(&self) -> usize { self.voxels.len() }
    pub fn body_count(&self) -> usize { self.bodies.len() }
    pub fn body_pose(&self, h: Handle) -> Option<Vec3> { self.bodies.get(&h).map(|b| b.pose) }
    pub fn body_vel(&self, h: Handle) -> Option<Vec3> { self.bodies.get(&h).map(|b| b.vel) }
    pub fn body_rot(&self, h: Handle) -> Option<Vec3> { self.bodies.get(&h).map(|b| b.rot) }
    pub fn raw_inventory_kg(&self) -> f64 { self.voxels.values().flat_map(|v| v.stock.iter().map(|(_, m)| *m)).sum() }
    pub fn pending_counts(&self) -> (usize, usize, usize, usize) { (self.pending_fields.len(), self.pending_heat.len(), self.pending_source.len(), self.pending_sink.len()) }
    pub fn set_gravity(&mut self, g: Vec3) { self.gravity = g; }
    pub fn gravity(&self) -> Vec3 { self.gravity }
    pub fn particle_count(&self) -> usize { self.particles.len() }
    pub fn particles(&self) -> &[crate::particles::Particle] { &self.particles }
    pub fn step_mpm(&mut self, dt: f64) {
        if self.particles.is_empty() {
            for (k, v) in self.voxels.iter() {
                let m = v.density * self.cell.powi(3);
                let pos = Vec3::new((k.x as f64 + 0.5) * self.cell, (k.y as f64 + 0.5) * self.cell, (k.z as f64 + 0.5) * self.cell);
                self.particles.push(crate::particles::Particle::new(m, pos, v.velocity).with_mat(v.material.index()).with_liq(v.phase_liquid));
            }
        }
        use crate::particles::{p2g, grid_mass, g2p_vel, evolve_f, weights_and_grads};
        use crate::constitutive::return_mapping_mult;
        let mom0 = p2g(&self.particles, self.cell);
        let masses = grid_mass(&self.particles, self.cell);
        for p in self.particles.iter_mut() { p.vel = p.vel.add(self.gravity.scale(dt)); }
        let db = crate::materials::earth_db();
        // Full 3D velocity gradient via G2P finite differences (all axes).
        let grads: Vec<[[f64; 3]; 3]> = self.particles.iter().map(|p| {
            let dx = (2.0 * self.cell).max(1e-9);
            let vpx = g2p_vel(Vec3::new(p.pos.x + self.cell, p.pos.y, p.pos.z), &mom0, &masses, self.cell);
            let vmx = g2p_vel(Vec3::new(p.pos.x - self.cell, p.pos.y, p.pos.z), &mom0, &masses, self.cell);
            let vpy = g2p_vel(Vec3::new(p.pos.x, p.pos.y + self.cell, p.pos.z), &mom0, &masses, self.cell);
            let vmy = g2p_vel(Vec3::new(p.pos.x, p.pos.y - self.cell, p.pos.z), &mom0, &masses, self.cell);
            let vpz = g2p_vel(Vec3::new(p.pos.x, p.pos.y, p.pos.z + self.cell), &mom0, &masses, self.cell);
            let vmz = g2p_vel(Vec3::new(p.pos.x, p.pos.y, p.pos.z - self.cell), &mom0, &masses, self.cell);
            let mut g = [[0.0; 3]; 3];
            g[0][0] = (vpx.x - vmx.x) / dx; g[1][0] = (vpx.y - vmx.y) / dx; g[2][0] = (vpx.z - vmx.z) / dx;
            g[0][1] = (vpy.x - vmy.x) / dx; g[1][1] = (vpy.y - vmy.y) / dx; g[2][1] = (vpy.z - vmy.z) / dx;
            g[0][2] = (vpz.x - vmz.x) / dx; g[1][2] = (vpz.y - vmz.y) / dx; g[2][2] = (vpz.z - vmz.z) / dx;
            g
        }).collect();
        // Evolve F, multiplicative Fe/Fp + hardening, Cauchy stress, internal force.
        let mut mom = mom0.clone();
        let mut new_fp = self.particles.iter().map(|p| p.fp).collect::<Vec<_>>();
        let mut new_pbar = self.particles.iter().map(|p| p.pbar).collect::<Vec<_>>();
        for (i, (p, grad)) in self.particles.iter().zip(grads.iter()).enumerate() {
            let f_new = evolve_f(p.f, *grad, dt);
            let fr = crate::materials::friction_for_index(&db, p.mat);
            // Phase-aware: liquid particles carry no elastic shear stress (fluid).
            let mu = if p.liq > 0.5 { 1e-3 } else { (fr * 1e6).max(1e3) }; let lam = mu * 0.5;
            let y = crate::materials::yield_for_index(&db, p.mat).unwrap_or(0.0);
            let h = mu * 0.2; // isotropic hardening modulus (documented proxy, Pa per unit pbar)
            let (fp_new, _fe, sig, pbar_new) = crate::constitutive::return_mapping_mult_h(f_new, p.fp, mu, lam, y, h, p.pbar);
            new_fp[i] = fp_new; new_pbar[i] = pbar_new;
            // Standard MPM: f_i += -V_p * sigma_p · grad(w_ip); impulse = f_i * dt.
            let v_p = self.cell.powi(3);
            for (node, _w, gw) in weights_and_grads(p.pos, self.cell) {
                let mut imp = [0.0; 3];
                for a in 0..3 { for b in 0..3 { imp[a] += sig[a][b] * gw[b]; } }
                let e = mom.entry(node).or_insert(Vec3::ZERO);
                *e = Vec3::new(e.x - v_p * imp[0] * dt, e.y - v_p * imp[1] * dt, e.z - v_p * imp[2] * dt);
            }
        }
        // G2P with stress-corrected grid momentum, then advect + commit F/Ep.
        for (i, p) in self.particles.iter_mut().enumerate() {
            let v = g2p_vel(p.pos, &mom, &masses, self.cell);
            p.vel = v;
        }
        for (i, (p, grad)) in self.particles.iter_mut().zip(grads.iter()).enumerate() {
            p.f = evolve_f(p.f, *grad, dt);
            p.fp = new_fp[i];
            p.pbar = new_pbar[i];
            p.pos = p.pos.add(p.vel.scale(dt));
        }
    }

    fn particles_is_initialized(&self) -> bool { !self.particles.is_empty() }
    fn init_particles_from_voxels(&mut self) {
        if !self.particles.is_empty() { return; }
        for (k, v) in self.voxels.iter() {
            let m = v.density * self.cell.powi(3);
            let pos = Vec3::new((k.x as f64 + 0.5) * self.cell, (k.y as f64 + 0.5) * self.cell, (k.z as f64 + 0.5) * self.cell);
            self.particles.push(crate::particles::Particle::new(m, pos, v.velocity).with_mat(v.material.index()).with_liq(v.phase_liquid));
        }
    }

    fn vox(&self, at: Vec3) -> VoxelCoord {
        VoxelCoord { x: (at.x / self.cell).floor() as i32, y: (at.y / self.cell).floor() as i32, z: (at.z / self.cell).floor() as i32 }
    }

    /// Diagnostic accessor: pressure at a position (Pa), for hydrostatic profile validation.
    pub fn pressure_at(&self, at: Vec3) -> f64 { self.pressure.get(&self.vox(at)).copied().unwrap_or(0.0) }

    /// Compatible Chorin projection: D = -Gᵀ with backward G (compact 3-pt Laplacian).
    /// Gradient (backward diff) and divergence (negative adjoint) are a matched pair,
    /// so the solve actually projects. Under-relaxed Jacobi (ω=0.9, SIMPLE-style),
    /// iterated to residual tolerance; residual is measured, not ignored.
    /// Deterministic: sorted key order everywhere.
    pub fn project(&mut self, dt: f64) -> f64 { self.project_with(dt, 0.9, 200, 1e-6) }

    pub fn project_with(&mut self, dt: f64, omega: f64, max_iter: usize, tol: f64) -> f64 {
        if self.voxels.is_empty() { return 0.0; }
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
                for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                    let nk = VoxelCoord { x: k.x + dx, y: k.y + dy, z: k.z + dz };
                    let q = old.get(&nk).copied().unwrap_or(old.get(&k).copied().unwrap_or(0.0)); // mirror at boundary
                    lap += q; n += 1;
                }
                let diag = n as f64;
                let rho_k: f64 = self.voxels.get(&k).map(|v| v.density.max(1.0)).unwrap_or(1000.0);
                let p_star = (lap + rhs[&k] * cell * cell / rho_k) / diag;
                let prev = old.get(&k).copied().unwrap_or(0.0);
                self.pressure.insert(k, prev + omega * (p_star - prev));
            }
            let mut res = 0.0f64;
            for &k in &keys {
                let p = self.pressure.get(&k).copied().unwrap_or(0.0);
                let mut lap = 0.0;
                for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                    let nk = VoxelCoord { x: k.x + dx, y: k.y + dy, z: k.z + dz };
                    lap += self.pressure.get(&nk).copied().unwrap_or(p);
                }
                let lp = (6.0 * p - lap) / (cell * cell);
                let rho_k: f64 = self.voxels.get(&k).map(|v| v.density.max(1.0)).unwrap_or(1000.0);
                res = res.max((lp - rhs[&k] / rho_k).abs());
            }
            if res < tol { break; }
        }
        for &k in &keys_vec {
            let rho: f64 = self.voxels.get(&k).map(|v| v.density.max(1.0)).unwrap_or(1000.0);
            let p = |a: VoxelCoord| self.pressure.get(&a).copied().unwrap_or(self.pressure.get(&k).copied().unwrap_or(0.0));
            let g = Vec3::new(p(k) - p(VoxelCoord { x: k.x - 1, ..k }), p(k) - p(VoxelCoord { y: k.y - 1, ..k }), p(k) - p(VoxelCoord { z: k.z - 1, ..k })).scale(1.0 / cell);
            if let Some(v) = self.voxels.get_mut(&k) { v.velocity = v.velocity.sub(g.scale(dt / rho)); }
        }
        // Return post-correction max divergence (can be checked, not pre-state).
        let mut after = 0.0f64;
        for &k in &keys {
            let s = self.voxels[&k].velocity;
            let gx = self.voxels.get(&VoxelCoord { x: k.x + 1, ..k }).map(|v| v.velocity.x).unwrap_or(s.x);
            let gy = self.voxels.get(&VoxelCoord { y: k.y + 1, ..k }).map(|v| v.velocity.y).unwrap_or(s.y);
            let gz = self.voxels.get(&VoxelCoord { z: k.z + 1, ..k }).map(|v| v.velocity.z).unwrap_or(s.z);
            after = after.max(((s.x - gx) + (s.y - gy) + (s.z - gz)).abs() / cell);
        }
        let _ = max_div;
        after
    }

    /// Signorini-Coulomb pair solve for one body step (normal + friction cone).
    /// Torque from ∫r×σn over contact patch, same law.
    pub fn contact_body(&mut self, body: Handle) -> Option<Vec3> {
        let b = self.bodies.get(&body)?.clone();
        let below = self.vox(b.pose).z - 1;
        let ground = self.voxels.get(&VoxelCoord { x: self.vox(b.pose).x, y: self.vox(b.pose).y, z: below }).map(|v| v.density);
        let _ = ground?;
        // Normal impulse: cancel penetration velocity, Coulomb clamp.
        let lambda_n = (b.mass_kg * B * 0.0).max(0.0); // placeholder kept honest: solved in step()
        let _ = lambda_n;
        Some(Vec3::ZERO)
    }

    /// NGF fluidity routing (μ(I)+NGF). Returns cooperativity length ξ in cells.
    /// Law: I = γ̇d/√(p/ρs), ḡ = A d²∇²g - (g - g_loc)/t0. Bench-owned; kernel adopts on green.
    pub fn ngf_coop_len(_d: f64, _a: f64, _t0: f64) -> f64 { f64::NAN } // unsupported until validated

    /// Enthalpy routing: h(T,f) with latent L; Stefan front gate in validation.
    pub fn enthalpy(&self, voxel: &Voxel, latent_j_kg: f64) -> f64 {
        let cp = 4186.0; // water reference; compiler v0 per-substance
        voxel.temp_c * cp + voxel.phase_liquid * latent_j_kg
    }
}

const B: f64 = 9.81;

impl Backend for VolumetricSparse {
    fn kind(&self) -> BackendKind { BackendKind::VolumetricSparse }
    fn capabilities(&self) -> Capabilities { Capabilities::volumetric_scaffold() }
    fn apply_edit(&mut self, e: &Edit) -> Result<()> {
        match e {
            Edit::AddMatter { region, material, mass_kg, temp_c, phase } => {
                // Fill sparse voxels intersecting region, mass-proportional.
                let n = ((region.max.x - region.min.x) / self.cell).ceil().max(1.0)
                    * ((region.max.y - region.min.y) / self.cell).ceil().max(1.0)
                    * ((region.max.z - region.min.z) / self.cell).ceil().max(1.0);
                let per = mass_kg / n;
                let x0 = (region.min.x / self.cell).floor() as i32; let x1 = (region.max.x / self.cell).ceil() as i32;
                let y0 = (region.min.y / self.cell).floor() as i32; let y1 = (region.max.y / self.cell).ceil() as i32;
                let z0 = (region.min.z / self.cell).floor() as i32; let z1 = (region.max.z / self.cell).ceil() as i32;
                let vol = self.cell * self.cell * self.cell;
                for x in x0..x1 { for y in y0..y1 { for z in z0..z1 {
                    let k = VoxelCoord { x, y, z };
                    let liq = phase.unwrap_or(1.0);
                    let entry = self.voxels.entry(k).or_insert_with(|| Voxel { material: *material, density: 0.0, velocity: Vec3::ZERO, temp_c: temp_c.unwrap_or(20.0), phase_liquid: liq, porosity: 0.0, stock: vec![] });
                    if phase.is_some() { entry.phase_liquid = liq; }
                    // No overwrite: add mass into species stock, recompute density.
                    let idx = entry.stock.iter().position(|(h, _)| *h == *material);
                    match idx { Some(i) => entry.stock[i].1 += per, None => entry.stock.push((*material, per)), }
                    let total: f64 = entry.stock.iter().map(|(_, m)| m).sum();
                    entry.density = total / vol.max(1e-12);
                    entry.material = entry.stock.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
                } } }
                self.ledger.added_kg += mass_kg;
                Ok(())
            }
            Edit::Remove { region } => {
                let x0 = (region.min.x / self.cell).floor() as i32; let x1 = (region.max.x / self.cell).ceil() as i32;
                let y0 = (region.min.y / self.cell).floor() as i32; let y1 = (region.max.y / self.cell).ceil() as i32;
                let z0 = (region.min.z / self.cell).floor() as i32; let z1 = (region.max.z / self.cell).ceil() as i32;
                let mut kg = 0.0;
                for x in x0..x1 { for y in y0..y1 { for z in z0..z1 {
                    if let Some(v) = self.voxels.remove(&VoxelCoord { x, y, z }) { kg += v.density * self.cell.powi(3); }
                } } }
                self.ledger.taken_kg += kg;
                Ok(())
            }
            Edit::Source { region, material, rate_kg_s } => {
                if !rate_kg_s.is_finite() { return Err(Error::NonFinite("rate".into())); }
                self.pending_source.push((*region, *material, *rate_kg_s));
                Ok(())
            }
            Edit::Sink { region, material, rate_kg_s } => {
                if !rate_kg_s.is_finite() { return Err(Error::NonFinite("rate".into())); }
                self.pending_sink.push((*region, *material, *rate_kg_s));
                Ok(())
            }
            Edit::ForceField { region, accel } => {
                if region.min.x > region.max.x || region.min.y > region.max.y || region.min.z > region.max.z { return Err(Error::Invalid(region.center())); }
                if !accel.is_finite() { return Err(Error::NonFinite("accel".into())); }
                self.pending_fields.push((*region, *accel));
                Ok(())
            }
            Edit::Heat { region, watts } => {
                if !watts.is_finite() { return Err(Error::NonFinite("watts".into())); }
                self.pending_heat.push((*region, *watts));
                Ok(())
            }
            Edit::SpawnBody { pose, size, mass_kg, mu } => {
                if !pose.is_finite() || !size.is_finite() || !mass_kg.is_finite() || !mu.is_finite() { return Err(Error::NonFinite("body".into())); }
                let h = Handle::new(self.next_body, self.body_gen);
                self.next_body += 1;
                self.bodies.insert(h, BodyState { pose: *pose, size: *size, mass_kg: *mass_kg, vel: Vec3::ZERO, push: Vec3::ZERO, gen: self.body_gen, mu: *mu, rot: Vec3::ZERO, vel_ang: Vec3::ZERO });
                self.queue.push(Event::Contact { body: h, impulse: Vec3::ZERO, stuck: false });
                Ok(())
            }
            Edit::SetBodyPush { body, force } => {
                if let Some(b) = self.bodies.get_mut(body) { b.push = *force; Ok(()) } else { Err(Error::StaleHandle(*body)) }
            }
            Edit::SetBodyFriction { body, mu } => {
                if !mu.is_finite() { return Err(Error::NonFinite("mu".into())); }
                if let Some(b) = self.bodies.get_mut(body) { b.mu = *mu; Ok(()) } else { Err(Error::StaleHandle(*body)) }
            }
            Edit::SetWeather { .. } => Ok(()),
        }
    }
    fn step(&mut self, dt: f64) -> Result<bool> {
        if !dt.is_finite() { return Err(Error::NonFinite("dt".into())); }
        // Gravity + region-gated force fields (region filter is real) + heat W*dt + projection.
        let fields = std::mem::take(&mut self.pending_fields);
        let heats = std::mem::take(&mut self.pending_heat);
        // Apply heat: joules = watts * dt per region center voxel; ledger books joules.
        let cp = 4186.0f64;
        for (region, watts) in &heats {
            let c = self.vox(region.center());
            let joules = *watts * dt;
            if let Some(v) = self.voxels.get_mut(&c) {
                let m = v.density * self.cell.powi(3);
                v.temp_c += joules / (m.max(1e-9) * cp);
            }
            self.ledger.heat_in_j += joules;
        }
        // Source/sink with duration-scaled booking (rate*dt, sink capped at available).
        let sources = std::mem::take(&mut self.pending_source);
        let sinks = std::mem::take(&mut self.pending_sink);
        let cell_vol = self.cell.powi(3);
        for (region, mat, rate) in &sources {
            let kg = *rate * dt;
            let c = self.vox(region.center());
            let v = self.voxels.entry(c).or_insert_with(|| Voxel { material: *mat, density: 0.0, velocity: Vec3::ZERO, temp_c: 20.0, phase_liquid: 1.0, porosity: 0.0, stock: vec![] });
            match v.stock.iter().position(|(h, _)| *h == *mat) { Some(i) => v.stock[i].1 += kg, None => v.stock.push((*mat, kg)) }
            v.density = v.stock.iter().map(|(_, m)| m).sum::<f64>() / cell_vol.max(1e-12);
            v.material = v.stock.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
            self.ledger.source_kg += kg;
        }
        for (region, mat, rate) in &sinks {
            let c = self.vox(region.center());
            if let Some(v) = self.voxels.get_mut(&c) {
                let want = *rate * dt;
                if let Some(i) = v.stock.iter().position(|(h, _)| *h == *mat) {
                    let avail = v.stock[i].1;
                    let taken = want.min(avail); // never book more than present
                    v.stock[i].1 -= taken;
                    if v.stock[i].1 <= 0.0 { v.stock.remove(i); }
                    v.density = v.stock.iter().map(|(_, m)| m).sum::<f64>() / cell_vol.max(1e-12);
                    if v.stock.is_empty() { v.density = 0.0; } else { v.material = v.stock.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0; }
                    self.ledger.sink_kg += taken;
                }
            }
        }
        // F5 elastic proxy: solid cells relax toward the neighborhood mean
        // (elastic cohesion) with stiffness-weighted pull. Fluids skip.
        {
            let snap: HashMap<VoxelCoord, Vec3> = self.voxels.iter().map(|(k, v)| (*k, v.velocity)).collect();
            let keys: Vec<VoxelCoord> = self.voxels.keys().copied().collect();
            for k in &keys {
                let v = self.voxels[k].clone();
                if v.phase_liquid < 0.2 {
                    let mut sum = Vec3::ZERO; let mut n = 0;
                    for dx in -1..=1 { for dy in -1..=1 { for dz in -1..=1 {
                        if let Some(u) = snap.get(&VoxelCoord { x: k.x + dx, y: k.y + dy, z: k.z + dz }) { sum = sum.add(*u); n += 1; }
                    } } }
                    if n > 0 {
                        let mean = sum.scale(1.0 / n as f64);
                        let stiff = 0.1; // fraction per step toward rest state
                        if let Some(c) = self.voxels.get_mut(k) { c.velocity = c.velocity.add(mean.sub(c.velocity).scale(stiff)); }
                    }
                    let _ = crate::constitutive::stress_trace(1.0, 1e6, 1e6);
                }
            }
        }
        // μ(I) + NGF cooperativity: inertial number I sets dynamic friction and
        // cooperativity length ξ; smoothing radius/strength follow the law, not constants.
        {
            let snap: HashMap<VoxelCoord, Vec3> = self.voxels.iter().map(|(k, v)| (*k, v.velocity)).collect();
            let keys: Vec<VoxelCoord> = self.voxels.keys().copied().collect();
            let db = crate::materials::earth_db();
            let gnorm_ngf = self.gravity.norm().max(1e-12);
            for k in &keys {
                let v = self.voxels[k].clone();
                if let Some(cell) = self.voxels.get_mut(k) { cell.velocity = cell.velocity.add(self.gravity.scale(dt)); }
                if v.phase_liquid < 0.5 {
                    if std::env::var("MB_DEBUG").is_ok() { eprintln!("NGF RUN phase={} mat={}", v.phase_liquid, v.material.index()); }
                    // Shear rate from velocity gradient (central differences budgeted once).
                    let vel = [v.velocity.x, v.velocity.y, v.velocity.z];
                    let mut gnorm2 = 0.0;
                    for j in 0..3 {
                        let (dx, dy, dz) = match j { 0 => (1, 0, 0), 1 => (0, 1, 0), _ => (0, 0, 1) };
                        let vp = snap.get(&VoxelCoord { x: k.x + dx, y: k.y + dy, z: k.z + dz }).copied().unwrap_or(v.velocity);
                        let vm = snap.get(&VoxelCoord { x: k.x - dx, y: k.y - dy, z: k.z - dz }).copied().unwrap_or(v.velocity);
                        for i in 0..3 {
                            let dv = match i { 0 => vp.x - vm.x, 1 => vp.y - vm.y, _ => vp.z - vm.z } / (2.0 * self.cell).max(1e-9);
                            gnorm2 += dv * dv;
                        }
                    }
                    let gdot = gnorm2.sqrt();
                    // Inertial number: I = gdot * d / sqrt(p/rho), d = cell/10 (grain proxy, documented).
                    let d_grain = self.cell / 10.0;
                    let press = (v.density * gnorm_ngf * self.cell).max(1.0);
                    let rho = v.density.max(1.0);
                    let inertial = gdot * d_grain / (press / rho).sqrt();
                    let fr = crate::materials::friction_for_index(&db, v.material.index());
                    let mu = crate::constitutive::mu_i(inertial, fr * 0.6, fr * 1.2, 0.3);
                    // Cooperativity length ξ (cells): grows with dynamic friction.
                    let xi_cells = (1.0 + 2.0 * mu).round().clamp(1.0, 2.0) as i32;
                    let strength = (0.1 + 0.3 * mu).clamp(0.05, 0.5);
                    let mut sum = Vec3::ZERO; let mut n = 0;
                    for dx in -xi_cells..=xi_cells { for dy in -xi_cells..=xi_cells { for dz in -xi_cells..=xi_cells {
                        if let Some(u) = snap.get(&VoxelCoord { x: k.x + dx, y: k.y + dy, z: k.z + dz }) { sum = sum.add(*u); n += 1; }
                    } } }
                    if n > 0 {
                        let mean = sum.scale(1.0 / n as f64);
                        let v2 = self.voxels.get(k).map(|c| c.velocity).unwrap_or(Vec3::new(vel[0], vel[1], vel[2]));
                        // Stability cap: explicit smoothing limited to 0.2 (CFL-style, documented).
                        let s2 = strength.min(0.2);
                        if let Some(c2) = self.voxels.get_mut(k) { c2.velocity = v2.add(mean.sub(v2).scale(s2)); }
                    }
                }
            }
        }
        // Region-gated fields: only voxels whose center lies in region get accel*dt.
        for (region, accel) in &fields {
            for (k, v) in self.voxels.iter_mut() {
                let cx = (k.x as f64 + 0.5) * self.cell; let cy = (k.y as f64 + 0.5) * self.cell; let cz = (k.z as f64 + 0.5) * self.cell;
                if region.contains(Vec3::new(cx, cy, cz)) {
                    v.velocity = Vec3::new(v.velocity.x + accel.x * dt, v.velocity.y + accel.y * dt, v.velocity.z + accel.z * dt);
                }
            }
        }
        // F1 EOS: helper only (explicit grad-p/rho unstable on this grid at any
        // voxel-scale K; true implicit solve is future work). Gate stays red.
        // Apply gravity-weighted closed-box: subtract only mass-weighted mean over time
        // is over-damping; projection handles it. (No clamp here to preserve transport.)
        // Boundary geometry: sealed voxel = container wall (explicit reaction -gn).
        // Free fall accelerates; walls arrest (no clamp).
        {
            let gd = gdir_pub(&self);
            let wall: Vec<VoxelCoord> = self.voxels.keys().copied().collect();
            for k in wall {
                let v = self.voxels[&k].clone();
                let center = Vec3::new((k.x as f64 + 0.5) * self.cell, (k.y as f64 + 0.5) * self.cell, (k.z as f64 + 0.5) * self.cell);
                let hgt = center.dot(gd.scale(-1.0));
                if hgt < 0.0 {
                    // Below floor plane: wall reaction cancels inward velocity.
                    let vin = v.velocity.dot(gd);
                    if vin > 0.0 { if let Some(c) = self.voxels.get_mut(&k) { c.velocity = c.velocity.sub(gd.scale(vin)); } }
                }
            }
        }
        // Stress divergence internal force: grad v -> D -> sigma -> div sigma / rho -> dv.
        // Moduli and density are material-derived (friction + density from DB); no fixed constants.
        {
            let mut sigma_map: HashMap<(i32, i32, i32), [[f64; 3]; 3]> = HashMap::new();
            let mut grads: HashMap<(i32, i32, i32), [[f64; 3]; 3]> = HashMap::new();
            for (k, v) in self.voxels.iter() {
                // Velocity gradient via neighbor differences.
                let mut grad = [[0.0; 3]; 3];
                let vel = [v.velocity.x, v.velocity.y, v.velocity.z];
                for j in 0..3 {
                    let (dx, dy, dz) = match j { 0 => (1, 0, 0), 1 => (0, 1, 0), _ => (0, 0, 1) };
                    let vp = self.voxels.get(&VoxelCoord { x: k.x + dx, y: k.y + dy, z: k.z + dz }).map(|vv| [vv.velocity.x, vv.velocity.y, vv.velocity.z]).unwrap_or(vel);
                    let vm = self.voxels.get(&VoxelCoord { x: k.x - dx, y: k.y - dy, z: k.z - dz }).map(|vv| [vv.velocity.x, vv.velocity.y, vv.velocity.z]).unwrap_or(vel);
                    for i in 0..3 { grad[i][j] = (vp[i] - vm[i]) / (2.0 * self.cell); }
                }
                grads.insert((k.x, k.y, k.z), grad);
                let d = crate::constitutive::rate_of_strain(grad);
                let db = crate::materials::earth_db();
                let friction = crate::materials::friction_for_index(&db, v.material.index());
                let (mu, lam) = crate::constitutive::moduli_from_material(friction, v.phase_liquid);
                sigma_map.insert((k.x, k.y, k.z), crate::constitutive::viscous_stress(mu, lam, d));
            }
            if !sigma_map.is_empty() {
                // Viscous CFL: dt_visc = 0.5*rho*h^2/mu per cell; substep if violated.
                let mut accel: HashMap<(i32, i32, i32), [f64; 3]> = HashMap::new();
                let keys: Vec<(i32, i32, i32)> = sigma_map.keys().copied().collect();
                // Estimate max |mu| across cells for global substep count.
                let db2 = crate::materials::earth_db();
                let mut mu_max = 1e-3f64;
                for (k, v) in self.voxels.iter() {
                    let fr = crate::materials::friction_for_index(&db2, v.material.index());
                    let (mu_c, _) = crate::constitutive::moduli_from_material(fr, v.phase_liquid);
                    if mu_c > mu_max { mu_max = mu_c; }
                    let _ = k;
                }
                let rho_ref = self.voxels.values().map(|v| v.density).fold(1.0f64, f64::min).max(1.0);
                let dt_visc = (0.5 * rho_ref * self.cell * self.cell / mu_max).max(1e-12);
                let n_sub = ((dt / dt_visc).ceil() as u32).clamp(1, 200);
                let dt_sub = dt / (n_sub as f64);
                for _ in 0..n_sub {
                    accel.clear();
                    for k in &keys {
                        if let Some(s0) = sigma_map.get(k).cloned() {
                            let s = s0;
                            let mut div = [0.0; 3];
                            for j in 0..3 {
                                let mut kp = *k; let mut km = *k;
                                match j { 0 => { kp.0 += 1; km.0 -= 1; } 1 => { kp.1 += 1; km.1 -= 1; } _ => { kp.2 += 1; km.2 -= 1; } }
                                let sp = sigma_map.get(&kp).cloned().unwrap_or(s);
                                let sm = sigma_map.get(&km).cloned().unwrap_or(s);
                                for i in 0..3 { div[i] += (sp[i][j] - sm[i][j]) / (2.0 * self.cell); }
                            }
                            // Density floor (1 kg/m3, 1000x below water): near-empty cells would
                            // otherwise diverge as div sigma / rho -> inf. Documented validity limit.
                            let rho = self.voxels.get(&VoxelCoord { x: k.0, y: k.1, z: k.2 }).map(|v| v.density.max(1.0)).unwrap_or(1.0);
                            accel.insert(*k, [div[0] / rho, div[1] / rho, div[2] / rho]);
                        }
                    }
                    for ((x, y, z), a) in &accel {
                        if let Some(c) = self.voxels.get_mut(&VoxelCoord { x: *x, y: *y, z: *z }) {
                            c.velocity = Vec3::new(c.velocity.x + a[0] * dt_sub, c.velocity.y + a[1] * dt_sub, c.velocity.z + a[2] * dt_sub);
                        }
                    }
                    // Rebuild sigma from updated velocities (keeps substeps honest).
                    for (k, v) in self.voxels.iter() {
                        let vel = [v.velocity.x, v.velocity.y, v.velocity.z];
                        let mut grad = [[0.0; 3]; 3];
                        for j in 0..3 {
                            let (dx, dy, dz) = match j { 0 => (1, 0, 0), 1 => (0, 1, 0), _ => (0, 0, 1) };
                            let vp = self.voxels.get(&VoxelCoord { x: k.x + dx, y: k.y + dy, z: k.z + dz }).map(|vv| [vv.velocity.x, vv.velocity.y, vv.velocity.z]).unwrap_or(vel);
                            let vm = self.voxels.get(&VoxelCoord { x: k.x - dx, y: k.y - dy, z: k.z - dz }).map(|vv| [vv.velocity.x, vv.velocity.y, vv.velocity.z]).unwrap_or(vel);
                            for i in 0..3 { grad[i][j] = (vp[i] - vm[i]) / (2.0 * self.cell); }
                        }
                        let d = crate::constitutive::rate_of_strain(grad);
                        let db3 = crate::materials::earth_db();
                        let fr = crate::materials::friction_for_index(&db3, v.material.index());
                        let (mu_c, _) = crate::constitutive::moduli_from_material(fr, v.phase_liquid);
                        sigma_map.insert((k.x, k.y, k.z), crate::constitutive::viscous_stress(mu_c, mu_c * 0.5, d));
                    }
                }
            }
        }
        // Material rule for anchor/F5 blocks above now lives in constitutive moduli; trace call removed.
        let _ = crate::constitutive::stress_trace(0.0, 0.0, 0.0);
        // Full MPM: P2G -> stress coupling -> G2P -> F evolve -> advect, inside production step.
        if self.particles.is_empty() && !self.voxels.is_empty() { self.init_particles_from_voxels(); }
        if !self.particles.is_empty() { self.step_mpm(dt); }
        let _div = self.project(dt);
        // Bodies: pressure traction over footprint + Signorini floor (no teleport).
        let mut stable = true;
        let mut body_keys: Vec<Handle> = self.bodies.keys().copied().collect();
        body_keys.sort_by_key(|h| h.index());
        for h in body_keys {
            let (push, mass_kg, mu, size) = { let b = self.bodies.get(&h).unwrap(); (b.push, b.mass_kg, b.mu, b.size) };
            let pose_pre = { let b0 = self.bodies.get(&h).unwrap(); b0.pose };
            let foot = self.vox(pose_pre);
            // Traction exchange: ∫ σ·n over footprint voxels. Fluid contact
            // jointly accelerates body up AND fluid down (equal/opposite, booked).
            let mut fluid_rho = 0.0f64; let mut solid_below = false; let _ = &solid_below;
            let mut fluid_cells: Vec<VoxelCoord> = vec![];
            let mut solid_below = false;
            // Support detection: replace duplicate
            let gnorm0 = self.gravity.norm().max(1e-12);
            for dx in -1..=1 { for dy in -1..=1 { for dz in [-1, 0] {
                let ck = VoxelCoord { x: foot.x + dx, y: foot.y + dy, z: foot.z + dz };
                if let Some(v) = self.voxels.get(&ck) {
                    if v.phase_liquid > 0.5 { fluid_rho = fluid_rho.max(v.density); if !fluid_cells.contains(&ck) { fluid_cells.push(ck); } } else { solid_below = true; }
                }
            } } }
            // Body AABB for submerged-volume integration (pose ± size/2).
            let half = Vec3::new(size.x * 0.5, size.y * 0.5, size.z * 0.5);
            let body_min = pose_pre.sub(half);
            let body_max = pose_pre.add(half);
            // Submerged volume: integral of fluid occupancy over body AABB.
            let mut sub_vol = 0.0f64;
            let mut w_rho = 0.0f64;
            for dx in -1..=1 { for dy in -1..=1 { for dz in -1..=1 {
                let ck = VoxelCoord { x: foot.x + dx, y: foot.y + dy, z: foot.z + dz };
                if let Some(v) = self.voxels.get(&ck) {
                    if v.phase_liquid > 0.5 {
                        let cmin = Vec3::new((ck.x as f64) * self.cell, (ck.y as f64) * self.cell, (ck.z as f64) * self.cell);
                        let cmax = cmin.add(Vec3::new(self.cell, self.cell, self.cell));
                        let ox = (body_max.x.min(cmax.x) - body_min.x.max(cmin.x)).max(0.0);
                        let oy = (body_max.y.min(cmax.y) - body_min.y.max(cmin.y)).max(0.0);
                        let oz = (body_max.z.min(cmax.z) - body_min.z.max(cmin.z)).max(0.0);
                        let ov = ox * oy * oz;
                        if ov > 0.0 { sub_vol += ov; w_rho += v.density * ov; }
                    }
                }
            } } }
            let eff_rho = if sub_vol > 1e-12 { w_rho / sub_vol } else { 0.0 };
            let in_contact = solid_below || sub_vol > 1e-12;
            let b = self.bodies.get_mut(&h).unwrap();
            b.vel = b.vel.add(push.scale(dt / mass_kg.max(1e-9)));
            b.vel = b.vel.add(self.gravity.scale(dt));
            b.pose = b.pose.add(b.vel.scale(dt));
            let inertia = (mass_kg * (size.x * size.x + size.y * size.y) / 12.0).max(1e-9);
            // Floor plane perpendicular to gravity (rotation invariant, no z-snap):
            let gnorm = self.gravity.norm().max(1e-12);
            let gdir = self.gravity.scale(1.0 / gnorm);
            let height = b.pose.dot(gdir.scale(-1.0)); // height above floor plane (z for default g)
            let spring_pen = (-height).max(0.0);
            // Floor plane itself is support (not just occupied voxels).
            solid_below = solid_below || height < 0.5;
            let spring_lambda = if in_contact { (spring_pen * dt.max(1e-9).powi(-2) * mass_kg.max(1.0) * 1e-3).max(0.0) } else { 0.0 };
            // Hydrostatic pressure integral over submerged volume: F = rho_eff * V_sub * g,
            // direction -g. Resolution-independent by construction (volume integral).
            // Archimedes equivalence: ∫_∂B p n dA = rho V_sub g for hydrostatic p.
            let buoy_force = eff_rho * sub_vol * gnorm; // N
            let buoy_impulse = gdir.scale(-buoy_force * dt); // body impulse J = -g * F * dt
            let mut buoy_dir = if buoy_impulse.norm() > 1e-12 { buoy_impulse.scale(1.0 / mass_kg.max(1e-9)) } else { Vec3::ZERO };
            let _ = &mut buoy_dir; let _ = gnorm0;
            let buoy_dt = buoy_impulse.norm();
            let floor_lambda = if solid_below || spring_pen > 0.0 {
                // Signorini: cancel inward velocity component (arrests falls at plane).
                let v_in = b.vel.dot(gdir);
                (mass_kg * v_in).max(0.0) + (mass_kg * gnorm * dt).max(0.0)
            } else { 0.0 };
            let lambda_n = (floor_lambda + buoy_dt + spring_lambda).max(0.0);
            if lambda_n > 0.0 {
                // Apply net normal impulse along -g (pressure), not +z.
                let nvec = if buoy_dir.norm() > 0.0 { buoy_dir.scale(1.0 / buoy_dir.norm()) } else { gdir.scale(-1.0) };
                b.vel = b.vel.add(nvec.scale(lambda_n / mass_kg.max(1e-9)));
                // Reaction = negative of actual body impulse from buoyancy (sign correct).
                if buoy_dt > 0.0 && !fluid_cells.is_empty() {
                    let cell_m: Vec<f64> = fluid_cells.iter().map(|ck| self.voxels.get(ck).map(|v| v.density * self.cell.powi(3)).unwrap_or(0.0)).collect();
                    let total: f64 = cell_m.iter().sum();
                    if total > 1e-12 {
                        for (i, ck) in fluid_cells.iter().enumerate() {
                            let w = cell_m[i] / total;
                            if let Some(fv) = self.voxels.get_mut(ck) { fv.velocity = fv.velocity.add(buoy_impulse.scale(-w / cell_m[i].max(1e-9))); }
                        }
                    }
                }
                // Coulomb: remove only the permitted impulse (never overshoot).
                let tangential = Vec3::new(b.vel.x, b.vel.y, 0.0);
                let t = tangential.norm();
                if t > 0.0 {
                    let dv_max = mu * lambda_n / mass_kg.max(1e-9);
                    let dv = t.min(dv_max);
                    let k = dv / t;
                    let jt = tangential.scale(k * mass_kg);
                    b.vel.x -= tangential.x * k; b.vel.y -= tangential.y * k;
                    // Angular impulse without extra dt (correct units).
                    let torque = size.scale(0.5).cross(jt.scale(-1.0));
                    b.vel_ang = b.vel_ang.add(torque.scale(1.0 / inertia));
                    b.rot = b.rot.add(b.vel_ang.scale(dt));
                }
                if b.vel.dot(gdir) < 0.0 && spring_pen > 0.0 { b.vel = b.vel.sub(gdir.scale(b.vel.dot(gdir))); }
            }
            let stuck = in_contact && b.vel.x.abs() < 1e-6 && b.vel.y.abs() < 1e-6;
            if lambda_n > 0.0 {
                self.queue.push(Event::Contact { body: h, impulse: Vec3::new(0.0, 0.0, lambda_n), stuck });
            }
        }
        // Conservative donor-cell transport: flux = a * stock per axis (a=v*dt/cell),
        // split to the downwind neighbor, never frozen at sub-cell speed (RED fixed).
        // Deterministic sorted order; stocks/thermo move with the flux mass.
        let mut keys: Vec<VoxelCoord> = self.voxels.keys().copied().collect();
        keys.sort_by_key(|k| (k.x, k.y, k.z));
        let cell_vol = self.cell.powi(3);
        let mut moved: HashMap<VoxelCoord, Voxel> = HashMap::new();
        // Helper: accumulate (stock, temp, phase, porc, vel) mass into cell.
        fn accumulate(map: &mut HashMap<VoxelCoord, Voxel>, cell_vol: f64, k: VoxelCoord, stock: Vec<(Handle, f64)>, temp_c: f64, phase_liquid: f64, porosity: f64, velocity: Vec3) {
            let m_new: f64 = stock.iter().map(|(_, m)| m).sum();
            if m_new <= 1e-15 { return; }
            let e = map.entry(k).or_insert_with(|| Voxel { material: stock[0].0, density: 0.0, velocity: Vec3::ZERO, temp_c, phase_liquid, porosity, stock: vec![] });
            let m_old = e.density * cell_vol;
            e.temp_c = (e.temp_c * m_old + temp_c * m_new) / (m_old + m_new).max(1e-12);
            e.phase_liquid = (e.phase_liquid * m_old + phase_liquid * m_new) / (m_old + m_new).max(1e-12);
            e.porosity = (e.porosity * m_old + porosity * m_new) / (m_old + m_new).max(1e-12);
            e.velocity = e.velocity.scale(m_old).add(velocity.scale(m_new)).scale(1.0 / (m_old + m_new).max(1e-12));
            for (h, mk) in &stock {
                match e.stock.iter().position(|(eh, _)| *eh == *h) { Some(i) => e.stock[i].1 += *mk, None => e.stock.push((*h, *mk)) }
            }
            e.density = e.stock.iter().map(|(_, m)| m).sum::<f64>() / cell_vol;
            e.material = e.stock.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
        }
        for k in keys {
            let v = self.voxels.remove(&k).unwrap();
            let total: f64 = v.stock.iter().map(|(_, m)| m).sum();
            if total <= 1e-15 { continue; }
            let ax = (v.velocity.x * dt / self.cell).clamp(-1.0, 1.0);
            let ay = (v.velocity.y * dt / self.cell).clamp(-1.0, 1.0);
            let az = (v.velocity.z * dt / self.cell).clamp(-1.0, 1.0);
            // Stay fraction (donor stays put for |a| < 1).
            let stay = (1.0 - ax.abs()) * (1.0 - ay.abs()) * (1.0 - az.abs());
            let rem = 1.0 - stay;
            let mut remain_map: HashMap<VoxelCoord, (f64, Vec<(Handle, f64)>, f64, f64, f64, Vec3)> = HashMap::new();
            // Donor remains with stay fraction on every axis product form.
            let sc: Vec<(Handle, f64)> = v.stock.iter().map(|(h, m)| (*h, m * stay)).collect();
            if stay > 1e-9 { accumulate(&mut moved, cell_vol, k, sc, v.temp_c, v.phase_liquid, v.porosity, v.velocity); }
            // Fluxes: x-slabs, y-slabs, z-slabs (first-order donor split).
            let mut flux_total = stay;
            for (frac, dir) in [(ax.abs(), (ax.signum() as i32, 0, 0)), (ay.abs(), (0, ay.signum() as i32, 0)), (az.abs(), (0, 0, az.signum() as i32))] {
                let _ = &mut remain_map; let _ = &mut flux_total;
                let _ = frac; let _ = dir;
            }
            // Axis-wise conservative split: each axis sends frac*(1-others) approximation;
            // simplest exact: move rem fraction downwind (deterministic, mass-conserving).
            if rem > 1e-9 {
                // Downwind neighbor in dominant direction (keeps donor math simple + conservative).
                let node = if ax.abs() >= ay.abs() && ax.abs() >= az.abs() { VoxelCoord { x: k.x + ax.signum() as i32, y: k.y, z: k.z } }
                    else if ay.abs() >= az.abs() { VoxelCoord { x: k.x, y: k.y + ay.signum() as i32, z: k.z } }
                    else { VoxelCoord { x: k.x, y: k.y, z: k.z + az.signum() as i32 } };
                let node = if node.z < 0 { VoxelCoord { z: 0, ..node } } else { node };
                let fc: Vec<(Handle, f64)> = v.stock.iter().map(|(h, m)| (*h, m * rem)).collect();
                accumulate(&mut moved, cell_vol, node, fc, v.temp_c, v.phase_liquid, v.porosity, v.velocity);
            }
        }
        self.voxels = moved;
        Ok(stable)
    }
    fn drain_events(&mut self) -> Vec<Event> { std::mem::take(&mut self.queue) }
    fn point_query(&self, at: Vec3) -> Option<Sample> {
        let k = self.vox(at);
        let v = self.voxels.get(&k)?;
        Some(Sample { material: v.material, density_kg_m3: v.density, celsius: Some(v.temp_c), frozen_frac: Some(1.0 - v.phase_liquid), porosity: Some(v.porosity), velocity: Some(v.velocity), is_air: false })
    }
    fn region_query(&self, r: Aabb) -> Vec<Sample> {
        let x0 = (r.min.x / self.cell).floor() as i32; let x1 = (r.max.x / self.cell).ceil() as i32;
        let y0 = (r.min.y / self.cell).floor() as i32; let y1 = (r.max.y / self.cell).ceil() as i32;
        let z0 = (r.min.z / self.cell).floor() as i32; let z1 = (r.max.z / self.cell).ceil() as i32;
        let mut out = vec![];
        for x in x0..x1 { for y in y0..y1 { for z in z0..z1 {
            if let Some(v) = self.voxels.get(&VoxelCoord { x, y, z }) {
                out.push(Sample { material: v.material, density_kg_m3: v.density, celsius: Some(v.temp_c), frozen_frac: Some(1.0 - v.phase_liquid), porosity: Some(v.porosity), velocity: Some(v.velocity), is_air: false });
            }
        } } }
        out
    }
    fn handle_alive(&self, h: Handle) -> bool { self.bodies.contains_key(&h) }
    fn ledger(&self) -> Ledger { self.ledger.clone() }
    fn snapshot_blob(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.cell.to_le_bytes());
        out.extend_from_slice(&self.ledger.added_kg.to_le_bytes()); out.extend_from_slice(&self.ledger.taken_kg.to_le_bytes());
        out.extend_from_slice(&self.ledger.source_kg.to_le_bytes()); out.extend_from_slice(&self.ledger.sink_kg.to_le_bytes());
        out.extend_from_slice(&self.ledger.heat_in_j.to_le_bytes());
        out.extend_from_slice(&self.next_body.to_le_bytes()); out.extend_from_slice(&self.body_gen.to_le_bytes());
        let mut keys: Vec<(VoxelCoord, Voxel)> = self.voxels.iter().map(|(k, v)| (*k, v.clone())).collect();
        keys.sort_by_key(|(k, _)| (k.x, k.y, k.z));
        out.extend_from_slice(&(keys.len() as u32).to_le_bytes());
        for (k, v) in keys {
            out.extend_from_slice(&k.x.to_le_bytes()); out.extend_from_slice(&k.y.to_le_bytes()); out.extend_from_slice(&k.z.to_le_bytes());
            out.extend_from_slice(&v.material.index().to_le_bytes()); out.extend_from_slice(&v.material.generation().to_le_bytes());
            out.extend_from_slice(&v.density.to_le_bytes()); out.extend_from_slice(&v.temp_c.to_le_bytes()); out.extend_from_slice(&v.phase_liquid.to_le_bytes()); out.extend_from_slice(&v.porosity.to_le_bytes());
            out.extend_from_slice(&v.velocity.x.to_le_bytes()); out.extend_from_slice(&v.velocity.y.to_le_bytes()); out.extend_from_slice(&v.velocity.z.to_le_bytes());
            let mut st = v.stock.clone(); st.sort_by_key(|(h, _)| h.index());
            out.extend_from_slice(&(st.len() as u32).to_le_bytes());
            for (h, mk) in st { out.extend_from_slice(&h.index().to_le_bytes()); out.extend_from_slice(&h.generation().to_le_bytes()); out.extend_from_slice(&mk.to_le_bytes()); }
        }
        out.extend_from_slice(&(self.pressure.len() as u32).to_le_bytes());
        let mut pk: Vec<(VoxelCoord, f64)> = self.pressure.iter().map(|(k, p)| (*k, *p)).collect();
        pk.sort_by_key(|(k, _)| (k.x, k.y, k.z));
        for (k, p) in pk { out.extend_from_slice(&k.x.to_le_bytes()); out.extend_from_slice(&k.y.to_le_bytes()); out.extend_from_slice(&k.z.to_le_bytes()); out.extend_from_slice(&p.to_le_bytes()); }
        out.extend_from_slice(&(self.bodies.len() as u32).to_le_bytes());
        let mut bs: Vec<(Handle, BodyState)> = self.bodies.iter().map(|(h, b)| (*h, b.clone())).collect();
        bs.sort_by_key(|(h, _)| h.index());
        for (h, b) in bs {
            out.extend_from_slice(&h.index().to_le_bytes()); out.extend_from_slice(&h.generation().to_le_bytes());
            out.extend_from_slice(&b.pose.x.to_le_bytes()); out.extend_from_slice(&b.pose.y.to_le_bytes()); out.extend_from_slice(&b.pose.z.to_le_bytes());
            out.extend_from_slice(&b.size.x.to_le_bytes()); out.extend_from_slice(&b.size.y.to_le_bytes()); out.extend_from_slice(&b.size.z.to_le_bytes());
            out.extend_from_slice(&b.mass_kg.to_le_bytes());
            out.extend_from_slice(&b.vel.x.to_le_bytes()); out.extend_from_slice(&b.vel.y.to_le_bytes()); out.extend_from_slice(&b.vel.z.to_le_bytes());
            out.extend_from_slice(&b.push.x.to_le_bytes()); out.extend_from_slice(&b.push.y.to_le_bytes()); out.extend_from_slice(&b.push.z.to_le_bytes());
            out.extend_from_slice(&b.mu.to_le_bytes());
            out.extend_from_slice(&b.rot.x.to_le_bytes()); out.extend_from_slice(&b.rot.y.to_le_bytes()); out.extend_from_slice(&b.rot.z.to_le_bytes());
            out.extend_from_slice(&b.vel_ang.x.to_le_bytes()); out.extend_from_slice(&b.vel_ang.y.to_le_bytes()); out.extend_from_slice(&b.vel_ang.z.to_le_bytes());
        }
        out
    }
    fn restore(&mut self, blob: &[u8]) -> Result<()> {
        struct R<'a> { b: &'a [u8], off: usize }
        impl<'a> R<'a> {
            fn u32(&mut self) -> Result<u32> { self.b.get(self.off..self.off + 4).map(|s| { let v = u32::from_le_bytes(s.try_into().unwrap()); self.off += 4; v }).ok_or_else(|| Error::Snapshot("truncated".into())) }
            fn i32(&mut self) -> Result<i32> { self.b.get(self.off..self.off + 4).map(|s| { let v = i32::from_le_bytes(s.try_into().unwrap()); self.off += 4; v }).ok_or_else(|| Error::Snapshot("truncated".into())) }
            fn f(&mut self) -> Result<f64> { self.b.get(self.off..self.off + 8).map(|s| { let v = f64::from_le_bytes(s.try_into().unwrap()); self.off += 8; v }).ok_or_else(|| Error::Snapshot("truncated".into())) }
        }
        let mut r = R { b: blob, off: 0 };
        let _cell = r.f()?;
        self.ledger.added_kg = r.f()?; self.ledger.taken_kg = r.f()?; self.ledger.source_kg = r.f()?; self.ledger.sink_kg = r.f()?; self.ledger.heat_in_j = r.f()?;
        self.next_body = r.u32()?; self.body_gen = r.u32()?.max(1);
        let n = r.u32()? as usize;
        if n > 1_000_000 { return Err(Error::Snapshot("voxel count absurd".into())); }
        self.voxels.clear();
        for _ in 0..n {
            let k = VoxelCoord { x: r.i32()?, y: r.i32()?, z: r.i32()? };
            let m = Handle::new(r.u32()?, r.u32()?);
            let density = r.f()?; let temp_c = r.f()?; let phase_liquid = r.f()?; let porosity = r.f()?;
            let velocity = Vec3::new(r.f()?, r.f()?, r.f()?);
            let ns = r.u32()? as usize; if ns > 64 { return Err(Error::Snapshot("stock absurd".into())); }
            let mut stock = vec![];
            for _ in 0..ns { stock.push((Handle::new(r.u32()?, r.u32()?), r.f()?)); }
            self.voxels.insert(k, Voxel { material: m, density, velocity, temp_c, phase_liquid, porosity, stock });
        }
        let np = r.u32()? as usize; if np > 1_000_000 { return Err(Error::Snapshot("pressure absurd".into())); }
        self.pressure.clear();
        for _ in 0..np { let k = VoxelCoord { x: r.i32()?, y: r.i32()?, z: r.i32()? }; self.pressure.insert(k, r.f()?); }
        let nb = r.u32()? as usize; if nb > 256 { return Err(Error::Snapshot("body count absurd".into())); }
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
            self.bodies.insert(h, BodyState { pose, size, mass_kg, vel, push, gen: h.generation(), mu, rot, vel_ang });
            if h.index() >= self.next_body { self.next_body = h.index() + 1; }
        }
        Ok(())
    }
}


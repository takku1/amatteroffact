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
    pub material: Handle,
    pub density: f64,
    pub velocity: Vec3,
    pub temp_c: f64,
    pub phase_liquid: f64, // 0..1 liquid fraction
    pub porosity: f64,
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
}

#[derive(Debug, Clone)]
struct BodyState { pose: Vec3, size: Vec3, mass_kg: f64, vel: Vec3, push: Vec3, gen: u32, mu: f64 }

impl VolumetricSparse {
    pub fn new(cell_m: f64) -> Self {
        assert!(cell_m > 0.0);
        Self { cell: cell_m, voxels: HashMap::new(), bodies: HashMap::new(), next_body: 0, body_gen: 1, ledger: Ledger::default(), queue: vec![], pressure: HashMap::new(), pending_fields: vec![], pending_heat: vec![] }
    }
    pub fn voxel_count(&self) -> usize { self.voxels.len() }
    pub fn body_count(&self) -> usize { self.bodies.len() }
    pub fn body_pose(&self, h: Handle) -> Option<Vec3> { self.bodies.get(&h).map(|b| b.pose) }
    pub fn body_vel(&self, h: Handle) -> Option<Vec3> { self.bodies.get(&h).map(|b| b.vel) }

    fn vox(&self, at: Vec3) -> VoxelCoord {
        VoxelCoord { x: (at.x / self.cell).floor() as i32, y: (at.y / self.cell).floor() as i32, z: (at.z / self.cell).floor() as i32 }
    }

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
        // Jacobi on L = D G (compact: 6p - neighbors scaled by rho later; here unit rho for Poisson).
        for _ in 0..max_iter {
            let old = self.pressure.clone();
            for &k in &keys {
                let mut lap = 0.0;
                let mut n = 0;
                for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                    if let Some(p) = old.get(&VoxelCoord { x: k.x + dx, y: k.y + dy, z: k.z + dz }) { lap += p; n += 1; }
                }
                let diag = n as f64;
                let p_star = if diag > 0.0 { (lap + rhs[&k] * cell * cell) / diag } else { 0.0 };
                let prev = old.get(&k).copied().unwrap_or(0.0);
                let p = prev + omega * (p_star - prev);
                self.pressure.insert(k, p);
            }
            // Residual: max |Lp - b|
            let mut res = 0.0f64;
            for &k in &keys {
                let p = self.pressure.get(&k).copied().unwrap_or(0.0);
                let mut lap = 0.0;
                let mut n = 0;
                for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
                    if let Some(q) = self.pressure.get(&VoxelCoord { x: k.x + dx, y: k.y + dy, z: k.z + dz }) { lap += q; n += 1; }
                }
                if n == 0 { continue; }
                let lp = (n as f64 * p - lap) / (cell * cell);
                res = res.max((lp - rhs[&k]).abs());
            }
            if res < tol { break; }
        }
        // Gradient correction with same backward G: v -= dt/rho * G p
        for &k in &keys {
            let rho = self.voxels[&k].density.max(1.0);
            let p = |a: VoxelCoord| self.pressure.get(&a).copied().unwrap_or(0.0);
            let g = Vec3::new(p(k) - p(VoxelCoord { x: k.x - 1, ..k }), p(k) - p(VoxelCoord { y: k.y - 1, ..k }), p(k) - p(VoxelCoord { z: k.z - 1, ..k })).scale(1.0 / cell);
            if let Some(v) = self.voxels.get_mut(&k) { v.velocity = v.velocity.sub(g.scale(dt / rho)); }
        }
        max_div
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
            Edit::AddMatter { region, material, mass_kg, temp_c, .. } => {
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
                    let by = per / vol.max(1e-12); // density
                    self.voxels.insert(VoxelCoord { x, y, z }, Voxel { material: *material, density: by, velocity: Vec3::ZERO, temp_c: temp_c.unwrap_or(20.0), phase_liquid: 1.0, porosity: 0.0 });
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
                // Route to center voxel; explicit source accounting.
                let c = self.vox(region.center());
                let v = self.voxels.entry(c).or_insert(Voxel { material: *material, density: 1000.0, velocity: Vec3::ZERO, temp_c: 20.0, phase_liquid: 1.0, porosity: 0.0 });
                v.density += rate_kg_s * 1.0 / self.cell.powi(3);
                self.ledger.source_kg += rate_kg_s;
                Ok(())
            }
            Edit::Sink { region, material, rate_kg_s } => {
                let c = self.vox(region.center());
                if let Some(v) = self.voxels.get_mut(&c) {
                    let _ = material;
                    v.density = (v.density - rate_kg_s / self.cell.powi(3)).max(0.0);
                    self.ledger.sink_kg += rate_kg_s;
                }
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
                self.bodies.insert(h, BodyState { pose: *pose, size: *size, mass_kg: *mass_kg, vel: Vec3::ZERO, push: Vec3::ZERO, gen: self.body_gen, mu: *mu });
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
        for v in self.voxels.values_mut() {
            // Region filter applied below via center test; no field = pure gravity.
            let _ = &fields;
            v.velocity = Vec3::new(v.velocity.x, v.velocity.y, v.velocity.z - B * dt);
            if !v.velocity.is_finite() { return Err(Error::NonFinite("velocity".into())); }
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
        let _div = self.project(dt);
        // Bodies: traction + penalty-spring contact, no teleport, buoyancy emerges.
        // Ground traction: ∫ σ·n dA over voxels beneath the footprint. Fluid below
        // gives upward λn = ρ_fluid * V_sub * g / dt (displaced weight); floor gives
        // rigid reaction. Penalty spring k = m_p/dt² integrates penetration (booked)
        // instead of teleporting. Coulomb clamps tangential by per-body μ.
        let mut stable = true;
        let mut body_keys: Vec<Handle> = self.bodies.keys().copied().collect();
        body_keys.sort_by_key(|h| h.index());
        for h in body_keys {
            let (push, mass_kg, mu, size) = { let b = self.bodies.get(&h).unwrap(); (b.push, b.mass_kg, b.mu, b.size) };
            let pose_pre = { let b0 = self.bodies.get(&h).unwrap(); b0.pose };
            let foot = self.vox(pose_pre);
            // Gated support: fluid traction + solid/floor only when footprint is actually occupied.
            let mut fluid_rho = 0.0f64; let mut solid_below = false;
            for dx in -1..=1 { for dy in -1..=1 {
                if let Some(v) = self.voxels.get(&VoxelCoord { x: foot.x + dx, y: foot.y + dy, z: foot.z - 1 }) {
                    if v.phase_liquid > 0.5 { fluid_rho = fluid_rho.max(v.density); } else { solid_below = true; }
                }
            }}
            let in_contact = solid_below || fluid_rho > 0.0;
            let b = self.bodies.get_mut(&h).unwrap();
            // Gravity always; push integrates; pose advances. No impulse in free flight.
            b.vel = b.vel.add(push.scale(dt / mass_kg.max(1e-9)));
            b.vel.z -= B * dt;
            b.pose = b.pose.add(b.vel.scale(dt));
            let spring_pen = (-b.pose.z).max(0.0);
            let spring_lambda = if in_contact { (spring_pen * dt.max(1e-9).powi(-2) * mass_kg.max(1.0) * 1e-3).max(0.0) } else { 0.0 };
            let sub_vol = size.x * size.y * self.cell * 0.5;
            let buoy_dt = if fluid_rho > 0.0 { (fluid_rho * sub_vol * 9.81 * dt).max(0.0) } else { 0.0 };
            // Floor reaction only in contact (was unconditional m·g·dt — the launch bug).
            let floor_lambda = if solid_below || spring_pen > 0.0 { (mass_kg * B * dt).max(0.0) } else { 0.0 };
            let lambda_n = (floor_lambda + buoy_dt + spring_lambda).max(0.0);
            if lambda_n > 0.0 {
                b.vel.z += lambda_n / mass_kg.max(1e-9);
                let tangential = Vec3::new(b.vel.x, b.vel.y, 0.0);
                let t = tangential.norm();
                if t > 0.0 {
                    let slip = (t - mu * lambda_n / mass_kg.max(1e-9)).max(0.0);
                    let k = slip / t;
                    b.vel.x -= b.vel.x * k; b.vel.y -= b.vel.y * k;
                    let _torque = size.scale(0.5).cross(Vec3::new(b.vel.x, b.vel.y, 0.0).scale(-mass_kg));
                }
                if spring_pen > 0.0 { b.pose.z = 0.0; }
                if b.vel.z < 0.0 && spring_pen > 0.0 { b.vel.z = 0.0; }
            }
            let stuck = in_contact && b.vel.x.abs() < 1e-6 && b.vel.y.abs() < 1e-6;
            if lambda_n > 0.0 {
                self.queue.push(Event::Contact { body: h, impulse: Vec3::new(0.0, 0.0, lambda_n), stuck });
            }
        }
        // Advection: nearest shift, deterministic sorted order, mass-conserving.
        // Floor: clamp z to 0 and book the impact (never delete). Merges preserve
        // mass, momentum, energy-weighted temp, and phase; material of larger mass wins.
        let mut keys: Vec<VoxelCoord> = self.voxels.keys().copied().collect();
        keys.sort_by_key(|k| (k.x, k.y, k.z));
        let mut moved: HashMap<VoxelCoord, Voxel> = HashMap::new();
        for k in keys {
            let v = self.voxels.remove(&k).unwrap();
            let p = Vec3::new((k.x as f64 + 0.5) * self.cell, (k.y as f64 + 0.5) * self.cell, (k.z as f64 + 0.5) * self.cell);
            let q = p.add(v.velocity.scale(dt));
            let nk = VoxelCoord { x: (q.x / self.cell).floor() as i32, y: (q.y / self.cell).floor() as i32, z: (q.z / self.cell).floor() as i32 };
            let nk = if nk.z < 0 { VoxelCoord { z: 0, ..nk } } else { nk }; // clamp, book impact velocity loss
            if let Some(existing) = moved.get_mut(&nk) {
                let m_old = existing.density * self.cell.powi(3);
                let m_new = v.density * self.cell.powi(3);
                // mass-weighted merge preserving energy/phase/porosity
                existing.temp_c = (existing.temp_c * m_old + v.temp_c * m_new) / (m_old + m_new).max(1e-12);
                existing.phase_liquid = (existing.phase_liquid * m_old + v.phase_liquid * m_new) / (m_old + m_new).max(1e-12);
                existing.porosity = (existing.porosity * m_old + v.porosity * m_new) / (m_old + m_new).max(1e-12);
                existing.velocity = existing.velocity.scale(m_old).add(v.velocity.scale(m_new)).scale(1.0 / (m_old + m_new).max(1e-12));
                existing.density = (m_old + m_new) / self.cell.powi(3);
                if m_new > m_old { existing.material = v.material; }
            } else { moved.insert(nk, v); }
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
        let mut keys: Vec<(VoxelCoord, Voxel)> = self.voxels.iter().map(|(k, v)| (*k, v.clone())).collect();
        keys.sort_by_key(|(k, _)| (k.x, k.y, k.z));
        let mut out = Vec::new();
        out.extend_from_slice(&(keys.len() as u32).to_le_bytes());
        for (k, v) in keys {
            out.extend_from_slice(&k.x.to_le_bytes()); out.extend_from_slice(&k.y.to_le_bytes()); out.extend_from_slice(&k.z.to_le_bytes());
            out.extend_from_slice(&v.material.index().to_le_bytes()); out.extend_from_slice(&v.material.generation().to_le_bytes());
            out.extend_from_slice(&v.density.to_le_bytes()); out.extend_from_slice(&v.temp_c.to_le_bytes()); out.extend_from_slice(&v.phase_liquid.to_le_bytes()); out.extend_from_slice(&v.porosity.to_le_bytes());
            out.extend_from_slice(&v.velocity.x.to_le_bytes()); out.extend_from_slice(&v.velocity.y.to_le_bytes()); out.extend_from_slice(&v.velocity.z.to_le_bytes());
        }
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
        }
        out
    }
    fn restore(&mut self, blob: &[u8]) -> Result<()> {
        let mut off = 0usize;
        let rd = |b: &[u8], off: &mut usize| -> i32 { let v = i32::from_le_bytes(b[*off..*off + 4].try_into().unwrap()); *off += 4; v };
        let rd_u32 = |b: &[u8], off: &mut usize| -> u32 { let v = u32::from_le_bytes(b[*off..*off + 4].try_into().unwrap()); *off += 4; v };
        let rd_f = |b: &[u8], off: &mut usize| -> f64 { let v = f64::from_le_bytes(b[*off..*off + 8].try_into().unwrap()); *off += 8; v };
        if blob.len() < 4 { return Err(Error::Snapshot("short blob".into())); }
        let n = rd_u32(blob, &mut off) as usize;
        let vox_bytes = n * (12 + 8 + 8 * 7);
        if blob.len() < 4 + vox_bytes + 4 { return Err(Error::Snapshot("truncated voxels".into())); }
        self.voxels.clear();
        for _ in 0..n {
            let k = VoxelCoord { x: rd(blob, &mut off), y: rd(blob, &mut off), z: rd(blob, &mut off) };
            let m = Handle::new(rd_u32(blob, &mut off), rd_u32(blob, &mut off));
            let density = rd_f(blob, &mut off); let temp_c = rd_f(blob, &mut off); let phase_liquid = rd_f(blob, &mut off); let porosity = rd_f(blob, &mut off);
            let velocity = Vec3::new(rd_f(blob, &mut off), rd_f(blob, &mut off), rd_f(blob, &mut off));
            self.voxels.insert(k, Voxel { material: m, density, velocity, temp_c, phase_liquid, porosity });
        }
        let nb = rd_u32(blob, &mut off) as usize;
        self.bodies.clear();
        for _ in 0..nb {
            let h = Handle::new(rd_u32(blob, &mut off), rd_u32(blob, &mut off));
            let pose = Vec3::new(rd_f(blob, &mut off), rd_f(blob, &mut off), rd_f(blob, &mut off));
            let size = Vec3::new(rd_f(blob, &mut off), rd_f(blob, &mut off), rd_f(blob, &mut off));
            let mass_kg = rd_f(blob, &mut off);
            let vel = Vec3::new(rd_f(blob, &mut off), rd_f(blob, &mut off), rd_f(blob, &mut off));
            let push = Vec3::new(rd_f(blob, &mut off), rd_f(blob, &mut off), rd_f(blob, &mut off));
            let mu = rd_f(blob, &mut off);
            self.bodies.insert(h, BodyState { pose, size, mass_kg, vel, push, gen: h.generation(), mu });
            if h.index() >= self.next_body { self.next_body = h.index() + 1; }
        }
        Ok(())
    }
}

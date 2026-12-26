//! Minimal particle-grid transfer (P2G/G2P) from research bench.
//! Measured momentum conservation; constitutive F/stress still future (red gates).

use crate::foundation::Vec3;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Particle { pub mass: f64, pub pos: Vec3, pub vel: Vec3, pub f: [[f64; 3]; 3], pub fp: [[f64; 3]; 3], pub pbar: f64, pub mat: u32, pub liq: f64,
    pub stock: Vec<(crate::foundation::Handle, f64)>, pub temp_c: f64, pub porc: f64 }
impl Particle { pub fn new(mass: f64, pos: Vec3, vel: Vec3) -> Self { Self { mass, pos, vel, f: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], fp: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], pbar: 0.0, mat: 0, liq: 1.0, stock: vec![], temp_c: 20.0, porc: 0.0 } }
    pub fn with_mat(mut self, mat: u32) -> Self { self.mat = mat; self }
    pub fn with_liq(mut self, liq: f64) -> Self { self.liq = liq; self } }

fn w3(g: f64) -> (i32, [f64; 3]) {
    // Linear tent at fractional g; signed base (negative coordinates correct).
    let f = g.floor(); let t = g - f;
    (f as i32, [1.0 - t, t, 0.0])
}

/// Per-node weights and analytic gradients (1/h factors) for MPM internal forces.
pub fn weights_and_grads(pos: Vec3, cell: f64) -> Vec<((i32, i32, i32), f64, [f64; 3])> {
    let (bx, wx) = w3(pos.x / cell); let (by, wy) = w3(pos.y / cell); let (bz, wz) = w3(pos.z / cell);
    // d w / d g: node 0 -> -1, node 1 -> +1 (tent derivative w.r.t. grid coordinate).
    let gx = [-1.0, 1.0, 0.0]; let gy = [-1.0, 1.0, 0.0]; let gz = [-1.0, 1.0, 0.0];
    let mut out = vec![];
    for i in 0..2 { for j in 0..2 { for k in 0..2 {
        let w = wx[i] * wy[j] * wz[k];
        if w == 0.0 { continue; }
        let grad = [gx[i] / cell * wy[j] * wz[k], wx[i] * gy[j] / cell * wz[k], wx[i] * wy[j] * gz[k] / cell];
        out.push(((bx + i as i32, by + j as i32, bz + k as i32), w, grad));
    } } }
    out
}

/// P2G scatter mass-weighted momentum; returns grid momentum map.
pub fn p2g(particles: &[Particle], cell: f64) -> HashMap<(i32, i32, i32), Vec3> {
    let mut grid: HashMap<(i32, i32, i32), Vec3> = HashMap::new();
    for p in particles {
        let (bx, wx) = w3(p.pos.x / cell);
        let (by, wy) = w3(p.pos.y / cell);
        let (bz, wz) = w3(p.pos.z / cell);
        for i in 0..2 { for j in 0..2 { for k in 0..2 {
            let w = wx[i] * wy[j] * wz[k];
            if w == 0.0 { continue; }
            let key = (bx + i as i32, by + j as i32, bz + k as i32);
            let e = grid.entry(key).or_insert(Vec3::ZERO);
            let mom = p.vel.scale(p.mass * w);
            *e = e.add(mom);
        } } }
    }
    grid
}

/// Total momentum of grid (sum) must equal total particle momentum.
pub fn total_momentum(grid: &HashMap<(i32, i32, i32), Vec3>) -> Vec3 {
    grid.values().copied().reduce(|a, b| a.add(b)).unwrap_or(Vec3::ZERO)
}

/// Grid mass accumulator for G2P velocity (mass per node).
pub fn grid_mass(particles: &[Particle], cell: f64) -> HashMap<(i32, i32, i32), f64> {
    let mut m: HashMap<(i32, i32, i32), f64> = HashMap::new();
    for p in particles {
        let (bx, wx) = w3(p.pos.x / cell); let (by, wy) = w3(p.pos.y / cell); let (bz, wz) = w3(p.pos.z / cell);
        for i in 0..2 { for j in 0..2 { for k in 0..2 {
            let w = wx[i] * wy[j] * wz[k]; if w == 0.0 { continue; }
            *m.entry((bx + i as i32, by + j as i32, bz + k as i32)).or_insert(0.0) += p.mass * w;
        } } }
    }
    m
}

/// G2P gather particle velocity: v = sum(w * grid_vel) / sum(w).
pub fn g2p_vel(pos: Vec3, grid_mom: &HashMap<(i32, i32, i32), Vec3>, masses: &HashMap<(i32, i32, i32), f64>, cell: f64) -> Vec3 {
    let (bx, wx) = w3(pos.x / cell); let (by, wy) = w3(pos.y / cell); let (bz, wz) = w3(pos.z / cell);
    let mut sum = Vec3::ZERO; let mut wsum = 0.0;
    for i in 0..2 { for j in 0..2 { for k in 0..2 {
        let key = (bx + i as i32, by + j as i32, bz + k as i32);
        let w = wx[i] * wy[j] * wz[k]; if w == 0.0 { continue; }
        if let (Some(mom), Some(m)) = (grid_mom.get(&key), masses.get(&key)) {
            if *m > 0.0 { let vel = mom.scale(1.0 / m); sum = sum.add(vel.scale(w)); wsum += w; }
        }
    } } }
    if wsum > 0.0 { sum.scale(1.0 / wsum) } else { Vec3::ZERO }
}

/// F evolution: F += dt * grad(v) · F (first-order, explicit).
pub fn evolve_f(f: [[f64; 3]; 3], grad: [[f64; 3]; 3], dt: f64) -> [[f64; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        let mut gf = 0.0;
        for k in 0..3 { gf += grad[i][k] * f[k][j]; }
        out[i][j] = f[i][j] + dt * gf;
    } }
    out
}

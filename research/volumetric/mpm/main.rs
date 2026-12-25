//! Minimal CPU MLS-MPM prototype: isolated volumetric mechanics lab.
//! Pure std, f64, dense grid (deterministic order). Models: fixed-corotated
//! elastic, simplified Drucker-Prager granular, weakly-compressible Newtonian
//! liquid. Analytic rigid sphere with two-way impulse ledger.
//! Fixtures f1 (hydrostatic), f2 (buoyancy sweep), f3 (drop + momentum).

use std::env;

type V3 = [f64; 3];
type M3 = [f64; 9];

fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V3, s: f64) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
/// Stiff-EOS probe gate (lab tooling, not a physics mode): MPM_BULK sets the
/// liquid bulk modulus in Pa (default 2e5). The jacket theory (doc 26 §13)
/// predicts traction self-limit scales ~1/K; this tests it without forking
/// the fixtures. CFL: c = sqrt(K/rho); K=2e6 at dt=2e-4 stays under 0.25.
fn bulk() -> f64 { std::env::var("MPM_BULK").ok().and_then(|s| s.parse().ok()).unwrap_or(2e5) }

fn m3_add(a: M3, b: M3) -> M3 { let mut o = a; for i in 0..9 { o[i] += b[i]; } o }
fn m3_mul(a: M3, s: f64) -> M3 { let mut o = a; for i in 0..9 { o[i] *= s; } o }

/// Polar decomposition R of F via Higham Newton iteration (a few steps
/// suffice for our modest deformations). Returns rotation part.
fn polar_r(f: M3) -> M3 {
    let mut r = f;
    for _ in 0..8 {
        // r = 0.5 * r * (3I - r^T r)
        let mut rt_r = [0.0; 9];
        for i in 0..3 { for j in 0..3 { let mut s = 0.0; for k in 0..3 { s += r[k * 3 + i] * r[k * 3 + j]; } rt_r[i * 3 + j] = s; } }
        let mut g = [0.0; 9];
        for i in 0..3 { for j in 0..3 { g[i * 3 + j] = if i == j { 3.0 } else { 0.0 } - rt_r[i * 3 + j]; } }
        let mut n = [0.0; 9];
        for i in 0..3 { for j in 0..3 { let mut s = 0.0; for k in 0..3 { s += r[i * 3 + k] * g[k * 3 + j]; } n[i * 3 + j] = 0.5 * s; } }
        r = n;
    }
    r
}

fn det(f: M3) -> f64 {
    f[0] * (f[4] * f[8] - f[5] * f[7]) - f[1] * (f[3] * f[8] - f[5] * f[6])
        + f[2] * (f[3] * f[7] - f[4] * f[6])
}

const ELASTIC: u8 = 0;
const GRANULAR: u8 = 1;
const LIQUID: u8 = 2;
// Track-B material state (doc 25 contract, first slice): PHASE is independent
// of the constitutive MODEL. Water is not inherently liquid, sand grains are
// not inherently a continuum — phase says what thermodynamic state the matter
// occupies, model says which constitutive law evaluates it. J-selection
// (liquid: divergence-evolved jv; solids: det F) dispatches on PHASE.
const SOLID_PH: u8 = 0;
const LIQUID_PH: u8 = 1;
const GAS_PH: u8 = 2;

#[derive(Clone)]
struct Particle {
    x: V3,
    v: V3,
    f: M3,   // deformation gradient (solids; liquids use jv)
    c: M3,   // APIC velocity gradient
    // Volumetric state for fluids: evolved by the continuity equation
    // jv <- jv*(1 + dt*div v), i.e. exact to first order in the bulk strain
    // with NO shear leakage. det(F) accumulates second-order shear drift
    // that froze into permanent pressure errors (rammed floor layer,
    // path-dependent hover); jv forgets shear by construction. Bulk memory
    // itself is physical (that is the EOS) and relaxes through motion.
    jv: f64,
    m: f64,
    v0: f64, // reference volume
    model: u8, // constitutive law selector (NOT the material identity)
    phase: u8, // thermodynamic phase: SOLID_PH/LIQUID_PH/GAS_PH (track B)
    poro: f64, // microstructure: pore fraction (0 = dense continuum; sand ~0.6)
    pp: f64,   // split-mode constraint pressure (Pa): written by projection write-back, read by kirchhoff. Lags one step. Zero unless MPM_SPLIT=1.
    // per-model params packed: elastic (E, nu, _), granular (friction, _, _),
    // liquid (bulk, visc, _). Granular cohesion now derives from porosity
    // (track B), not from a packed slot.
    p0: f64,
    p1: f64,
}

#[derive(Clone, Copy)]
struct Node {
    m: f64,
    v: V3,
    f: V3,
    liq: f64, // liquid mass in this node (P0-a: projection mask)
    pre: f64, // split-mode solved nodal pressure (Pa), set by projection for write-back
}

struct Grid {
    n: usize, // nodes per side INCLUDING 2 ghost layers each side
    dx: f64,
    nodes: Vec<Node>,
}

// Ghost offset: physical node i (position i*dx, 0..=cells) lives at
// ghost index gi = i + GO. Particle stencil base bx = floor(x/dx - 0.5)
// addresses ghost nodes bx+i+GO directly — never clamped.
const GO: i32 = 2;

impl Grid {
    fn new(cells: usize, dx: f64) -> Self {
        let n = cells + 1 + 4;
        Self { n, dx, nodes: vec![Node { m: 0.0, v: [0.0; 3], f: [0.0; 3], liq: 0.0, pre: 0.0 }; n * n * n] }
    }
    fn clear(&mut self) {
        for nd in self.nodes.iter_mut() { *nd = Node { m: 0.0, v: [0.0; 3], f: [0.0; 3], liq: 0.0, pre: 0.0 }; }
    }
    #[inline]
    fn idx(&self, i: i32, j: i32, k: i32) -> usize {
        // Hard clamp: a particle that somehow leaves the ghosted domain
        // folds instead of panicking (safety net for escaped strays).
        let n = self.n as i32 - 1;
        let (i, j, k) = (i.clamp(0, n), j.clamp(0, n), k.clamp(0, n));
        ((i * self.n as i32 + j) * self.n as i32 + k) as usize
    }
}

/// Quadratic B-spline weights for base node b = floor(x/dx - 0.5) and local
/// coordinate fx in [0,1). Verified: [0.125, 0.75, 0.125] at fx=0.5,
/// partition of unity and zero gradient sum at fx=0, 0.5, 1.
fn weights(fx: f64) -> [f64; 3] {
    let a = 0.5 * (1.0 - fx) * (1.0 - fx);
    let b = 0.75 - (fx - 0.5) * (fx - 0.5);
    let c = 0.5 * fx * fx;
    [a, b, c]
}
fn dweights(fx: f64, dx: f64) -> [f64; 3] {
    let a = (fx - 1.0) / dx;
    let b = -2.0 * (fx - 0.5) / dx;
    let c = fx / dx;
    [a, b, c]
}

/// Kirchhoff stress tau = V0 * sigma for one particle. Returns (tau[9], updated F).
/// Assumptions documented per model; all small print lives here, not in fixtures.
fn kirchhoff(p: &Particle, split: bool) -> (M3, M3) {
    match p.model {
        ELASTIC => {
            // Fixed corotated: tau = 2 mu (F - R) F^T + lambda (J - 1) J I.
            let mu = p.p0 / (2.0 * (1.0 + p.p1));
            let lam = p.p0 * p.p1 / ((1.0 + p.p1) * (1.0 - 2.0 * p.p1));
            let j = det(p.f).max(0.2);
            let r = polar_r(p.f);
            let fr = m3_add(p.f, m3_mul(r, -1.0));
            // (F - R) F^T
            let mut a = [0.0; 9];
            for i in 0..3 { for jj in 0..3 { let mut s = 0.0; for k in 0..3 { s += fr[i * 3 + k] * p.f[jj * 3 + k]; } a[i * 3 + jj] = s; } }
            let mut tau = m3_mul(a, 2.0 * mu);
            let d = lam * (j - 1.0) * j;
            tau[0] += d; tau[4] += d; tau[8] += d;
            (tau, p.f)
        }
        GRANULAR => {
            // Simplified Drucker-Prager on Kirchhoff stress: trial fixed-corotated
            // elastic predictor, then friction projection. Cohesion shifts the apex.
            // Plastic volume change is discarded (no hardening) — the documented gap.
            let mu = p.p0 * 0.5; // p0 stores a shear-scale stiffness here
            let j = det(p.f).max(0.2);
            let r = polar_r(p.f);
            let fr = m3_add(p.f, m3_mul(r, -1.0));
            let mut a = [0.0; 9];
            for i in 0..3 { for jj in 0..3 { let mut s = 0.0; for k in 0..3 { s += fr[i * 3 + k] * p.f[jj * 3 + k]; } a[i * 3 + jj] = s; } }
            let mut tau = m3_mul(a, 2.0 * mu);
            // Isotropic part and deviatoric norm.
            let tr = (tau[0] + tau[4] + tau[8]) / 3.0;
            let mut dev = tau;
            dev[0] -= tr; dev[4] -= tr; dev[8] -= tr;
            let mut sn = 0.0;
            for i in 0..9 { sn += dev[i] * dev[i]; }
            sn = sn.sqrt();
            // Yield: |dev| <= -alpha * tr + beta * cohesion (compression tr < 0 holds shear).
            let alpha = p.p1; // friction-like slope
            // Cohesion from MICROSTRUCTURE (track B): c = alpha*(1-poro)/30.
            // At reference porosity 0.4 this equals the old 0.02*alpha floor
            // exactly (numbers unchanged, ownership moved); at poro -> 1 the
            // cohesion vanishes (zero-cohesion limit built in, f4-adjacent).
            // The linear map itself is uncalibrated. Keeps the apex out of
            // the singular cone tip meanwhile.
            let y = -alpha * tr + alpha * (1.0 - p.poro) / 30.0;
            let mut f_new = p.f;
            if sn > y.max(0.0) && sn > 1e-12 {
                // Radial return on deviatoric part; volume-preserving plastic slip.
                let s = y.max(0.0) / sn;
                for i in 0..9 { tau[i] = dev[i] * s; }
                tau[0] += tr; tau[4] += tr; tau[8] += tr;
                // No F update (volume kept): noted gap, stable for our benches.
                let _ = &mut f_new;
            }
            let _ = j;
            (tau, f_new)
        }
        _ => {
            // Weakly-compressible Newtonian liquid: p from the divergence-
            // evolved volumetric state (no shear memory), viscous stress
            // from the APIC velocity gradient C.
            // Validity clamp: jv floors at 0.3. Beyond 3.3x compression the
            // linear EOS is unphysical anyway; the clamp stops pressure blowup
            // from collapsed weights, and any fixture hitting it is outside
            // the validated regime. Reported, not hidden.
            let j = p.jv.max(0.3);
            // Volumetric/deviatoric split (MPM_SPLIT): Cauchy pressure comes
            // from the constraint solve (pp, written back from grid p), NOT
            // from jv. jv still evolves (continuity diagnostics) but no longer
            // sources force: no EOS double-count. pp lags one step (standard).
            let pres = if split { p.pp } else { p.p0 * (1.0 / j - 1.0) }; // p0 = bulk modulus; + in compression
            // Deviatoric strain rate from sym(C).
            let mut d = [0.0; 9];
            for i in 0..3 { for jj in 0..3 { d[i * 3 + jj] = 0.5 * (p.c[i * 3 + jj] + p.c[jj * 3 + i]); } }
            let tr = (d[0] + d[4] + d[8]) / 3.0;
            d[0] -= tr; d[4] -= tr; d[8] -= tr;
            let mut tau = m3_mul(d, 2.0 * p.p1 * j); // p1 = viscosity, scaled by J
            tau[0] -= pres * j; tau[4] -= pres * j; tau[8] -= pres * j;
            (tau, p.f)
        }
    }
}

/// Split-mode pressure write-back (SIMPLE-style UPDATE, not overwrite): the
/// projection solves for the pressure CORRECTION given the pp-forced
/// provisional step, so pp accumulates: pp += sampled grid-p. Overwriting
/// (pp = p) erases equilibrium — the projection finds ~0 correction on a
/// balanced pool and the write-back then deletes the initial condition
/// (run L blowup: 1.1e5 m/s in 20 steps). Accumulation is self-correcting:
/// residual divergence adds the missing pressure each step until hydrostatic
/// balance holds. pp lags one step by construction; kirchhoff reads it next
/// step. Deviatoric viscous stress stays in kirchhoff from C (the split).
/// No-op unless MPM_SPLIT=1 (gate path untouched).
fn writeback(parts: &mut [Particle], grid: &Grid, wbsum: &mut [f64; 2], omega: f64) {
    let dx = grid.dx;
    for p in parts.iter_mut() {
        if p.phase != LIQUID_PH { continue; }
        let bx = (p.x[0] / dx - 0.5).floor() as i32;
        let by = (p.x[1] / dx - 0.5).floor() as i32;
        let bz = (p.x[2] / dx - 0.5).floor() as i32;
        let fx = p.x[0] / dx - 0.5 - bx as f64;
        let fy = p.x[1] / dx - 0.5 - by as f64;
        let fz = p.x[2] / dx - 0.5 - bz as f64;
        let (wx, wy, wz) = (weights(fx), weights(fy), weights(fz));
        let mut pp = 0.0f64;
        for i in 0..3 { for j in 0..3 { for k in 0..3 {
            let w = wx[i] * wy[j] * wz[k];
            if w == 0.0 { continue; }
            let ii = grid.idx(bx + i as i32 + GO, by + j as i32 + GO, bz + k as i32 + GO);
            pp += w * grid.nodes[ii].pre;
        }}}
        // Under-relaxed SIMPLE update (MPM_OMEGA, default 1): the lagged
        // explicit pp loop rings and grows at full gain (run M: 2452 -> 8774
        // Pa in 500 steps, numerical mode ~400 steps). omega<1 damps the
        // feedback; the fixed point (hydrostatic pp) is omega-independent.
        p.pp += omega * pp;
        // Split-mode volumetric closure: jv DERIVES from pp (inverse Tait
        // with the particle's own bulk modulus), it is not independently
        // evolved. pp owns volume; jv is diagnostic consistency. This kills
        // the jv-drift disease rigorously (omega=0.03: J hit 1.48 with pp
        // low and nothing pulled back -- split pp has no tension restoring
        // force on an independent jv). Expansion under tension (pp<0 -> jv>1)
        // is physical; pp<=-p0 would break it openly (cavitation model then).
        p.jv = p.p0 / (p.p0 + p.pp);
        // SIGNED sum (bias detector): a corrector with zero mean leaves pp
        // stationary; systematic drain/pump shows here, not in |.|.
        wbsum[0] += pp; wbsum[1] += 1.0;
    }
}

/// Chorin-style pressure projection (P0-a prototype, run H): Jacobi solve
/// for pressure on liquid-majority nodes (liq >= 0.5*m), Dirichlet p = 0 at
/// non-fluid neighbors (free surface / material interface), Neumann
/// zero-gradient at domain walls via clamped indexing. Correction
/// v -= dt/rho0 * grad p with UNIFORM reference density rho0 = 1000
/// (prototype validity limit: uniform-density water; stratified densities
/// need the variable-coefficient operator). Granular/elastic (SOLID phase)
/// nodes skip projection and keep their compressible EOS path.
///
/// DOCUMENTED GAP (not hidden): the 7-point Laplacian here is NOT the exact
/// negative adjoint of the APIC transfer gradient, so compatibility is
/// approximate. The measured div-before/after residual IS the validity
/// metric (target: residual < 10% of pre-projection divergence). Failure
/// means the operators need the subdivision-stabilized mixed-MPM treatment
/// (doc 28 section 3).
fn pressure_project(grid: &mut Grid, dt: f64, iters: usize) -> (f64, f64, f64, V3, V3) {
    let nn = grid.n;
    let n = nn as i32;
    let dx = grid.dx;
    let rho0 = 1000.0;
    let mut fluid = vec![false; nn * nn * nn];
    let mut div = vec![0.0f64; nn * nn * nn];
    let mut d0 = 0.0f64;
    let mut s0 = 0.0f64; // signed-div accumulator: distinguishes net expansion
    let mut cnt = 0usize;
    let ci = |a: i32| a.clamp(0, n - 1);
    // Mask-erosion experiment (MPM_ERODE=1): solve only where the 6-neighbor
    // stencil is fully supported (all neighbors massive). Fringe nodes carry
    // quadrature-noise div (surface sliver signed div +0.12 vs ~0 bulk) that
    // the solve mistakes for physical divergence and writes into pp as tilt.
    // Eroded nodes skip solve AND correction (same fluid[] mask everywhere);
    // their pp still updates via write-back sampling. Opt-in; gate-untouched.
    let erode = std::env::var("MPM_ERODE").ok().as_deref() == Some("1");
    for i in 0..n { for j in 0..n { for k in 0..n {
        let ii = ((i * nn as i32 + j) * nn as i32 + k) as usize;
        let nd = grid.nodes[ii];
        if nd.m <= 0.0 || nd.liq < 0.5 * nd.m { continue; }
        if erode {
            let ax = |a: i32, b: i32, c: i32| ((ci(a) * nn as i32 + ci(b)) * nn as i32 + ci(c)) as usize;
            if grid.nodes[ax(i+1,j,k)].m <= 0.0 || grid.nodes[ax(i-1,j,k)].m <= 0.0
            || grid.nodes[ax(i,j+1,k)].m <= 0.0 || grid.nodes[ax(i,j-1,k)].m <= 0.0
            || grid.nodes[ax(i,j,k+1)].m <= 0.0 || grid.nodes[ax(i,j,k-1)].m <= 0.0 { continue; }
        }
        let ax = |a: i32, b: i32, c: i32| ((ci(a) * nn as i32 + ci(b)) * nn as i32 + ci(c)) as usize;
        let d = (grid.nodes[ax(i + 1, j, k)].v[0] - grid.nodes[ax(i - 1, j, k)].v[0]
               + grid.nodes[ax(i, j + 1, k)].v[1] - grid.nodes[ax(i, j - 1, k)].v[1]
               + grid.nodes[ax(i, j, k + 1)].v[2] - grid.nodes[ax(i, j, k - 1)].v[2]) / (2.0 * dx);
        fluid[ii] = true; div[ii] = d; d0 += d.abs(); s0 += d; cnt += 1;
    }}}
    if cnt == 0 { return (0.0, 0.0, 0.0, [0.0; 3], [0.0; 3]); }
    let d0m = d0 / cnt as f64;
    // iters == 0: pure divergence telemetry (default gate config; projection
    // is opt-in until the operator-split redesign). No solve, no correction,
    // NO wall re-clamp, so d1 == d0 by construction and gate physics is
    // byte-identical to the no-projection solver.
    if iters == 0 { return (d0m, d0m, s0 / cnt as f64, [0.0; 3], [0.0; 3]); }
    let mut p = vec![0.0f64; nn * nn * nn];
    let mut pn = vec![0.0f64; nn * nn * nn];
    for _ in 0..iters {
        for i in 0..n { for j in 0..n { for k in 0..n {
            let ii = ((i * nn as i32 + j) * nn as i32 + k) as usize;
            if !fluid[ii] { continue; }
            let ax = |a: i32, b: i32, c: i32| ((ci(a) * nn as i32 + ci(b)) * nn as i32 + ci(c)) as usize;
            // Non-fluid neighbors hold p = 0 (Dirichlet); clamped walls give
            // zero-gradient (Neumann) by reuse of the interior value.
            // NOTE (run-H fix): the source term is MINUS dx^2*rho*div/dt.
            // (sum-6p)/dx^2 = +rho*div/dt  =>  p = (sum - dx^2*rho*div/dt)/6.
            // A plus sign here solves the ANTI-projection (adds divergence:
            // f0 velocity x1.83 in one sweep, f1 div 0.63 -> 1.08, then NaN).
            pn[ii] = (p[ax(i + 1, j, k)] + p[ax(i - 1, j, k)] + p[ax(i, j + 1, k)]
                    + p[ax(i, j - 1, k)] + p[ax(i, j, k + 1)] + p[ax(i, j, k - 1)]
                    - dx * dx * rho0 * div[ii] / dt) / 6.0;
        }}}
        std::mem::swap(&mut p, &mut pn);
    }
    // Booked impulses: pimp = free-field correction (numerical, PLUS-signed
    // like extra_acc); pwimp = wall re-clamp removals (physical wall
    // counterparty, merges into wall_acc at the call site).
    let mut d1 = 0.0f64;
    let (mut pimp, mut pwimp) = ([0.0; 3], [0.0; 3]);
    let (lo, hi) = (dx, 1.0 - dx);
    for i in 0..n { for j in 0..n { for k in 0..n {
        let ii = ((i * nn as i32 + j) * nn as i32 + k) as usize;
        if !fluid[ii] { continue; }
        let ax = |a: i32, b: i32, c: i32| ((ci(a) * nn as i32 + ci(b)) * nn as i32 + ci(c)) as usize;
        let gx = (p[ax(i + 1, j, k)] - p[ax(i - 1, j, k)]) / (2.0 * dx);
        let gy = (p[ax(i, j + 1, k)] - p[ax(i, j - 1, k)]) / (2.0 * dx);
        let gz = (p[ax(i, j, k + 1)] - p[ax(i, j, k - 1)]) / (2.0 * dx);
        let dv = [-dt / rho0 * gx, -dt / rho0 * gy, -dt / rho0 * gz];
        let nd = &mut grid.nodes[ii];
        pimp = add(pimp, mul(dv, nd.m));
        nd.v = add(nd.v, dv);
        nd.pre = p[ii]; // split-mode write-back source (fluid nodes; 0 elsewhere)
        // Wall BC re-clamp (same mapping/conditions as grid_update): the
        // correction may push fluid back into a wall; that component is
        // removed and booked as wall impulse, not left to jitter.
        let x = (i - 2) as f64 * dx;
        let y = (j - 2) as f64 * dx;
        let z = (k - 2) as f64 * dx;
        if (x <= lo && nd.v[0] < 0.0) || (x >= hi && nd.v[0] > 0.0) { pwimp[0] += nd.m * nd.v[0]; nd.v[0] = 0.0; }
        if (y <= lo && nd.v[1] < 0.0) || (y >= hi && nd.v[1] > 0.0) { pwimp[1] += nd.m * nd.v[1]; nd.v[1] = 0.0; }
        if (z <= lo && nd.v[2] < 0.0) || (z >= hi && nd.v[2] > 0.0) { pwimp[2] += nd.m * nd.v[2]; nd.v[2] = 0.0; }
    }}}
    // Re-measure on corrected velocities (read pass).
    for i in 0..n { for j in 0..n { for k in 0..n {
        let ii = ((i * nn as i32 + j) * nn as i32 + k) as usize;
        if !fluid[ii] { continue; }
        let ax = |a: i32, b: i32, c: i32| ((ci(a) * nn as i32 + ci(b)) * nn as i32 + ci(c)) as usize;
        let d = (grid.nodes[ax(i + 1, j, k)].v[0] - grid.nodes[ax(i - 1, j, k)].v[0]
               + grid.nodes[ax(i, j + 1, k)].v[1] - grid.nodes[ax(i, j - 1, k)].v[1]
               + grid.nodes[ax(i, j, k + 1)].v[2] - grid.nodes[ax(i, j, k - 1)].v[2]) / (2.0 * dx);
        d1 += d.abs();
    }}}
    (d0 / cnt as f64, d1 / cnt as f64, s0 / cnt as f64, pimp, pwimp)
}
/// P2G: scatter mass, momentum (APIC) and internal force to the grid.
/// Stencils address ghost nodes directly (bx+i+GO); no clamping, so the
/// discrete gradient keeps linear reproduction up to the wall.
fn p2g(parts: &[Particle], grid: &mut Grid) {
    let dx = grid.dx;
    for p in parts {
        let bx = (p.x[0] / dx - 0.5).floor() as i32;
        let by = (p.x[1] / dx - 0.5).floor() as i32;
        let bz = (p.x[2] / dx - 0.5).floor() as i32;
        let fx = p.x[0] / dx - 0.5 - bx as f64;
        let fy = p.x[1] / dx - 0.5 - by as f64;
        let fz = p.x[2] / dx - 0.5 - bz as f64;
        let (wx, dwx) = (weights(fx), dweights(fx, dx));
        let (wy, dwy) = (weights(fy), dweights(fy, dx));
        let (wz, dwz) = (weights(fz), dweights(fz, dx));
        let split = std::env::var("MPM_SPLIT").ok().as_deref() == Some("1");
        let (tau, _) = kirchhoff(p, split);
        // stress force factor: -V0 * tau (MLS: f_i -= V0 * tau : grad w)
        let s = -p.v0;
        for i in 0..3 { for j in 0..3 { for k in 0..3 {
            let w = wx[i] * wy[j] * wz[k];
            if w == 0.0 { continue; }
            let gx = dwx[i] * wy[j] * wz[k];
            let gy = wx[i] * dwy[j] * wz[k];
            let gz = wx[i] * wy[j] * dwz[k];
            // tau * grad w
            let tgw = [
                tau[0] * gx + tau[1] * gy + tau[2] * gz,
                tau[3] * gx + tau[4] * gy + tau[5] * gz,
                tau[6] * gx + tau[7] * gy + tau[8] * gz,
            ];
            // APIC momentum: m (v + C (x_i - x_p))
            let ox = (bx + i as i32) as f64 * dx - p.x[0];
            let oy = (by + j as i32) as f64 * dx - p.x[1];
            let oz = (bz + k as i32) as f64 * dx - p.x[2];
            let cv = [
                p.c[0] * ox + p.c[1] * oy + p.c[2] * oz,
                p.c[3] * ox + p.c[4] * oy + p.c[5] * oz,
                p.c[6] * ox + p.c[7] * oy + p.c[8] * oz,
            ];
            let ii = grid.idx(bx + i as i32 + GO, by + j as i32 + GO, bz + k as i32 + GO);
            let nd = &mut grid.nodes[ii];
            nd.m += w * p.m;
            // P0-a: liquid mass fraction per node gates the projection.
            if p.phase == LIQUID_PH { nd.liq += w * p.m; }
            nd.v[0] += w * p.m * (p.v[0] + cv[0]);
            nd.v[1] += w * p.m * (p.v[1] + cv[1]);
            nd.v[2] += w * p.m * (p.v[2] + cv[2]);
            nd.f[0] += s * tgw[0];
            nd.f[1] += s * tgw[1];
            nd.f[2] += s * tgw[2];
        }}}
    }
}

struct Body {
    x: V3,
    v: V3,
    m: f64,
    r: f64,
    dynamic: bool,
}
/// Ghost-fluid rigid completion (literature: rigid-particle MPM, CRESSim
/// grid-level rigid coupling, SPH strong-coupling pressure solve). The hull
/// cuts stencils one-sided: interior nodes see half-neighborhood forces and
/// fringe mass, so grid projection transmits a fraction of the pressure
/// integral, and a sustained traction reaction rarefies the real shell
/// until T = W (jacket). Fix: re-splat each step a body-fitted lattice of
/// fictitious water-density points carrying the LOCALLY FITTED pressure
/// field (linear least-squares per axis over the real shell). They complete
/// both mass and stress stencils, are re-created every step so they cannot
/// rarefy (jacket structurally impossible), and carry no history. Gravity is
/// skipped on interior nodes (their weight is the body's own, counted once
/// in its equation). No rotation yet: fictitious C = 0, lattice static.

/// Grid update: momentum to velocity, gravity, halo extrapolation. Returns
/// the halo-extrapolation impulse for separate booking (see extra_acc).
/// Walls are projection BCs inside grid_update; body contact lives in
/// exclude(). Neither touches the force scatter.
/// Body contact is NOT here (see note below); it lives in exclude().
///
/// Design (wgsparkl precedent: their grid update knows no walls; every
/// boundary is a collider): the grid NEVER sees a wall. Ghost nodes exist
/// only so stencils never fold — they scatter, integrate and extrapolate
/// like ordinary nodes, with no prescribed values. Linear reproduction
/// holds up to the boundary, so the floor supports water through real
/// compression. All no-penetration kinematics live in the particle contact
/// pass (walls()), which books every removed impulse.
///
/// Small-mass nodes (the air halo around matter, m < mcut) do NOT integrate
/// f/m + g: their tiny mass would produce enormous accelerations (surface
/// shrapnel fed back through g2p — the instability that churned every
/// free-surface fixture). Their velocity is extrapolated from massive
/// neighbors instead (standard MPM narrow-band treatment, 4 sweeps cover
/// the 1.5dx halo). Extrapolation changes grid momentum without a physical
/// counterparty, so its impulse is accumulated and returned for separate
/// booking (see extra_acc): the ledger then verifies every physical
/// exchange exactly, with the narrow-band cost reported on its own line.
/// Ghost-fluid STRESS completion (run F): fictitious pressure samples
/// completing the hull force stencils. Runs after p2g, before grid_update.
/// Stress ONLY — no fictitious mass (run D/E proved slaved inertia goes
/// NaN via explicit added-mass feedback). Real water nodes near the hull
/// thus see full-stencil forces; the body's static load travels through
/// traction, whose reaction is pool-distributed (no local excavation).
fn ghost_fill(parts: &[Particle], grid: &mut Grid, body: &Body) {
    let dx = grid.dx;
    let h = 2.0 * dx;
    // 1. Linear pressure fit over the REAL shell (r < dist < r + h).
    let (mut n, mut sp) = (0usize, 0.0f64);
    let (mut sx, mut sxx, mut sxp) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    for p in parts.iter() {
        let d = sub(p.x, body.x);
        let dist = dot(d, d).sqrt();
        if dist < body.r || dist > body.r + h { continue; }
        let split_g = std::env::var("MPM_SPLIT").ok().as_deref() == Some("1");
        let (tau, ff) = kirchhoff(p, split_g);
        let jj = if p.phase == LIQUID_PH { p.jv.max(0.3) } else { det(ff).max(0.2) };
        let pr = -(tau[0] + tau[4] + tau[8]) / (3.0 * jj);
        n += 1; sp += pr;
        for a in 0..3 { sx[a] += p.x[a]; sxx[a] += p.x[a] * p.x[a]; sxp[a] += p.x[a] * pr; }
    }
    #[cfg(debug_assertions)]
    if n < 8 { eprintln!("ghost_fill: shell too thin (n={n}), skipping"); }
    if n < 8 { return; } // below-fit-threshold: no fill rather than a wild fit
    let nf = n as f64;
    let (mut gfit, mut xbar) = ([0.0; 3], [0.0; 3]);
    for a in 0..3 {
        let var = sxx[a] - sx[a] * sx[a] / nf;
        gfit[a] = if var > 1e-12 { (sxp[a] - sx[a] * sp / nf) / var } else { 0.0 };
        xbar[a] = sx[a] / nf;
    }
    let pbar = sp / nf;
    // 2. Splat a body-fitted lattice (5^3 candidates in [-r, r]^3, in-sphere
    // and in-domain only) with uniform water-density mass partition.
    let r = body.r;
    let mut inside = 0usize;
    for ix in 0..5 { for iy in 0..5 { for iz in 0..5 {
        let q = [(ix as f64 - 2.0) * 0.5 * r + body.x[0],
                 (iy as f64 - 2.0) * 0.5 * r + body.x[1],
                 (iz as f64 - 2.0) * 0.5 * r + body.x[2]];
        let o = sub(q, body.x);
        if dot(o, o) > r * r { continue; }
        if q[0] < 0.0 || q[0] > 1.0 || q[1] < 0.0 || q[1] > 1.0 || q[2] < 0.0 || q[2] > 1.0 { continue; }
        inside += 1;
    }}}
    if inside == 0 { return; }
    let ni = inside as f64;
    let v0k = 4.0 / 3.0 * std::f64::consts::PI * r * r * r / ni;
    for ix in 0..5 { for iy in 0..5 { for iz in 0..5 {
        let q = [(ix as f64 - 2.0) * 0.5 * r + body.x[0],
                 (iy as f64 - 2.0) * 0.5 * r + body.x[1],
                 (iz as f64 - 2.0) * 0.5 * r + body.x[2]];
        let o = sub(q, body.x);
        if dot(o, o) > r * r { continue; }
        if q[0] < 0.0 || q[0] > 1.0 || q[1] < 0.0 || q[1] > 1.0 || q[2] < 0.0 || q[2] > 1.0 { continue; }
        let mut pf = pbar;
        for a in 0..3 { pf += gfit[a] * (q[a] - xbar[a]); }
        let pf = pf.max(0.0); // water carries no tension (cavitation limit)
        let bx = (q[0] / dx - 0.5).floor() as i32;
        let by = (q[1] / dx - 0.5).floor() as i32;
        let bz = (q[2] / dx - 0.5).floor() as i32;
        let fx = q[0] / dx - 0.5 - bx as f64;
        let fy = q[1] / dx - 0.5 - by as f64;
        let fz = q[2] / dx - 0.5 - bz as f64;
        let (wx, dwx) = (weights(fx), dweights(fx, dx));
        let (wy, dwy) = (weights(fy), dweights(fy, dx));
        let (wz, dwz) = (weights(fz), dweights(fz, dx));
        // tau_k = -pf * I (J = 1 rigid); s = -V0k like p2g.
        for i in 0..3 { for j in 0..3 { for k in 0..3 {
            let w = wx[i] * wy[j] * wz[k];
            if w == 0.0 { continue; }
            let gx = dwx[i] * wy[j] * wz[k];
            let gy = wx[i] * dwy[j] * wz[k];
            let gz = wx[i] * wy[j] * dwz[k];
            let ii = grid.idx(bx + i as i32 + GO, by + j as i32 + GO, bz + k as i32 + GO);
            let nd = &mut grid.nodes[ii];
            nd.f[0] += v0k * pf * gx;
            nd.f[1] += v0k * pf * gy;
            nd.f[2] += v0k * pf * gz;
        }}}
    }}}
}
fn grid_update(grid: &mut Grid, dt: f64, g: V3, mcut: f64) -> (V3, V3) {
    let n = grid.n as i32;
    let dx = grid.dx;
    let mut wimp = [0.0; 3];
    for i in 0..n { for j in 0..n { for k in 0..n {
        let ii = ((i * n + j) * n + k) as usize;
        let nd = &mut grid.nodes[ii];
        if nd.m <= 0.0 { continue; }
        let halo = nd.m < mcut;
        // Halo nodes skip ONLY the f/m term (the shrapnel vector). Gravity
        // applies to every mass — the ledger books it for all matter.
        // Extrapolation below still overwrites halo velocity from neighbors.
        // (Run F: no fictitious mass exists, so no interior gravity skip;
        // ghost stress acts through f on real-mass nodes only.)
        nd.v = if halo {
            [nd.v[0] / nd.m + dt * g[0], nd.v[1] / nd.m + dt * g[1], nd.v[2] / nd.m + dt * g[2]]
        } else {
            [nd.v[0] / nd.m + dt * (nd.f[0] / nd.m + g[0]),
             nd.v[1] / nd.m + dt * (nd.f[1] / nd.m + g[1]),
             nd.v[2] / nd.m + dt * (nd.f[2] / nd.m + g[2])]
        };
        // Domain walls: free-slip projection (inward normal removed, booked),
        // one cell inset, on PHYSICAL coords. Stencils stay unfolded (ghosts),
        // so force gradients keep linear reproduction; the projection only
        // prescribes boundary velocity. The bottom-bin pressure reads low
        // only while the pool is agitated (burst artifact); settled-state
        // bins verify against analytic. Collider formulations tried/retired.
        let x = (i - 2) as f64 * dx;
        let y = (j - 2) as f64 * dx;
        let z = (k - 2) as f64 * dx;
        let lo = dx;
        let hi = 1.0 - dx;
        if (x <= lo && nd.v[0] < 0.0) || (x >= hi && nd.v[0] > 0.0) { wimp[0] += nd.m * nd.v[0]; nd.v[0] = 0.0; }
        if (y <= lo && nd.v[1] < 0.0) || (y >= hi && nd.v[1] > 0.0) { wimp[1] += nd.m * nd.v[1]; nd.v[1] = 0.0; }
        if (z <= lo && nd.v[2] < 0.0) || (z >= hi && nd.v[2] > 0.0) { wimp[2] += nd.m * nd.v[2]; nd.v[2] = 0.0; }
    }}}
    // Halo extrapolation: 4 sweeps of 6-neighborhood averaging. A halo node
    // with no massive neighbor keeps its scattered velocity (isolated
    // droplet: its nodes hold full particle mass, physically meaningful).
    // Ghost-layer nodes extrapolate like any other node: with no prescribed
    // wall values anywhere on the grid, there is nothing to destroy.
    // The momentum delta vs the pre-extrapolation grid is accumulated as
    // `extra`: a numerical (non-physical) exchange the ledger books apart.
    let mut extra = [0.0; 3];
    for _ in 0..4 {
        let mut fill = Vec::new();
        for i in 0..n { for j in 0..n { for k in 0..n {
            let ii = ((i * n + j) * n + k) as usize;
            if grid.nodes[ii].m <= 0.0 || grid.nodes[ii].m >= mcut { continue; }
            let mut sv = [0.0; 3];
            let mut cnt = 0usize;
            for (di, dj, dk) in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)] {
                let (ni, nj, nk) = (i + di, j + dj, k + dk);
                if ni < 0 || nj < 0 || nk < 0 || ni >= n || nj >= n || nk >= n { continue; }
                let ni2 = ((ni * n + nj) * n + nk) as usize;
                if grid.nodes[ni2].m >= mcut {
                    sv = add(sv, grid.nodes[ni2].v);
                    cnt += 1;
                }
            }
            if cnt > 0 { fill.push((ii, mul(sv, 1.0 / cnt as f64))); }
        }}}
        if fill.is_empty() { break; }
        for (ii, v) in fill {
            let nd = &mut grid.nodes[ii];
            extra = add(extra, mul(sub(v, nd.v), nd.m));
            nd.v = v;
        }
    }
    (wimp, extra)
}

/// G2P: APIC transfer back, advect, update deformation gradient.
/// Stencil addresses ghost nodes directly (bx+i+GO); the wall condition
/// arrives through mirrored ghost velocities, not clamping.
fn g2p(parts: &mut [Particle], grid: &Grid, dt: f64) {
    let dx = grid.dx;
    for p in parts.iter_mut() {
        let bx = (p.x[0] / dx - 0.5).floor() as i32;
        let by = (p.x[1] / dx - 0.5).floor() as i32;
        let bz = (p.x[2] / dx - 0.5).floor() as i32;
        let fx = p.x[0] / dx - 0.5 - bx as f64;
        let fy = p.x[1] / dx - 0.5 - by as f64;
        let fz = p.x[2] / dx - 0.5 - bz as f64;
        let (wx, wy, wz) = (weights(fx), weights(fy), weights(fz));
        let mut v = [0.0; 3];
        let mut c = [0.0; 9];
        for i in 0..3 { for j in 0..3 { for k in 0..3 {
            let w = wx[i] * wy[j] * wz[k];
            if w == 0.0 { continue; }
            let ii = grid.idx(bx + i as i32 + GO, by + j as i32 + GO, bz + k as i32 + GO);
            let nv = grid.nodes[ii].v;
            v = add(v, mul(nv, w));
            let ox = (bx + i as i32) as f64 * dx - p.x[0];
            let oy = (by + j as i32) as f64 * dx - p.x[1];
            let oz = (bz + k as i32) as f64 * dx - p.x[2];
            // C += (4/dx^2) w (v_i - v_p approx via v_i) outer (x_i - x_p);
            // standard APIC uses v_i directly here.
            let s = 4.0 / (dx * dx) * w;
            c[0] += s * nv[0] * ox; c[1] += s * nv[0] * oy; c[2] += s * nv[0] * oz;
            c[3] += s * nv[1] * ox; c[4] += s * nv[1] * oy; c[5] += s * nv[1] * oz;
            c[6] += s * nv[2] * ox; c[7] += s * nv[2] * oy; c[8] += s * nv[2] * oz;
        }}}
        p.v = v;
        p.c = c;
        // Continuity update of the volumetric state (fluids): exact to first
        // order in bulk strain, shear-free by construction (uses tr(C) only).
        // Split-mode liquids skip this: pp owns volume and jv derives from
        // pp (closure above). Dual evolution would reintroduce the drift.
        let split_j = std::env::var("MPM_SPLIT").ok().as_deref() == Some("1") && p.phase == LIQUID_PH;
        if !split_j { p.jv *= 1.0 + dt * (c[0] + c[4] + c[8]); }
        p.x = add(p.x, mul(v, dt));
        // F = (I + dt * C) F
        let mut a = [0.0; 9];
        a[0] = 1.0 + dt * c[0]; a[1] = dt * c[1]; a[2] = dt * c[2];
        a[3] = dt * c[3]; a[4] = 1.0 + dt * c[4]; a[5] = dt * c[5];
        a[6] = dt * c[6]; a[7] = dt * c[7]; a[8] = 1.0 + dt * c[8];
        let mut f = [0.0; 9];
        for i in 0..3 { for j in 0..3 { let mut s = 0.0; for kk in 0..3 { s += a[i * 3 + kk] * p.f[kk * 3 + j]; } f[i * 3 + j] = s; } }
        p.f = f;
    }
}

struct Sim {
    parts: Vec<Particle>,
    grid: Grid,
    dt: f64,
    g: V3,
    body: Body,
    wall_acc: V3,
    grav_acc: V3, // accumulated gravity impulse on matter+body (for ledgers)
    extra_acc: V3, // accumulated halo-extrapolation impulse (numerical, booked apart)
    body_acc: V3, // grid<->body contact exchange (telemetry; the ledger closes via body momentum in `now`)
    div0: f64, div1: f64, ndiv: usize, // P0-a projection telemetry: mean|div| before/after per step
    proj: usize, // P0-a: Jacobi sweeps per step (0 = skip; f0 isolates transfer)
    proj_acc: V3, // P0-a: booked projection-correction impulse (numerical, PLUS-signed like extra_acc)
    wbsum: f64, wbn: usize, // split-mode write-back telemetry: sum |sampled dp|, count
    ida: f64, idb: f64, idn: usize, // idempotence probe telemetry (MPM_PROJ2)
    sdiv: f64, // signed-div telemetry: sum of per-step signed mean div (bias check)
}

impl Sim {
    fn step(&mut self) {
        self.grid.clear();
        p2g(&self.parts, &mut self.grid);
        // Mass cutoff: mean particle mass. Bulk nodes hold ~ppc^3 times
        // this; halo fragments hold less and extrapolate instead.
        let mcut = self.matter_m() / self.parts.len() as f64;
        // Ghost-fill BEFORE integration (review ordering fix): fictitious
        // mass/momentum/stress must normalize and accelerate with the real
        // grid, not land on already-computed velocities.
        ghost_fill(&self.parts, &mut self.grid, &self.body);
        let (wimp, extra) = grid_update(&mut self.grid, self.dt, self.g, mcut);
        self.wall_acc = add(self.wall_acc, wimp);
        self.extra_acc = add(self.extra_acc, extra);
        if self.body.dynamic {
            let m = self.body.m;
            self.grav_acc = add(self.grav_acc, mul(self.g, m * self.dt));
            self.body.v = add(self.body.v, mul(self.g, self.dt));
            self.body.x = add(self.body.x, mul(self.body.v, self.dt));
            // Rigid walls for the body (inelastic; removed momentum books
            // to the walls so the ledger stays exact).
            let r = self.body.r;
            for a in 0..3 {
                if self.body.x[a] < r && self.body.v[a] < 0.0 {
                    self.wall_acc[a] += m * self.body.v[a];
                    self.body.v[a] = 0.0;
                    self.body.x[a] = r;
                }
                if self.body.x[a] > 1.0 - r && self.body.v[a] > 0.0 {
                    self.wall_acc[a] += m * self.body.v[a];
                    self.body.v[a] = 0.0;
                    self.body.x[a] = 1.0 - r;
                }
            }
        }
        let pm: f64 = self.parts.iter().map(|p| p.m).sum();
        self.grav_acc = add(self.grav_acc, mul(self.g, pm * self.dt));
        self.body_contact(mcut);
        // P0-a (run H): project AFTER contact, right before G2P, so the
        // divergence metric reflects what advection sees.
        // MPM_PROJ_ITERS env gate (default 60; 0 = skip solve, metric only)
        // for bisection and tuning without forking fixtures.
        let iters: usize = std::env::var("MPM_PROJ_ITERS").ok().and_then(|s| s.parse().ok()).unwrap_or(self.proj);
        let (d0, d1, sdv, pimp, pwimp) = pressure_project(&mut self.grid, self.dt, iters);
        self.sdiv += sdv;
        self.proj_acc = add(self.proj_acc, pimp);
        self.wall_acc = add(self.wall_acc, pwimp);
        // Idempotence probe (opt-in MPM_PROJ2=1): a second solve immediately
        // after the first should find ~nothing to do if D and G are
        // compatible (correction lies in D's null space). If the second
        // pre-solve divergence e0 >> first post-solve d1, the correction
        // itself reintroduces divergence: incompatible operators/BCs, not
        // merely unconverged iterations. Experiment only (double correction);
        // booked honestly like the first.
        if std::env::var("MPM_PROJ2").ok().as_deref() == Some("1") {
            let (e0, e1, _, qpimp, qpwimp) = pressure_project(&mut self.grid, self.dt, iters);
            self.proj_acc = add(self.proj_acc, qpimp);
            self.wall_acc = add(self.wall_acc, qpwimp);
            self.ida += e0; self.idb += e1; self.idn += 1;
        }
        self.div0 += d0; self.div1 += d1; self.ndiv += 1;
        // Split-mode write-back AFTER the last projection call (probe included):
        // grid p -> particle pp for next step's kirchhoff. iters=0 leaves pre
        // zero, so split REQUIRES iters>0 (documented; collapse otherwise).
        if std::env::var("MPM_SPLIT").ok().as_deref() == Some("1") {
            let omega: f64 = std::env::var("MPM_OMEGA").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
            let mut wb = [0.0; 2];
            writeback(&mut self.parts, &self.grid, &mut wb, omega);
            self.wbsum += wb[0]; self.wbn += wb[1] as usize;
        }
        g2p(&mut self.parts, &self.grid, self.dt);
        // Run (b) of the ownership ablation: traction back ON with ordered
        // ghost-fill. Run (a) booked only ~5 N per body: velocity projection
        // cannot carry static pressure (it sees relative motion only).
        // If (b) overshoots, traction double-counts the ghost-completed grid
        // load; if it lands, the paths are complementary.
        self.traction();
        self.exclude();
    }
    /// Grid-level immersed contact: soft free-slip projection (inward normal
    /// removed, booked). Kinematics only — it cannot carry static pressure
    /// (runs A/D). Particle-level
    /// exclude() only fires on overlap, so calm water transmits NO mean
    /// pressure to the hull — the f2 floater stalled once the pool calmed,
    /// proving its earlier lift had been noise-rectified penetration
    /// statistics. Nodes inside the body lose their body-inward normal
    /// velocity; the removed momentum books to body_acc and kicks a dynamic
    /// body equal/opposite. No material branches: geometry + momentum only,
    /// so the same path serves liquid, granular, elastic or any mixture.
    /// Overlap with exclude() (particles inside the hull get both) is small
    /// in settled states and ledger-closed either way; noted, not tuned out.
    fn body_contact(&mut self, _mcut: f64) {
        let n = self.grid.n as i32;
        let dx = self.grid.dx;
        let r = self.body.r;
        let dyn_ = self.body.dynamic;
        let bm = self.body.m;
        let (bx, bv) = (self.body.x, self.body.v);
        let mut kick = [0.0; 3];
        for i in 0..n { for j in 0..n { for k in 0..n {
            let ii = self.grid.idx(i, j, k);
            let m = self.grid.nodes[ii].m;
            // NO mcut gate here (unlike walls): the contact layer is the
            // fringe-mass shell just inside the hull, exactly what mcut
            // skips. Massless nodes book zero and are harmless.
            if m <= 0.0 { continue; }
            // Physical coords: node (i,j,k) sits GO=2 cells inside the pad.
            let px = [(i - 2) as f64 * dx, (j - 2) as f64 * dx, (k - 2) as f64 * dx];
            let d = sub(px, bx);
            let dist = dot(d, d).sqrt();
            if dist >= r || dist < 1e-12 { continue; }
            // Soft projection (run F): remove inward-normal relative motion
            // only. Run D/E proved full prescription + slaved inertia goes
            // NaN via explicit added-mass feedback; run F carries no ghost
            // mass, so there is nothing rigid to prescribe. Kinematics only;
            // the static load travels through traction (distributed reaction).
            let nn = mul(d, 1.0 / dist);
            let vn = dot(sub(self.grid.nodes[ii].v, bv), nn);
            if vn < 0.0 {
                self.grid.nodes[ii].v = add(self.grid.nodes[ii].v, mul(nn, -vn));
                kick = add(kick, mul(nn, m * vn));
            }
        }}}
        self.body_acc = add(self.body_acc, kick);
        if dyn_ {
            // kick = water's momentum LOSS (inward); the body gains it.
            self.body.v = add(self.body.v, mul(kick, 1.0 / bm));
        }
    }
    /// Stray filter: inelastic normal-velocity removal ONLY (run E; the spring
    /// is deleted — it fought rigid prescription). NO position teleport:
    /// erased the very expansion motion that relieves shell compression,
    /// trapping impact compression permanently (path-dependent hover: the
    /// dropped sphere rested at 0.263, the gently released one at 0.169).
    /// The spring (k = m_p/dt^2, explicit-stable with 4x margin) leaves
    /// sub-grid penetration (~dx/5 under hydrostatic load) so the shell can
    /// breathe and relax; both spring and impulse book equal/opposite
    /// momentum onto the body, so the ledger stays exact.
    fn exclude(&mut self) {
        let dt = self.dt;
        let bm = self.body.m;
        let dyn_ = self.body.dynamic;
        for p in self.parts.iter_mut() {
            let d = sub(p.x, self.body.x);
            let dist = dot(d, d).sqrt();
            if dist >= self.body.r { continue; }
            let n = if dist < 1e-12 { [0.0, 1.0, 0.0] } else { mul(d, 1.0 / dist) };
            // Run E: penalty SPRING removed (kept: inelastic vn-kill below).
            // The stiff spring fought rigid grid prescription (run D NaN):
            // prescription locks interior water, the spring rammed strays
            // against the lock, pressure ran away. Kinematics (no-penetration)
            // now belongs to prescription alone; exclude is a stray filter.
            let _k = p.m / (dt * dt);
            let _c = 0.7 * p.m / dt;
            let _r = self.body.r;
            let vn = dot(sub(p.v, self.body.v), n);
            if vn < 0.0 {
                // Particle momentum change is -dp (outward); the body gains
                // +dp. (A sub() here once doubled -dp and flipped buoyancy.)
                let dp = mul(n, p.m * vn);
                p.v = sub(p.v, mul(n, vn));
                if dyn_ {
                    self.body.v = add(self.body.v, mul(dp, 1.0 / bm));
                }
            }
        }
    }
    /// RETIRED phenomenological drag (Stokes + quadratic, deleted this turn).
    /// The ablation series showed resolved traction + grid/exclude kinematics
    /// produce the correct emergence directions with no drag law; the drag
    /// masked the transmission deficit and booked a permanent non-physical
    /// share. Resolved viscous shear transmits through traction. Doc 26.
    #[allow(dead_code)]
    fn retired_couple_probe(&mut self) {
        if !self.body.dynamic { return; }
        let r = self.body.r;
        // Body removed (retirement ledger, lab README). Stokes 6pimr + quadratic
        // Cd=0.47 with measured shell mu/rho and no shell reaction.
        let (_r, _dx) = (r, self.grid.dx);
    }
    /// Resolved traction contact (run G): full Cauchy traction t = sigma . n
    /// from shell particles, area-normalized over the analytic shell volume.
    /// Carries the FULL static integral (pressure + shear). The local
    /// per-pair water reaction excavated a self-limiting jacket (T1), so
    /// the reaction is COMPACT-SUPPORTED (Rc = r + 4dx, uniform by mass
    /// inside): local interface coupling, still exactly conservative (run G).
    /// Supersedes run F's pool-uniform distribution (nonlocal) and T1's
    /// per-pair reaction (excavated a jacket). Equal/opposite totals — the
    /// ledger closes exactly with no new bookings.
    /// No Stokes constants, no Cd, no sphere-only drag law: sigma comes from
    /// each particle's own constitutive model, so liquid, granular and
    /// elastic surroundings transmit through this one path — the law is
    /// traction, the MODEL supplies sigma (matter-generality).
    /// Equal/opposite per pair, so the ledger closes without new bookings;
    /// the body side lands in body_acc telemetry.
    fn traction(&mut self) {
        if !self.body.dynamic { return; }
        let r = self.body.r;
        let h = 2.0 * self.grid.dx; // shell thickness = area-quadrature scale
        let dt = self.dt;
        let bm = self.body.m;
        let mut ftot = [0.0; 3];
        for i in 0..self.parts.len() {
            let d = sub(self.parts[i].x, self.body.x);
            let dist = dot(d, d).sqrt();
            if dist < r || dist > r + h { continue; }
            let n = mul(d, 1.0 / dist.max(1e-12));
            let split_t = std::env::var("MPM_SPLIT").ok().as_deref() == Some("1");
            let (tau, ff) = kirchhoff(&self.parts[i], split_t);
            // Cauchy sigma = tau / J with the model's own volumetric state:
            // liquid J is the divergence-evolved jv (det F carries frozen
            // shear drift there), solids use det F.
            let jj = if self.parts[i].phase == LIQUID_PH {
                self.parts[i].jv.max(0.3)
            } else {
                det(ff).max(0.2)
            };
            let mut t = [0.0; 3];
            for a in 0..3 {
                t[a] = (tau[a * 3] * n[0] + tau[a * 3 + 1] * n[1] + tau[a * 3 + 2] * n[2]) / jj;
            }
            // Area quadrature: normalize by the analytic shell volume so the
            // weights sum to the hull area for uniform distributions.
            let v_shell = 4.0 / 3.0 * std::f64::consts::PI * ((r + h).powi(3) - r.powi(3));
            let a_hull = 4.0 * std::f64::consts::PI * r * r;
            let w = self.parts[i].v0 * self.parts[i].jv * a_hull / v_shell;
            let f = mul(t, w);
            self.body.v = add(self.body.v, mul(f, dt / bm));
            self.body_acc = add(self.body_acc, mul(f, dt)); // telemetry
            ftot = add(ftot, f);
        }
        // Compact-support reaction (directive §5.3, run G): the displaced
        // water's weight returns through the NEAR field, not the whole
        // pool — uniform distribution was nonlocal (flagged in review).
        // Support radius Rc = r + 4dx; uniform decrement inside = exact
        // momentum opposite with interface locality. Totals stay exact for
        // any support mass; empty support (body in vacuum) skips.
        let rc = r + 4.0 * self.grid.dx;
        let mut mloc = 0.0f64;
        for p in self.parts.iter() {
            let d = sub(p.x, self.body.x);
            if dot(d, d).sqrt() < rc { mloc += p.m; }
        }
        if mloc > 0.0 {
            let dv = mul(ftot, -dt / mloc);
            for p in self.parts.iter_mut() {
                let d = sub(p.x, self.body.x);
                if dot(d, d).sqrt() < rc { p.v = add(p.v, dv); }
            }
        }
    }
    /// Robust free-surface estimator: mean height of the top 0.5% of
    /// particles. Max-y is corrupted by single ejecta spikes; upper-mean
    /// measures 3/4 depth on a uniform column. Top-fraction sits on the
    /// bulk surface in both regimes (spike bias ~1cm at current counts).
    fn surface(&self) -> f64 {
        let mut hs: Vec<f64> = self.parts.iter().map(|p| p.x[1]).collect();
        let k = (hs.len() / 200).max(1);
        hs.sort_by(|a, b| b.partial_cmp(a).unwrap());
        hs[..k].iter().sum::<f64>() / k as f64
    }
    fn matter_p(&self) -> V3 {
        let mut p = [0.0; 3];
        for q in self.parts.iter() { p = add(p, mul(q.v, q.m)); }
        p
    }
    fn matter_m(&self) -> f64 { self.parts.iter().map(|p| p.m).sum() }
}

/// Fill an axis box with particles, `ppc` per cell per dim.
fn fill(parts: &mut Vec<Particle>, cells: usize, lo: V3, hi: V3, model: u8, rho: f64, p0: f64, p1: f64, ppc: usize) {
    let dx = 1.0 / cells as f64;
    let v0 = dx * dx * dx / (ppc * ppc * ppc) as f64;
    // Track B: rho is intrinsic; bulk mass discounts the pore fraction.
    let poro = if model == GRANULAR { 0.4 } else { 0.0 };
    let m = rho * (1.0 - poro) * v0;
    let nx = ((hi[0] - lo[0]) / dx * ppc as f64) as usize;
    let ny = ((hi[1] - lo[1]) / dx * ppc as f64) as usize;
    let nz = ((hi[2] - lo[2]) / dx * ppc as f64) as usize;
    for i in 0..nx { for j in 0..ny { for k in 0..nz {
        parts.push(Particle {
            x: [lo[0] + (i as f64 + 0.5) / ppc as f64 * dx,
                lo[1] + (j as f64 + 0.5) / ppc as f64 * dx,
                lo[2] + (k as f64 + 0.5) / ppc as f64 * dx],
            v: [0.0; 3], f: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], c: [0.0; 9], jv: 1.0,
            m, v0, model, p0, p1, pp: 0.0,
            // Track B: phase and microstructure derive from the model KIND here
            // (fixture convenience); the engine never branches on model names,
            // only on phase/microstructure/constitutive state. rho is the
            // INTRINSIC (grain) density; bulk density = rho*(1-poro), so a
            // porous pack carries less mass per volume without changing what
            // the grains are. Quartz grains: 2650 at poro 0.4 -> bulk 1590.
            phase: if model == LIQUID { LIQUID_PH } else { SOLID_PH }, poro: poro,
        });
    }}}
}

/// f1: hydrostatic. Liquid block at rest; pressure by height must track rho*g*h.
/// Optional argv: [cells [steps]]. Defaults 24 / 8000.
///
/// Validity bounds (measured, not assumed): grade bins 2..5 only
/// (h 0.156..0.344). The top 2 bins sit inside the free-surface roughness
/// layer (~2dx: halo force loss + surface discretization, reads low) and
/// the bottom bin is carried partly by the floor velocity projection
/// (reads low at 24, over at 32). Boundary-error acceleration scales ~1/dx,
/// so this prototype does NOT converge under refinement at walls: 32
/// churns harder than 24. Proper wall BCs (ghost nodes / cut-cell) are an
/// architectural gate, same class as the engine's contact defects.
fn f1() -> bool {
    let cells = env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(24usize);
    let nsteps: usize = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(8000);
    let dx = 1.0 / cells as f64;
    let mut sim = Sim {
        parts: Vec::new(), grid: Grid::new(cells, dx), dt: 5e-4,
        g: [0.0, -9.81, 0.0],
        body: Body { x: [0.5, 2.0, 0.5], v: [0.0; 3], m: 1.0, r: 0.01, dynamic: false },
        wall_acc: [0.0; 3], grav_acc: [0.0; 3], extra_acc: [0.0; 3], body_acc: [0.0; 3], div0: 0.0, div1: 0.0, ndiv: 0, proj: 0, proj_acc: [0.0; 3], ida: 0.0, idb: 0.0, idn: 0, wbsum: 0.0, wbn: 0, sdiv: 0.0,
    };
    // Liquid: bulk 2e5 Pa, viscosity 2.0 Pa s (damps to rest fast; statics unaffected).
    // Seeded resting near the floor (box bottom half a cell up): the old 0.05 bottom gap made
    // the whole pool drop 5 cm at t=0 and slam, corrupting F permanently
    // (the liquid keeps shear history — no return mapping). See f1 note.
    // Consistent equilibrium init: uniform lattice + stratified J excites a
    // tank-scale seiche (viscous damping time ~ rho L^2 / mu ~ 100 s, so it
    // never dies within a run and instant sampling catches +/-30% swings).
    // Seed positions pre-compressed AND F preset to analytic J(y), so the
    // run starts at discrete equilibrium to first order. Fill top is raised
    // so the settled surface lands at ~0.5.
    let lo = 0.5 / cells as f64;
    let surf0 = 0.506;
    let alpha = 1000.0 * 9.81 / bulk(); // rho g / K
    fill(&mut sim.parts, cells, [0.05, lo, 0.05], [0.95, surf0, 0.95], LIQUID, 1000.0, bulk(), 2.0, 2);
    for p in sim.parts.iter_mut() {
        let y = p.x[1];
        p.x[1] = y - alpha * (surf0 * y - 0.5 * y * y);
        let jt = 1.0 / (1.0 + alpha * (surf0 - p.x[1]));
        let c = jt.powf(1.0 / 3.0);
        p.f = [c, 0.0, 0.0, 0.0, c, 0.0, 0.0, 0.0, c];
        p.jv = jt;
        // Split-mode consistent init: pp starts at the equilibrium EOS value
        // for the seeded compression (like jv=jt seeding). pp=0 with jt<1 is
        // a pressure vacuum that collapses the pool before the constraint
        // solve can respond (run K blowup). The split governs EVOLUTION;
        // initial data stays honest equilibrium.
        p.pp = p.p0 * (1.0 / jt - 1.0);
    }
    println!("  seeded {} particles", sim.parts.len());
    if std::env::var("MPM_SPLIT").ok().as_deref() == Some("1") {
        let (mut s, mut n) = (0.0f64, 0usize);
        for p in sim.parts.iter() { if p.phase == LIQUID_PH { s += p.pp; n += 1; } }
        println!("  split seed: sum pp {s:.1} Pa over {n} liquid particles (mean {:.1})", s / n.max(1) as f64);
    }
    let x0: Vec<V3> = sim.parts.iter().map(|p| p.x).collect();
    let m0 = sim.matter_m();
    // Time-averaged pressure: accumulate bins over the last TAIL steps so a
    // residual seiche averages out instead of biasing an instant sample.
    let mut bins = vec![(0.0f64, 0usize, 0.0f64); 8];
    let tail = 2000.min(nsteps);
    // Lab procedure (opt-in via MPM_SETTLE_DAMP, e.g. 0.98): velocity-damped
    // settle PREFIX (first 3000 steps) to prepare a quiescent pool, then
    // free evolution. Damping is initial-condition preparation, not physics:
    // the gate path (env absent) is untouched. Lets f1-c measure the TRUE
    // equilibrium residual instead of slosh dynamics.
    let settle_damp: Option<f64> = std::env::var("MPM_SETTLE_DAMP").ok().and_then(|s| s.parse().ok());
    let split_b: bool = std::env::var("MPM_SPLIT").ok().as_deref() == Some("1"); // hoisted: bins read pp in split mode
    // Split-mode seed check: mean pp right after seeding (must ~= equilibrium
    // profile mean; if the bins later read low, pp drained in evolution).
    for s in 0..nsteps {
        sim.step();
        if let Some(d) = settle_damp { if s < 3000 { for p in sim.parts.iter_mut() { p.v = mul(p.v, d); } } }
        if s + tail >= nsteps {
            let surf_now = sim.parts.iter().map(|p| p.x[1]).fold(0.0f64, f64::max);
            for p in sim.parts.iter() {
                let h = surf_now - p.x[1]; // depth below instantaneous surface
                if h < 0.0 { continue; }
                let b = ((h / 0.5) * 8.0) as usize;
                if b >= 8 { continue; }
                let j = p.jv.max(0.3); // liquid volumetric state, not det(F)
                // Split mode: bins read the constraint pressure (pp), the live
                // force source; the EOS print of fossil jv would misreport.
                bins[b].0 += if split_b { p.pp } else { bulk() * (1.0 / j - 1.0) };
                bins[b].1 += 1;
                bins[b].2 += j;
            }
        }
        if s % 1000 == 999 {
            // KE time series: distinguishes a decaying transient sampled at
            // bad phase from continuous energy injection (this caught the
            // mid-run breaking burst that a two-point sample misread as
            // resolution divergence).
            let mut top = 0.0f64;
            let mut bot = 0.0f64;
            let mut ymin = 0.0f64;
            let mut ke = 0.0f64;
            for p in sim.parts.iter() {
                let v = dot(p.v, p.v).sqrt();
                ke += 0.5 * p.m * v * v;
                if p.x[1] > 0.25 { top = top.max(v); } else { bot = bot.max(v); }
                ymin = ymin.min(p.x[1]);
            }
            println!("  step {}: ke {ke:.6} vmax top {top:.4} bottom {bot:.4} ymin {ymin:.4}", s + 1);
        }
        // Split drain timeline (opt-in only): mean pp every 100 steps shows
        // WHEN pp drains (early transient crash vs steady drain). Decides
        // whether the fix is transient startup or the formulation itself.
        if split_b && s % 100 == 99 {
            let (mut s1, mut n1) = (0.0f64, 0usize);
            for p in sim.parts.iter() { if p.phase == LIQUID_PH { s1 += p.pp; n1 += 1; } }
            println!("  split step {}: mean pp {:.1} Pa", s + 1, s1 / n1.max(1) as f64);
        }
    }
    assert!((sim.matter_m() - m0).abs() < 1e-9 * m0, "mass must be exact");
    // TEMP DIAGNOSTIC: direction of the bottom current. Remove after fix.
    {
        let (mut mvx, mut mvy, mut n) = (0.0f64, 0.0f64, 0usize);
        for p in sim.parts.iter() {
            if p.x[1] < 0.125 {
                mvx += p.v[0].abs(); mvy += p.v[1].abs(); n += 1;
            }
        }
        println!("  bottom layer: mean|vx|={:.3} mean|vy|={:.3} n={n}", mvx / n as f64, mvy / n as f64);
    }
    println!("f1 pressure by depth (time-averaged over last {tail} steps):");
    let surf = sim.parts.iter().map(|p| p.x[1]).fold(0.0f64, f64::max);
    let ymin = sim.parts.iter().map(|p| p.x[1]).fold(0.0f64, f64::min);
    println!("  y-range [{ymin:.4}, {surf:.4}]");
    let jmean = sim.parts.iter().map(|p| p.jv).sum::<f64>() / sim.parts.len() as f64;
    println!("  surface {surf:.3} (started ~0.5), mean J {jmean:.4}");
    // Surface position: settled surface must sit within 2dx of analytic.
    let mut ok = true;
    let surf_err = (surf - 0.5).abs() * cells as f64; // in cells
    println!("  surface offset {surf_err:.2} cells (allow 2)");
    if surf_err > 2.0 { ok = false; }
    for (i, (s, n, js)) in bins.iter().enumerate() {
        if *n == 0 {
            if i >= 2 && i <= 5 { ok = false; }
            continue;
        }
        let h = (i as f64 + 0.5) / 8.0 * 0.5; // bins keyed by depth directly
        let (mean, theory) = (s / *n as f64, 1000.0 * 9.81 * h);
        println!("  h={h:.3}: {mean:.0} Pa vs {theory:.0} Pa (mean J {:.4})", js / *n as f64);
        if i >= 2 && i <= 5 && (mean - theory).abs() > 0.30 * theory.max(500.0) { ok = false; }
    }
    // Quiescence: max speed must be small.
    let vmax = sim.parts.iter().map(|p| dot(p.v, p.v).sqrt()).fold(0.0f64, f64::max);
    let drift = sim.parts.iter().zip(x0.iter())
        .map(|(p, x)| dot(sub(p.x, *x), sub(p.x, *x)).sqrt())
        .fold(0.0f64, f64::max);
    println!("f1 max speed {vmax:.4} m/s, max drift {drift:.5} m, mass err 0 (exact)");
    // Section B diagnostic (f1-c, first cut): discrete hydrostatic force
    // balance. Depth bins can hide local imbalance, so measure the nodal
    // residual a = f/m + g over settled bulk-liquid nodes (mean/max).
    // A well-balanced discretization drives this to ~0 node-wise; a large
    // max with passing bins means cancellation of local errors, not true
    // equilibrium. Wall-adjacent nodes excluded (their residual leaves as
    // booked wall impulse). Diagnostic only — not yet a gate.
    {
        let n = sim.grid.n as i32;
        let dx = sim.grid.dx;
        let mcut = sim.matter_m() / sim.parts.len() as f64;
        let (mut rsum, mut rmax, mut rn) = (0.0f64, 0.0f64, 0usize);
        // Signed-div localization (same visit): is the +0.016/s expansion bias
        // floor-driven (wall-eats-compression survivor bias), surface-driven,
        // or uniform? Per-quartile signed means answer it directly.
        let (mut sqsum, mut sqn) = ([0.0f64; 4], [0usize; 4]);
        // Per-depth max residual: localizes the worst imbalance (free surface?
        // floor? mid-pool?). 4 quartiles by node height y in [0, 1].
        let mut qmax = [0.0f64; 4];
        let mut qn = [0usize; 4];
        for i in 0..n { for j in 0..n { for k in 0..n {
            let x = (i - 2) as f64 * dx;
            let y = (j - 2) as f64 * dx;
            let z = (k - 2) as f64 * dx;
            if x < 2.0 * dx || x > 1.0 - 2.0 * dx || y < 2.0 * dx || y > 1.0 - 2.0 * dx || z < 2.0 * dx || z > 1.0 - 2.0 * dx { continue; }
            // Signed-div central differences on the post-step velocity field.
            let cq = |a: i32| a.clamp(0, n - 1);
            let gv = |a: i32, b: i32, c: i32, e: usize| sim.grid.nodes[((cq(a) * n + cq(b)) * n + cq(c)) as usize].v[e];
            let sd = (gv(i + 1, j, k, 0) - gv(i - 1, j, k, 0) + gv(i, j + 1, k, 1) - gv(i, j - 1, k, 1) + gv(i, j, k + 1, 2) - gv(i, j, k - 1, 2)) / (2.0 * dx);
            let nd = &sim.grid.nodes[((i * n + j) * n + k) as usize];
            if nd.m < mcut || nd.liq < 0.5 * nd.m { continue; }
            let ax = nd.f[0] / nd.m;
            let ay = nd.f[1] / nd.m - 9.81;
            let az = nd.f[2] / nd.m;
            let r = (ax * ax + ay * ay + az * az).sqrt();
            rsum += r; rn += 1; rmax = rmax.max(r);
            let q = (y * 4.0).floor().clamp(0.0, 3.0) as usize;
            qn[q] += 1; qmax[q] = qmax[q].max(r);
            sqsum[q] += sd; sqn[q] += 1;
        }}}
        println!("  force residual: mean {x:.3e} m/s^2, max {y:.3e} m/s^2 over {rn} bulk nodes (well-balanced target ~0)",
            x = rsum / rn.max(1) as f64, y = rmax);
        println!("  residual by height quartile (0=bottom): [{:.2e}, {:.2e}, {:.2e}, {:.2e}] n={:?}",
            qmax[0], qmax[1], qmax[2], qmax[3], qn);
        println!("  signed div by quartile: [{:+.3e}, {:+.3e}, {:+.3e}, {:+.3e}]",
            sqsum[0] / sqn[0].max(1) as f64, sqsum[1] / sqn[1].max(1) as f64,
            sqsum[2] / sqn[2].max(1) as f64, sqsum[3] / sqn[3].max(1) as f64);
    }
    // State-ownership audit: jv (divergence-evolved, LIVE for liquid stress)
    // vs det(F) (affine-evolved, DEAD for liquids). Seeded equal (isotropic
    // F, jv=jt); they diverge under shear by construction. The gap quantifies
    // dead-F shear drift. A future unified volume owner must drive this to ~0.
    {
        let (mut ssum, mut smax, mut sn) = (0.0f64, 0.0f64, 0usize);
        for p in sim.parts.iter() {
            if p.phase != LIQUID_PH { continue; }
            let d = (p.jv - det(p.f)).abs();
            ssum += d; sn += 1; smax = smax.max(d);
        }
        println!("  volume-ownership gap |jv-detF|: mean {x:.3e}, max {y:.3e} over {sn} liquid particles",
            x = ssum / sn.max(1) as f64, y = smax);
    }
    println!("  projection: mean|div| before {:.3e} after {:.3e} over {} steps", sim.div0 / sim.ndiv as f64, sim.div1 / sim.ndiv as f64, sim.ndiv);
    // Signed-div verdict: ~0 with nonzero |div| means zero-mean noise (the
    // projection then feeds noise into pp); systematic + means real net
    // expansion driving the pp drain.
    println!("  signed div mean {:+.3e} /s (vs |div| above)", sim.sdiv / sim.ndiv.max(1) as f64);
    // Idempotence verdict: second-solve pre-div e0 vs first-solve post-div.
    // Compatible operators: e0 ~= d1 (nothing new introduced), e1 <= e0.
    // Incompatible: e0 >> d1 (the correction creates divergence).
    if split_b && sim.wbn > 0 {
        println!("  split write-back: mean SIGNED sampled dp {:+.3e} Pa over {} samples (bias check: nonzero drains/pumps pp)",
            sim.wbsum / sim.wbn as f64, sim.wbn);
    }
    if sim.idn > 0 {
        println!("  proj idempotence: first {:.3e}->{:.3e}, second {:.3e}->{:.3e} over {} steps",
            sim.div0 / sim.ndiv as f64, sim.div1 / sim.ndiv as f64,
            sim.ida / sim.idn as f64, sim.idb / sim.idn as f64, sim.idn);
    }
    if vmax > 0.15 { ok = false; }
    println!("f1 {}", if ok { "PASS" } else { "FAIL" });
    ok
}

/// f2: buoyancy sweep. Spheres of 500 and 1500 kg/m3 released at mid-depth.
fn f2() -> bool {
    let cells = 24usize;
    // Optional argv: release steps (default 15000). Long runs test the
    // timescale hypothesis H1 (sinker creep vs jacket stall).
    let nrel: usize = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(15000);
    let dx = 1.0 / cells as f64;
    let mut ok = true;
    for rho_b in [500.0, 1500.0] {
        let mut sim = Sim {
            parts: Vec::new(), grid: Grid::new(cells, dx), dt: 2e-4,
            g: [0.0, -9.81, 0.0],
            body: Body { x: [0.5, 0.3, 0.5], v: [0.0; 3], m: 1.0, r: 0.08, dynamic: true },
            wall_acc: [0.0; 3], grav_acc: [0.0; 3], extra_acc: [0.0; 3], body_acc: [0.0; 3], div0: 0.0, div1: 0.0, ndiv: 0, proj: 0, proj_acc: [0.0; 3], ida: 0.0, idb: 0.0, idn: 0, wbsum: 0.0, wbn: 0, sdiv: 0.0,
        };
        sim.body.m = rho_b * 4.0 / 3.0 * std::f64::consts::PI * 0.08f64.powi(3);
        let lo = 0.5 / cells as f64;
        fill(&mut sim.parts, cells, [0.05, lo, 0.05], [0.95, 0.5, 0.95], LIQUID, 1000.0, bulk(), 0.3, 2);
        // Consistent-equilibrium init (f1 procedure): uniform lattice + jv=1
        // starts O(cell) from discrete equilibrium, and at high K the cold
        // start slams 10x harder and the hold never settles (surface 0.538).
        // Seed positions pre-compressed AND jv preset to analytic J(y).
        let alpha = 1000.0 * 9.81 / bulk();
        for p in sim.parts.iter_mut() {
            let y = p.x[1];
            p.x[1] = y - alpha * (0.5 * y - 0.5 * y * y);
            let jt = 1.0 / (1.0 + alpha * (0.5 - p.x[1]));
            let c = jt.powf(1.0 / 3.0);
            p.f = [c, 0.0, 0.0, 0.0, c, 0.0, 0.0, 0.0, c];
            p.jv = jt;
            // Split-mode consistent init (see f1 seeding note): pp starts at
            // the equilibrium EOS value, not vacuum.
            p.pp = p.p0 * (1.0 / jt - 1.0);
        }
        // Settle the pool with the body HELD FIXED first: cold release inside
        // the water otherwise detonates the overlap region (first-step
        // exclude() teleports + momentum exchange) and the transient never
        // resembles a buoyancy experiment. Hold, settle, then release.
        sim.body.dynamic = false;
        // Damped hold (f3 procedure): tank-scale seiche never dies in-run, so
        // an undamped hold releases into a random crest. Damping is lab
        // procedure (quiescent initial condition), not physics.
        for _ in 0..3000 { sim.step(); for p in sim.parts.iter_mut() { p.v = mul(p.v, 0.98); } }
        sim.body.dynamic = true;
        // Phase-separated contact telemetry: hold-phase booking (fixed body,
        // settling slam) never moves anything; only the post-release rate is
        // a force. Release share = end print minus this baseline.
        println!("  release: body_acc_y hold-phase {:.3} N s", sim.body_acc[1]);
        // Long post-release window with trajectories for BOTH bodies: this
        // distinguishes slow viscous/squeeze-film creep (still moving) from
        // a jammed shell arch (stuck). Print every 1500 steps (0.3 s).
        println!("  traj (step height vy):");
        for s in 0..nrel {
            sim.step();
            if s % 1500 == 0 { println!("  {s} {:.3} {:+.3}", sim.body.x[1], sim.body.v[1]); }
        }
        let c = sim.body.x[1];
        let v = dot(sim.body.v, sim.body.v).sqrt();
        println!("f2 rho={rho_b}: center {c:.3} m, speed {v:.3} m/s");
        // Diagnostic (shell probe): occupancy + volumetric state around the
        // hull. Lift needs water AT the hull; a persistent cavity (count
        // deficit) or expanded shell (jv>1) means the contact excavates
        // instead of transmitting pressure.
        {
            let r = sim.body.r;
            let (mut nsh, mut jin, mut jsh, mut nall) = (0usize, 0.0f64, 0.0f64, 0usize);
            let mut jall = 0.0f64;
            for p in sim.parts.iter() {
                let d = sub(p.x, sim.body.x);
                let dist = dot(d, d).sqrt();
                nall += 1; jall += p.jv;
                if dist > r && dist < r + 2.0 * sim.grid.dx {
                    nsh += 1; jsh += p.jv;
                }
                if dist < r { jin += 1.0; }
            }
            println!("  contact impulse y: {:.3} N s (over {} steps), surface {:.3} m", sim.body_acc[1], 3000 + nrel, sim.surface());
            println!("  shell: n={nsh} mean_jv={:.4} inside={jin:.0} bulk_mean_jv={:.4}",
                if nsh > 0 { jsh / nsh as f64 } else { f64::NAN }, jall / nall as f64);
        }
        // Emergence criteria (direction + neighborhood, NOT calibration):
        // the floater must rise well above release (0.30) toward its
        // ~0.45 draft equilibrium, the sinker must sink well below release
        // toward the floor. Timescales and centimeter precision are drag/
        // contact calibration work, explicitly out of scope here.
        if rho_b < 1000.0 {
            if !(c > 0.36 && v < 0.3) { ok = false; }
        } else {
            if !(c < 0.29 && v < 0.3) { ok = false; }
        }
    }
    println!("f2 {}", if ok { "PASS" } else { "FAIL" });
    ok
}

/// f3: drop + momentum ledger. Dense sphere falls into the tank; matter +
/// body momentum change must equal wall + gravity impulses (< 1% over the
/// settled window; the impact transient is reported, not gated).
fn f3() -> bool {
    let cells = 24usize;
    let dx = 1.0 / cells as f64;
    let mut sim = Sim {
        parts: Vec::new(), grid: Grid::new(cells, dx), dt: 2e-4,
        g: [0.0, -9.81, 0.0],
        body: Body { x: [0.5, 0.65, 0.5], v: [0.0, 0.0, 0.0], m: 1.0, r: 0.08, dynamic: true },
        wall_acc: [0.0; 3], grav_acc: [0.0; 3], extra_acc: [0.0; 3], body_acc: [0.0; 3], div0: 0.0, div1: 0.0, ndiv: 0, proj: 0, proj_acc: [0.0; 3], ida: 0.0, idb: 0.0, idn: 0, wbsum: 0.0, wbn: 0, sdiv: 0.0,
    };
    sim.body.m = 2000.0 * 4.0 / 3.0 * std::f64::consts::PI * 0.08f64.powi(3);
    let lo = 0.5 / cells as f64;
    fill(&mut sim.parts, cells, [0.05, lo, 0.05], [0.95, 0.5, 0.95], LIQUID, 1000.0, bulk(), 0.3, 2);
    // Settle the pool with the drop mass HELD in air first: the ledger must
    // verify exchanges on a clean drop, not on the t=0 seeding slam.
    // The hold runs CRITICALLY DAMPED (v *= 0.98/step): tank-scale seiche
    // modes have ~667 s viscous times and never die within a run, so an
    // undamped hold releases into a random crest. Damping is lab procedure
    // (quiescent initial condition), not physics — books reset at release.
    sim.body.dynamic = false;
    for _ in 0..3000 {
        sim.step();
        for p in sim.parts.iter_mut() { p.v = mul(p.v, 0.98); }
    }
    sim.body.dynamic = true;
    // Fresh books at release: the hold phase accumulated wall/gravity/
    // extrapolation impulses that predate the experiment (this once faked
    // a step-0 residual of ~90 by counting 3000 hold steps as error).
    sim.wall_acc = [0.0; 3]; sim.grav_acc = [0.0; 3]; sim.extra_acc = [0.0; 3]; sim.body_acc = [0.0; 3]; sim.div0 = 0.0; sim.div1 = 0.0; sim.ndiv = 0; sim.proj_acc = [0.0; 3];
    // Pre-drop compression baseline: the displacement check must count only
    // drop-induced compression, not the pre-existing hydrostatic kind.
    let j0 = sim.parts.iter().map(|p| p.jv).sum::<f64>() / sim.parts.len() as f64;
    // Release surface datum: the 0.5 fill top is NOT the settled surface
    // (~0.485 after the hold), so an absolute datum fakes a displacement
    // deficit. Top-fraction estimator (see surface()).
    let surf_rel = sim.surface();
    let mut above_rel = 0.0;
    for p in sim.parts.iter() { if p.x[1] > surf_rel { above_rel += p.v0; } }
    let p_init = add(sim.matter_p(), mul(sim.body.v, sim.body.m));
    // Honest denominator: total EXCHANGED impulse (path length of wall +
    // gravity bookings), not net momentum. The old scale max(|now|,|expect|,1)
    // collapsed to 1.0 whenever the pool settled near rest and reported O(1)
    // residuals on ~0.05%-level absolute errors.
    // Gate on the SETTLED window (last 2000 steps): the drop transient is
    // reported, not gated — violent free-surface impact is a robustness
    // measurement, while conservation must hold once the pool rests.
    let nsteps = 8000usize;
    let mut worst = 0.0f64;
    let mut worst_set = 0.0f64;
    let mut wstep = 0usize;
    let mut path = 0.0f64;
    let (mut pw, mut pg) = (sim.wall_acc, sim.grav_acc);
    for s in 0..nsteps {
        sim.step();
        let now = add(sim.matter_p(), mul(sim.body.v, sim.body.m));
        // Wall sign: wall_acc books REMOVED momentum R = m*v_zeroed. Stopping
        // a fall (R < 0) pushes the matter UP, so the wall's impulse on the
        // system is -R. (A + sign here once faked an O(1) ledger failure
        // with err/path pinned at ~1 while the physics was exact.)
        // extra_acc (halo extrapolation + phenomenological drag) ADDS
        // momentum to the system from no physical counterparty (grid gains
        // via extrapolation, body gains via drag), so it enters expect with
        // a PLUS sign — opposite to wall_acc, which REMOVES momentum.
        // (A minus here once doubled its contribution.) It is still
        // reported apart: the ledger verifies PHYSICAL exchanges, and the
        // non-physical share is quoted on its own line below.
        // proj_acc enters PLUS-signed: the correction adds grid momentum with
        // no physical counterparty (same class as extra_acc); wall re-clamp
        // removals ride inside wall_acc with its MINUS sign (see step()).
        let expect = add(p_init, sub(add(add(sim.grav_acc, sim.extra_acc), sim.proj_acc), sim.wall_acc));
        let err = sub(now, expect);
        let dw = sub(sim.wall_acc, pw); let dg = sub(sim.grav_acc, pg);
        path += dot(dw, dw).sqrt() + dot(dg, dg).sqrt();
        pw = sim.wall_acc; pg = sim.grav_acc;
        let r = dot(err, err).sqrt() / path.max(1.0);
        if r > worst { worst = r; wstep = s; }
        if s + 2000 >= nsteps && r > worst_set { worst_set = r; }
        if s == 0 || s % 2000 == 1999 {
            let evec = sub(now, expect);
            println!("  step {}: residual {r:.2e} (path {:.0}) err=({:+.2},{:+.2},{:+.2}) now_y={:+.2} grav_y={:+.2} wall_y={:+.2} extra_y={:+.2} proj_y={:+.2}",
                s + 1, path, evec[0], evec[1], evec[2], now[1], sim.grav_acc[1], sim.wall_acc[1], sim.extra_acc[1], sim.proj_acc[1]);
        }
    }
    let extra_share = dot(sim.extra_acc, sim.extra_acc).sqrt() / path.max(1.0);
    let proj_share = dot(sim.proj_acc, sim.proj_acc).sqrt() / path.max(1.0);
    println!("f3 ledger worst {worst:.2e} at step {wstep}, settled-window worst {worst_set:.2e} (extrapolation share {extra_share:.2e}, projection share {proj_share:.2e})");
    // Phase 2 — damped settle, then STATIC displacement measurement. The
    // drop leaves an undamped seiche (~0.6-1 s period) that no affordable
    // time window averages out; measuring volume on a sloshing pool
    // aliases crests into the signal (faked a 50% excess). Damping here is
    // measurement procedure (books already closed in phase 1), not physics.
    for _ in 0..2000 {
        sim.step();
        for p in sim.parts.iter_mut() { p.v = mul(p.v, 0.95); }
        sim.body.v = mul(sim.body.v, 0.95);
    }
    // Displaced volume vs the RELEASE surface datum on the QUIET pool.
    let mut above = 0.0;
    for p in sim.parts.iter() {
        if p.x[1] > surf_rel { above += p.v0; }
    }
    let surf_end_r = sim.surface();
    let sub_h = (surf_end_r - (sim.body.x[1] - 0.08)).clamp(0.0, 0.16);
    let sub_v = std::f64::consts::PI * sub_h * sub_h * (0.08 - sub_h / 3.0);
    println!("f3 liquid above release surface {surf_rel:.3} (quiet {above:.4} - pre {above_rel:.4} = diff {:.4}) vs submerged {sub_v:.4} m3", above - above_rel);
    let jmean = sim.parts.iter().map(|p| p.jv).sum::<f64>() / sim.parts.len() as f64;
    let surf_end = sim.parts.iter().map(|p| p.x[1]).fold(0.0f64, f64::max);
    let vmax_end = sim.parts.iter().map(|p| dot(p.v, p.v).sqrt()).fold(0.0f64, f64::max);
    println!("  end: body y={:.3} surface {surf_end:.3} mean J {jmean:.4} vmax {vmax_end:.4}", sim.body.x[1]);
    // Volume-conserving displacement check: displaced water = raised above
    // the release surface + absorbed by drop-induced bulk compression.
    // det(F) liquids freeze impact compression permanently (no J
    // relaxation), so the raw above-surface number reads low; the
    // baseline-corrected one must close.
    let v0tot: f64 = sim.parts.iter().map(|p| p.v0).sum();
    let corrected = (above - above_rel) + (j0 - jmean) * v0tot;
    println!("  compression-corrected displaced {corrected:.4} m3 vs {sub_v:.4} m3 (j0 {j0:.4})");
    // Ledger gate: settled-window residual must sit within the named
    // structural floor (~2.7%: boundary-fold interpolation + APIC
    // C-reservoir parking + undamped-seiche ratchet). Production needs
    // boundary-conforming gradients (ghost nodes); the prototype bounds it.
    // Displacement gate: the drop is deliberately gentle (0.65 release)
    // because violent impact permanently densifies the pool (frozen det(F),
    // no J relaxation) and contaminates the body-share signal. The violent
    // regime returns when J relaxation exists.
    let ok = worst_set < 0.035 && (corrected - sub_v).abs() < 0.30 * sub_v;
    println!("f3 {}", if ok { "PASS" } else { "FAIL" });
    ok
}

/// f4: granular burial. Same stack as f2 (ghost stress + soft grid + full
/// traction + stray filter), GRANULAR surroundings (Drucker-Prager, friction
/// slope p1, cohesion from porosity via track B). A light sphere released
/// above the sand must be SUPPORTED (bearing capacity); a heavy sphere
/// released inside must PENETRATE and settle below the surface but above the
/// floor. Emergence gates (direction + separation), not calibration: sand
/// has no analytic draft, so the gate is that ONE law separates the two
/// densities — the matter-generality proof for frictional matter.
fn f4() -> bool {
    let cells = 24usize;
    let dx = 1.0 / cells as f64;
    let mut ok = true;
    let mut centers = [0.0f64; 2];
    let mut speeds = [0.0f64; 2];
    for (ii, rho_b) in [500.0, 3000.0].iter().enumerate() {
        // Light rests onto the surface (drop 3 cm); heavy starts buried.
        let y0 = if *rho_b < 1000.0 { 0.56 } else { 0.30 };
        let mut sim = Sim {
            parts: Vec::new(), grid: Grid::new(cells, dx), dt: 2e-4,
            g: [0.0, -9.81, 0.0],
            body: Body { x: [0.5, y0, 0.5], v: [0.0; 3], m: 1.0, r: 0.08, dynamic: true },
            wall_acc: [0.0; 3], grav_acc: [0.0; 3], extra_acc: [0.0; 3], body_acc: [0.0; 3], div0: 0.0, div1: 0.0, ndiv: 0, proj: 0, proj_acc: [0.0; 3], ida: 0.0, idb: 0.0, idn: 0, wbsum: 0.0, wbn: 0, sdiv: 0.0,
        };
        sim.body.m = rho_b * 4.0 / 3.0 * std::f64::consts::PI * 0.08f64.powi(3);
        // Sand bed: rho 1600, shear stiffness 2e5 (mu = 1e5 >> lithostatic
        // ~8 kPa: stiff grains), friction slope 0.5. No analytic seed (no
        // lithostatic closed form under yield); uniform fill + damped hold.
        let lo = 0.5 / cells as f64;
        fill(&mut sim.parts, cells, [0.05, lo, 0.05], [0.95, 0.45, 0.95], GRANULAR, 2650.0, 2e5, 0.5, 2); // quartz grains, bulk 1590
        // Damped hold with the body fixed (f2/f3 procedure): the pack seats
        // without seiche, but the cold fill still needs to settle.
        sim.body.dynamic = false;
        for _ in 0..3000 { sim.step(); for p in sim.parts.iter_mut() { p.v = mul(p.v, 0.98); } }
        sim.body.dynamic = true;
        println!("  traj (step height vy):");
        for s in 0..15000 {
            sim.step();
            if s % 1500 == 0 { println!("  {s} {:.3} {:+.3}", sim.body.x[1], sim.body.v[1]); }
        }
        let c = sim.body.x[1];
        let v = dot(sim.body.v, sim.body.v).sqrt();
        println!("f4 rho={rho_b}: center {c:.3} m, speed {v:.3} m/s, surface {:.3} m", sim.surface());
        centers[ii] = c; speeds[ii] = v;
    }
    // Gates: light supported at/above the sand surface (~0.45, embedment
    // tolerance 3 cm); heavy buried below release (0.30) but off the floor
    // (rest = 0.08); the two separated by a margin; both slow at the end.
    if !(centers[0] > 0.42 && speeds[0] < 0.05) { ok = false; }
    if !(centers[1] < 0.28 && centers[1] > 0.10 && speeds[1] < 0.05) { ok = false; }
    if !(centers[0] - centers[1] > 0.08) { ok = false; }
    println!("f4 {}", if ok { "PASS" } else { "FAIL" });
    ok
}
/// f5: elastic bounce. A soft ball (fixed-corotated) dropped onto the floor
/// must squash and rebound; a stiffer ball squashes LESS. Moduli sweep, not
/// calibration: corotated elasticity has no analytic drop benchmark in this
/// bench, so the gates are ordering (stiff < soft penetration) plus energy
/// return (both rebound). The wall projection is inelastic, so rebound
/// height measures what the CONSTITUTIVE law returns, not the wall.
fn f5() -> bool {
    let cells = 24usize;
    let dx = 1.0 / cells as f64;
    let mut ok = true;
    let (mut mins, mut rebs) = ([0.0f64; 2], [0.0f64; 2]);
    for (ii, e) in [1e5, 1e6].iter().enumerate() {
        let mut sim = Sim {
            parts: Vec::new(), grid: Grid::new(cells, dx), dt: 2e-4,
            g: [0.0, -9.81, 0.0],
            // Rigid body parked far away: f5 tests grid walls + the elastic
            // law only (ghost/exclude/traction all no-op out of range).
            body: Body { x: [0.5, 2.0, 0.5], v: [0.0; 3], m: 1.0, r: 0.01, dynamic: false },
            wall_acc: [0.0; 3], grav_acc: [0.0; 3], extra_acc: [0.0; 3], body_acc: [0.0; 3], div0: 0.0, div1: 0.0, ndiv: 0, proj: 0, proj_acc: [0.0; 3], ida: 0.0, idb: 0.0, idn: 0, wbsum: 0.0, wbn: 0, sdiv: 0.0,
        };
        // Soft ball r=0.08 at (0.5, 0.35, 0.5): carve a filled box to a sphere.
        fill(&mut sim.parts, cells, [0.42, 0.27, 0.42], [0.58, 0.43, 0.58], ELASTIC, 1000.0, *e, 0.3, 2);
        let c0 = [0.5, 0.35, 0.5];
        sim.parts.retain(|p| { let d = sub(p.x, c0); dot(d, d).sqrt() <= 0.08 });
        println!("  f5 E={e:.0e}: {} particles", sim.parts.len());
        let (mut minc, mut rebc) = (10.0f64, 0.0f64);
        for s in 0..8000 {
            sim.step();
            let c = sim.parts.iter().map(|p| p.x[1]).sum::<f64>() / sim.parts.len() as f64;
            if c < minc { minc = c; }
            // Rebound window: after the fall (impact ~step 1100), track max.
            if s > 2000 && c > rebc { rebc = c; }
        }
        println!("  f5 E={e:.0e}: min center {minc:.3}, rebound max {rebc:.3}");
        mins[ii] = minc; rebs[ii] = rebc;
    }
    // Gates: stiffer squashes less (ordering); both rebound (energy return
    // through the constitutive law, despite the inelastic wall).
    if !(mins[1] > mins[0]) { ok = false; }
    if !(rebs[0] > mins[0] + 0.03 && rebs[1] > mins[1] + 0.03) { ok = false; }
    println!("f5 {}", if ok { "PASS" } else { "FAIL" });
    ok
}
/// Single interior particle, no gravity: everything must stay put to machine
/// precision. Isolates transfer math from boundaries and forces.
fn f0() -> bool {
    let cells = 8usize;
    let dx = 1.0 / cells as f64;
    let mut sim = Sim {
        parts: Vec::new(), grid: Grid::new(cells, dx), dt: 1e-4,
        g: [0.0, 0.0, 0.0],
        body: Body { x: [0.5, 5.0, 0.5], v: [0.0; 3], m: 1.0, r: 0.01, dynamic: false },
        wall_acc: [0.0; 3], grav_acc: [0.0; 3], extra_acc: [0.0; 3], body_acc: [0.0; 3], div0: 0.0, div1: 0.0, ndiv: 0, proj: 0, proj_acc: [0.0; 3], ida: 0.0, idb: 0.0, idn: 0, wbsum: 0.0, wbn: 0, sdiv: 0.0,
    };
    let v0 = dx * dx * dx;
    sim.parts.push(Particle {
        x: [0.5, 0.5, 0.5], v: [0.1, -0.2, 0.05],
        f: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], c: [0.0; 9], jv: 1.0,
        m: 1000.0 * v0, v0, model: LIQUID, phase: LIQUID_PH, poro: 0.0, p0: bulk(), p1: 0.0, pp: 0.0,
    });
    for _ in 0..10 { sim.step(); }
    let p = &sim.parts[0];
    // No forces (J=1, C symmetric part ~0, mu=0): velocity must be unchanged,
    // position advected exactly, F must stay I.
    let mut fdev = 0.0f64;
    for i in 0..9 { let d = p.f[i] - if i % 4 == 0 { 1.0 } else { 0.0 }; fdev = fdev.max(d.abs()); }
    println!("f0 v={:.6?} (expect [0.1,-0.2,0.05]) x={:.6?} |F-I|max={fdev:.2e}", p.v, p.x);
    let ok = (p.v[0] - 0.1).abs() < 1e-9 && (p.v[1] + 0.2).abs() < 1e-9 && (p.v[2] - 0.05).abs() < 1e-9 && fdev < 1e-9;
    println!("f0 {}", if ok { "PASS" } else { "FAIL" });
    ok
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let which = args.get(1).map(|s| s.as_str()).unwrap_or("all");
    let mut ok = true;
    if which == "all" || which == "f0" { ok &= f0(); }
    if which == "all" || which == "f1" { ok &= f1(); }
    if which == "all" || which == "f2" { ok &= f2(); }
    if which == "all" || which == "f3" { ok &= f3(); }
    if which == "all" || which == "f4" { ok &= f4(); }
    if which == "all" || which == "f5" { ok &= f5(); }
    if !ok { std::process::exit(1); }
}







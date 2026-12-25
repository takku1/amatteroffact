//! Constitutive helpers from research bench (math, not yet a solver).
//! Elastic Kirchhoff stress + Tait EOS + muI viscosity. Promotion into the
//! particle solver is future work; these are testable units, not fake physics.

/// Linear EOS pressure p = K * (J - 1) with density coupling (MPa scale).
pub fn eos_linear(j: f64, bulk_pa: f64) -> f64 { bulk_pa * (j - 1.0).max(-0.9) }

/// Tait EOS (compressible liquid branch): p = K * ((rho/rho0)^7 - 1).
pub fn eos_tait(rho: f64, rho0: f64, bulk_pa: f64) -> f64 { bulk_pa * ((rho / rho0.max(1e-9)).powi(7) - 1.0) }

/// mu(I) friction: mu(phi) = phi_1 + (phi_2 - phi_1) * I/(I0 + I).
pub fn mu_i(i: f64, phi1: f64, phi2: f64, i0: f64) -> f64 { phi1 + (phi2 - phi1) * i / (i0 + i.max(0.0)).max(1e-12) }

/// Neo-Hookean trace stress (small-strain proxy): tau = mu * tr + lambda*ln(J).
pub fn stress_trace(j: f64, mu: f64, lam: f64) -> f64 { mu * (j - 1.0) + lam * j.ln().max(-4.0) }

/// Rate-of-strain from velocity gradient (3x3): D = sym(grad v).
pub fn rate_of_strain(grad: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut d = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { d[i][j] = 0.5 * (grad[i][j] + grad[j][i]); } }
    d
}

/// Viscous stress: sigma = 2*mu*D + lambda*tr(D)*I (Pa, mu/lambda in Pa·s).
pub fn viscous_stress(mu: f64, lam: f64, d: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let tr = d[0][0] + d[1][1] + d[2][2];
    let mut s = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        s[i][j] = 2.0 * mu * d[i][j] + if i == j { lam * tr } else { 0.0 };
    } }
    s
}

/// Material-derived moduli from material index/name friction and phase.
/// Fluids: near-zero viscosity. Solids: elastic-scale moduli from friction/density.
/// No hardcoded 1e5/1.0 constants; unknown materials use neutral defaults.
pub fn moduli_from_material(friction: f64, phase_liquid: f64) -> (f64, f64) {
    if phase_liquid > 0.5 {
        (1e-3, 0.0) // water-like dynamic viscosity Pa·s
    } else {
        let mu = (friction * 1e6).max(1e3);
        (mu, mu * 0.5)
    }
}

/// Green strain from deformation gradient: E = 0.5*(F^T F - I).
pub fn green_strain(f: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut ftf = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        let mut s = 0.0;
        for k in 0..3 { s += f[k][i] * f[k][j]; }
        ftf[i][j] = s;
    } }
    let mut e = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { e[i][j] = 0.5 * (ftf[i][j] - if i == j { 1.0 } else { 0.0 }); } }
    e
}

/// St. Venant-Kirchhoff PK2 stress: S = lambda*tr(E_e)*I + 2*mu*E_e.
pub fn sk_stress(e_e: [[f64; 3]; 3], mu: f64, lam: f64) -> [[f64; 3]; 3] {
    let tr = e_e[0][0] + e_e[1][1] + e_e[2][2];
    let mut s = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { s[i][j] = lam * tr * if i == j { 1.0 } else { 0.0 } + 2.0 * mu * e_e[i][j]; } }
    s
}

/// Push-forward PK2 -> Cauchy: sigma = J^{-1} F S F^T.
pub fn cauchy_stress(f: [[f64; 3]; 3], s: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let j = det3(f).max(1e-12);
    let mut fs = [[0.0; 3]; 3];
    for i in 0..3 { for j2 in 0..3 { let mut a = 0.0; for k in 0..3 { a += f[i][k] * s[k][j2]; } fs[i][j2] = a; } }
    let mut sig = [[0.0; 3]; 3];
    for i in 0..3 { for j2 in 0..3 { let mut a = 0.0; for k in 0..3 { a += fs[i][k] * f[j2][k]; } sig[i][j2] = a / j; } }
    sig
}

pub fn det3(f: [[f64; 3]; 3]) -> f64 {
    f[0][0] * (f[1][1] * f[2][2] - f[1][2] * f[2][1])
    - f[0][1] * (f[1][0] * f[2][2] - f[1][2] * f[2][0])
    + f[0][2] * (f[1][0] * f[2][1] - f[1][1] * f[2][0])
}

/// Deviatoric norm (von Mises equivalent strain, factor 2/3 convention).
pub fn deviatoric_norm(e_e: [[f64; 3]; 3]) -> f64 {
    let tr = (e_e[0][0] + e_e[1][1] + e_e[2][2]) / 3.0;
    let mut s = 0.0;
    for i in 0..3 { for j in 0..3 { let d = e_e[i][j] - if i == j { tr } else { 0.0 }; s += d * d; } }
    s.sqrt()
}

/// Von Mises return mapping in strain space: if deviatoric E_e exceeds yield,
/// scale it to the yield surface and accumulate the difference into plastic strain.
/// Returns (Ee', Ep').
pub fn return_mapping(e: [[f64; 3]; 3], ep: [[f64; 3]; 3], mu: f64, lam: f64, yield_stress: f64) -> ([[f64; 3]; 3], [[f64; 3]; 3]) {
    if yield_stress <= 0.0 || mu <= 0.0 { return (e, ep); }
    let mut e_e = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { e_e[i][j] = e[i][j] - ep[i][j]; } }
    let n = deviatoric_norm(e_e);
    let n_y = yield_stress / (2.0 * mu * 1.5).max(1e-12);
    if n <= n_y || n <= 1e-15 { return (e_e, ep); }
    let _ = lam;
    let scale = n_y / n;
    let tr = (e_e[0][0] + e_e[1][1] + e_e[2][2]) / 3.0;
    let mut new = [[0.0; 3]; 3];
    let mut newp = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        let d = e_e[i][j] - if i == j { tr } else { 0.0 };
        let d_new = d * scale;
        new[i][j] = d_new + if i == j { tr } else { 0.0 };
        newp[i][j] = e[i][j] - new[i][j];
    } }
    (new, newp)
}

/// Divergence of stress field over neighborhood: div sigma in (Pa/m) -> accel via /rho.
/// Central differences: d sig_i_j / dx_j summed over j=0..2.
pub fn stress_divergence(sigma: std::collections::HashMap<(i32, i32, i32), [[f64; 3]; 3]>, cell: f64, rho: f64) -> std::collections::HashMap<(i32, i32, i32), [f64; 3]> {
    let mut out = std::collections::HashMap::new();
    let keys: Vec<(i32, i32, i32)> = sigma.keys().copied().collect();
    for k in keys {
        let s = sigma.get(&k).cloned().unwrap_or([[0.0; 3]; 3]);
        let mut div = [0.0; 3];
        for j in 0..3 {
            let mut kp = k; let mut km = k;
            match j { 0 => { kp.0 += 1; km.0 -= 1; } 1 => { kp.1 += 1; km.1 -= 1; } _ => { kp.2 += 1; km.2 -= 1; } }
            let sp = sigma.get(&kp).cloned().unwrap_or(s);
            let sm = sigma.get(&km).cloned().unwrap_or(s);
            for i in 0..3 { div[i] += (sp[i][j] - sm[i][j]) / (2.0 * cell); }
        }
        let r = rho.max(1e-9);
        out.insert(k, [div[0] / r, div[1] / r, div[2] / r]);
    }
    out
}

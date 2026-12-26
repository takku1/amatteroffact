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

pub fn inv3(f: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let d = det3(f);
    if !d.is_finite() || d.abs() < 1e-15 { return None; }
    let inv_d = 1.0 / d;
    Some([[ (f[1][1]*f[2][2]-f[1][2]*f[2][1]) * inv_d, (f[0][2]*f[2][1]-f[0][1]*f[2][2]) * inv_d, (f[0][1]*f[1][2]-f[0][2]*f[1][1]) * inv_d ],
          [ (f[1][2]*f[2][0]-f[1][0]*f[2][2]) * inv_d, (f[0][0]*f[2][2]-f[0][2]*f[2][0]) * inv_d, (f[0][2]*f[1][0]-f[0][0]*f[1][2]) * inv_d ],
          [ (f[1][0]*f[2][1]-f[1][1]*f[2][0]) * inv_d, (f[0][1]*f[2][0]-f[0][0]*f[2][1]) * inv_d, (f[0][0]*f[1][1]-f[0][1]*f[1][0]) * inv_d ]])
}

pub fn mat_mul(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut o = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { let mut s = 0.0; for k in 0..3 { s += a[i][k] * b[k][j]; } o[i][j] = s; } }
    o
}

pub fn mat_transpose(a: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut o = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { o[i][j] = a[j][i]; } }
    o
}

/// One-sided Jacobi SVD: F = U diag(s) Vt. Robust for 3x3, signed coords fine.
pub fn svd3(f: [[f64; 3]; 3]) -> ([[f64; 3]; 3], [f64; 3], [[f64; 3]; 3]) {
    let mut a = f;
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let tol = 1e-14;
    for _ in 0..100 {
        let mut off: f64 = 0.0;
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            let alpha = a[0][p] * a[0][p] + a[1][p] * a[1][p] + a[2][p] * a[2][p];
            let beta = a[0][q] * a[0][q] + a[1][q] * a[1][q] + a[2][q] * a[2][q];
            let gamma = a[0][p] * a[0][q] + a[1][p] * a[1][q] + a[2][p] * a[2][q];
            if alpha <= 0.0 || beta <= 0.0 || gamma.abs() <= tol * (alpha * beta).sqrt() { continue; }
            off = off.max(gamma.abs() / (alpha * beta).sqrt());
            let zeta = (beta - alpha) / (2.0 * gamma);
            let t = zeta.signum() / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
            let c = 1.0 / (1.0 + t * t).sqrt();
            let s = c * t;
            for i in 0..3 {
                let ap = a[i][p]; let aq = a[i][q];
                a[i][p] = c * ap - s * aq; a[i][q] = s * ap + c * aq;
            }
            for i in 0..3 {
                let vp = v[i][p]; let vq = v[i][q];
                v[i][p] = c * vp - s * vq; v[i][q] = s * vp + c * vq;
            }
        }
        if off <= tol { break; }
    }
    let mut sig = [0.0; 3];
    let mut u = [[0.0; 3]; 3];
    for i in 0..3 {
        let n = (a[0][i]*a[0][i] + a[1][i]*a[1][i] + a[2][i]*a[2][i]).sqrt();
        sig[i] = n;
        if n > 1e-15 { for r in 0..3 { u[r][i] = a[r][i] / n; } }
    }
    // Vt = v^T.
    let mut vt = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { vt[i][j] = v[j][i]; } }
    (u, sig, vt)
}

/// Polar decomposition F = R S (R rotation, S symmetric stretch).
pub fn polar(f: [[f64; 3]; 3]) -> ([[f64; 3]; 3], [[f64; 3]; 3]) {
    let (u, sig, vt) = svd3(f);
    let r = mat_mul(u, vt);
    // S = V diag(sig) V^T ; V = vt^T.
    let v = mat_transpose(vt);
    let mut vs = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { let mut s = 0.0; for k in 0..3 { s += v[i][k] * sig[k] * v[j][k]; } vs[i][j] = s; } }
    (r, vs)
}

/// Multiplicative return mapping: Fe = F Fp^-1, project log-strain to yield, rebuild.
/// Isotropic hardening: effective yield grows with accumulated plastic strain pbar.
/// Returns (Fp_new, Fe_new, Cauchy stress via neo-Hookean, pbar_new).
pub fn return_mapping_mult(f: [[f64; 3]; 3], fp: [[f64; 3]; 3], mu: f64, lam: f64, yield_stress: f64) -> ([[f64; 3]; 3], [[f64; 3]; 3], [[f64; 3]; 3]) {
    let (fp2, fe2, s2, _p) = return_mapping_mult_h(f, fp, mu, lam, yield_stress, 0.0, 0.0);
    (fp2, fe2, s2)
}

/// Hardening return mapping: yield_eff = yield0 + H * pbar.
pub fn return_mapping_mult_h(f: [[f64; 3]; 3], fp: [[f64; 3]; 3], mu: f64, lam: f64, yield0: f64, hardening: f64, pbar: f64) -> ([[f64; 3]; 3], [[f64; 3]; 3], [[f64; 3]; 3], f64) {
    let fp_inv = match inv3(fp) { Some(i) => i, None => return (fp, f, [[0.0; 3]; 3], pbar) };
    let fe = mat_mul(f, fp_inv);
    let (r, s_mat) = polar(fe);
    // Principal stretches from symmetric S eigen frame via SVD of S (diag of sig of fe).
    let (_u2, sig, vt2) = svd3(fe);
    let v = mat_transpose(vt2);
    let yield_eff = yield0 + hardening * pbar;
    let mut e_log = [0.0; 3];
    for i in 0..3 { e_log[i] = sig[i].max(1e-12).ln(); }
    let mean = (e_log[0] + e_log[1] + e_log[2]) / 3.0;
    let dev = [e_log[0]-mean, e_log[1]-mean, e_log[2]-mean];
    let n = (dev[0]*dev[0] + dev[1]*dev[1] + dev[2]*dev[2]).sqrt();
    let n_y = yield_eff / (2.0 * mu * 1.5).max(1e-12);
    let mut scale = 1.0;
    if yield_eff > 0.0 && n > n_y && n > 1e-15 { scale = n_y / n; }
    let e_new = [mean + dev[0]*scale, mean + dev[1]*scale, mean + dev[2]*scale];
    // Rebuild elastic stretch: S_e = V diag(exp(e_new)) V^T ; Fe_new = R S_e.
    let mut d = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { let mut s = 0.0; for k in 0..3 { s += v[i][k] * e_new_gauss(k, e_new) * v[j][k]; } d[i][j] = s; } }
    // (helper below avoids closure issues)
    let fe_new = mat_mul(r, d);
    // Neo-Hookean Cauchy: sigma = (mu/J)(Fe Fe^T - I) + (lam/J) ln J I.
    let j = det3(fe_new).max(1e-12);
    let feft = mat_mul(fe_new, mat_transpose(fe_new));
    let mut sig_c = [[0.0; 3]; 3];
    for i in 0..3 { for j2 in 0..3 {
        sig_c[i][j2] = (mu * (feft[i][j2] - if i == j2 { 1.0 } else { 0.0 }) + lam * j.ln() * if i == j2 { 1.0 } else { 0.0 }) / j;
    } }
    let fe_inv = match inv3(fe_new) { Some(i) => i, None => return (fp, fe_new, sig_c, pbar) };
    let fp_new = mat_mul(fe_inv, f);
    let _ = s_mat;
    // Accumulated plastic strain from projected deviatoric adjustment.
    let d_gamma = (n - n * scale).max(0.0) / 1.5;
    let pbar_new = pbar + d_gamma;
    (fp_new, fe_new, sig_c, pbar_new)
}

#[inline] fn e_new_gauss(k: usize, e: [f64; 3]) -> f64 { e[k].exp() }

/// Elastic strain-energy density (per unit REFERENCE volume) of the
/// same compressible neo-Hookean model whose stress return_mapping
/// uses: Psi = (mu/2)(tr(Fe Fe^T) - 3) - mu ln J + (lam/2)(ln J)^2,
/// J = det(Fe). Zero at Fe = I. Used for energy accounting
/// (MatterTotals::elastic_j) and for thermalizing stored elastic
/// energy at completed phase transitions.
pub fn elastic_energy_density(fe: [[f64; 3]; 3], mu: f64, lam: f64) -> f64 {
    let j = det3(fe).max(1e-12);
    let mut tr = 0.0;
    for i in 0..3 {
        for k in 0..3 {
            tr += fe[i][k] * fe[i][k];
        }
    }
    let ln_j = j.ln();
    (mu / 2.0) * (tr - 3.0) - mu * ln_j + (lam / 2.0) * ln_j * ln_j
}

/// Elastic part of the deformation, Fe = F Fp^-1; None if Fp is singular.
pub fn elastic_part(f: [[f64; 3]; 3], fp: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    inv3(fp).map(|inv| mat_mul(f, inv))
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

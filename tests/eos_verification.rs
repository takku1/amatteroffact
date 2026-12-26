//! Compressible-EOS verification (formula level, 2026-12-26).
//!
//! Scope, stated plainly: the engine's liquid production path is the
//! incompressible pressure projection; the compressible models that
//! exist are the Tait bench EOS and the neo-Hookean solid law. This
//! gate verifies those formulas against their own analytic content —
//! it does NOT certify compressible flow in the solver, which does
//! not exist yet (recorded as an open regime in the review).
//!
//! Checks:
//! 1. Tait: p(rho0) = 0 and the implied bulk modulus
//!    K(rho) = rho * dp/drho equals gamma * B * (rho/rho0)^gamma
//!    (finite-difference vs analytic, 0.1%).
//! 2. Tait water round-trip: B built from c0 = 1480 m/s gives
//!    K(rho0) = rho0 * c0^2 = 2.19 GPa, water's bulk modulus.
//! 3. Neo-Hookean hydrostatic response of the production return
//!    mapping under pure dilation matches the closed form.
//! 4. Energy-stress consistency: d(Psi)/d(ln J) = J * sigma_hydro,
//!    cross-checking the F6 energy density against the production
//!    stress by an independent route.

use matterbaby::constitutive::{elastic_energy_density, eos_tait, return_mapping_mult_h};

#[test]
fn tait_bulk_modulus_matches_analytic() {
    let (rho0, b, gamma): (f64, f64, f64) = (1000.0, 3.0e8, 7.0);
    assert!(eos_tait(rho0, rho0, b, gamma).abs() < 1e-9);
    for r in [0.99, 1.0, 1.01, 1.05] {
        let rho = rho0 * r;
        let h = rho * 1e-6;
        let dp = (eos_tait(rho + h, rho0, b, gamma) - eos_tait(rho - h, rho0, b, gamma)) / (2.0 * h);
        let k_numeric = rho * dp;
        let k_analytic = gamma * b * r.powf(gamma);
        assert!(
            (k_numeric - k_analytic).abs() < 1e-3 * k_analytic,
            "K at rho/rho0={r}: numeric {k_numeric:.6e} vs analytic {k_analytic:.6e}"
        );
    }
}

#[test]
fn tait_water_round_trip() {
    let (rho0, c0, gamma): (f64, f64, f64) = (1000.0, 1480.0, 7.0);
    let b = rho0 * c0 * c0 / gamma;
    let k0 = gamma * b;
    assert!(
        (k0 - 2.19e9).abs() < 0.01 * 2.19e9,
        "water bulk modulus from sound speed: {k0:.4e}"
    );
}

#[test]
fn neo_hookean_hydrostatic_matches_closed_form() {
    let (mu, lam): (f64, f64) = (3.83e6, 3.83e6);
    let a = 0.95; // 5% linear compression, J = a^3
    let f = [[a, 0.0, 0.0], [0.0, a, 0.0], [0.0, 0.0, a]];
    let ident = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let (_fp, _fe, sig, _pbar, _diss) = return_mapping_mult_h(f, ident, mu, lam, 1.0e12, 0.0, 0.0, 0.0);
    let j = a * a * a;
    let expected = (mu * (a * a - 1.0) + lam * j.ln()) / j;
    for i in 0..3 {
        assert!(
            (sig[i][i] - expected).abs() < 1e-9 * expected.abs().max(1.0),
            "sigma[{i}][{i}] {} vs closed form {expected}",
            sig[i][i]
        );
        for jj in 0..3 {
            if i != jj {
                assert!(sig[i][jj].abs() < 1e-6, "off-diagonal {} must vanish", sig[i][jj]);
            }
        }
    }
    // Energy-stress consistency by finite difference of Psi in ln J.
    let eps: f64 = 1e-6;
    let psi = |a: f64| {
        elastic_energy_density([[a, 0.0, 0.0], [0.0, a, 0.0], [0.0, 0.0, a]], mu, lam)
    };
    let a_up = a * (eps).exp();
    let a_dn = a * (-eps).exp();
    // ln J = 3 ln a, so varying a by e^+-eps moves ln J by 3*eps.
    let dpsi_dlnj = (psi(a_up) - psi(a_dn)) / (6.0 * eps);
    let sigma_from_energy = dpsi_dlnj / j;
    assert!(
        (sigma_from_energy - expected).abs() < 1e-4 * expected.abs(),
        "energy route sigma {sigma_from_energy:.6e} vs stress route {expected:.6e}"
    );
}

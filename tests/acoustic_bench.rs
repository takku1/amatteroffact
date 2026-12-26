//! P4 bench experiment: compressible acoustics on the crate's
//! Tait EOS. The production liquid path is an incompressible
//! projection; this experiment asks the prior question — does a
//! straightforward compressible solver driven by
//! constitutive::eos_tait actually propagate sound at the speed
//! the EOS predicts, c = sqrt(K(rho0)/rho0) = sqrt(gamma * B /
//! rho0)? It is a BENCH experiment (1D Rusanov finite volume),
//! not a production solver: it certifies the EOS in a dynamic
//! setting and establishes the numerical baseline (diffusion,
//! CFL) any future production compressible path must beat.
//!
//! Setup: water parameters (rho0 = 1000, gamma = 7, B chosen so
//! c0 = 1480 m/s). A 1e-4 relative density pulse at x = 2 m;
//! probes at x = 4 and x = 7 m record density; the pulse peak
//! arrival-time difference over the 3 m baseline gives the
//! measured wave speed.

use matterbaby::constitutive::eos_tait;

fn run_acoustic(rho0: f64, gamma: f64, c0: f64) -> (f64, f64) {
    let b = rho0 * c0 * c0 / gamma;
    let n = 200usize;
    let dx = 10.0 / n as f64;
    let mut rho: Vec<f64> = (0..n)
        .map(|i| {
            let x = (i as f64 + 0.5) * dx;
            rho0 * (1.0 + 1e-4 * (-((x - 2.0) / 0.25).powi(2)).exp())
        })
        .collect();
    let mut mom = vec![0.0f64; n];
    let p = |r: f64| eos_tait(r, rho0, b, gamma);
    let probe = |x: f64| ((x / dx) as usize).min(n - 1);
    let (p1, p2) = (probe(4.0), probe(7.0));
    let mut series1: Vec<(f64, f64)> = vec![];
    let mut series2: Vec<(f64, f64)> = vec![];
    let dt = 0.4 * dx / (c0 + 1.0);
    // Run long enough for the pulse to cross both probes at THIS
    // EOS's sound speed: duration scales as 1/c0 (12 m of travel).
    let steps = ((12.0 / c0) / dt) as usize;
    for s in 0..steps {
        let t = s as f64 * dt;
        series1.push((t, rho[p1]));
        series2.push((t, rho[p2]));
        // Rusanov fluxes for (rho, rho u) with p from the EOS.
        let mut fr = vec![0.0; n + 1];
        let mut fm = vec![0.0; n + 1];
        for f in 0..=n {
            let (il, ir) = if f == 0 {
                (0, 0)
            } else if f == n {
                (n - 1, n - 1)
            } else {
                (f - 1, f)
            };
            let (rl, rr) = (rho[il], rho[ir]);
            let (ul, ur) = (mom[il] / rl, mom[ir] / rr);
            let cl = (gamma * b / rho0 * (rl / rho0).powf(gamma - 1.0)).sqrt();
            let cr = (gamma * b / rho0 * (rr / rho0).powf(gamma - 1.0)).sqrt();
            let a = (ul.abs() + cl).max(ur.abs() + cr);
            fr[f] = 0.5 * (rl * ul + rr * ur) - 0.5 * a * (rr - rl);
            fm[f] = 0.5 * (mom[il] * ul + p(rl) + mom[ir] * ur + p(rr)) - 0.5 * a * (mom[ir] - mom[il]);
        }
        for i in 0..n {
            rho[i] -= dt / dx * (fr[i + 1] - fr[i]);
            mom[i] -= dt / dx * (fm[i + 1] - fm[i]);
        }
    }
    let peak_time = |s: &[(f64, f64)]| {
        s.iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .map(|x| x.0)
            .unwrap()
    };
    let peak_amp = |s: &[(f64, f64)]| {
        s.iter().map(|x| x.1).fold(f64::MIN, f64::max)
    };
    let speed = 3.0 / (peak_time(&series2) - peak_time(&series1));
    (speed, peak_amp(&series2) / peak_amp(&series1))
}

#[test]
fn p4_acoustic_speed_matches_tait_prediction() {
    // Water: c0 = 1480 m/s by construction of B.
    let (speed, amp_ratio) = run_acoustic(1000.0, 7.0, 1480.0);
    assert!(
        (speed - 1480.0).abs() < 0.03 * 1480.0,
        "measured acoustic speed {speed:.1} m/s vs EOS prediction 1480"
    );
    // Rusanov diffusion is real but bounded: the pulse must
    // survive the 3 m baseline recognizably.
    assert!(amp_ratio > 0.2, "pulse amplitude ratio {amp_ratio:.3} — over-diffused");
}

#[test]
fn p4_speed_scales_with_eos_stiffness() {
    // A softer EOS (gamma = 2, c0 = 500) must propagate at ITS
    // predicted speed — the solver follows the EOS, not a
    // hardcoded constant.
    let (speed, _) = run_acoustic(1000.0, 2.0, 500.0);
    assert!(
        (speed - 500.0).abs() < 0.03 * 500.0,
        "measured acoustic speed {speed:.1} m/s vs EOS prediction 500"
    );
}

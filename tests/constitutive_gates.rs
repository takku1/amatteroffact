//! Measured trajectory/conservation gates for promotion decisions.
//! Each asserts an actual mechanism outcome; failures stay RED in PROMOTION.md.
//!
//! RETIRED 2026-12-26 (audit follow-up; the claims moved to gates
//! that can actually fail):
//! - f2_draft_equilibrium_trajectory and f2_analytic_draft_certified:
//!   clamp-bounded draft fractions in an uncontained pool — passed
//!   vacuously before coupling existed and by clamp saturation
//!   after. Superseded by tests/red_f2_draft.rs (tank apparatus,
//!   unclamped fractions, dry negative control) and
//!   tests/red_f2_momentum.rs.
//! - f4_granular_separation_measured: attributed a projection-vs-
//!   ballistic dissipation difference to NGF cooperativity, a
//!   mechanism with no production implementation. Granular physics
//!   is UNSUPPORTED (PROMOTION.md); no gate exists until mu(I)
//!   actually runs in production.
//! - f5_elastic_compression_and_rebound: asserted only that F
//!   stayed finite and mass was held. Replaced by the in-crate
//!   displacement-controlled gate f5_elastic_gate in
//!   src/backends/volumetric.rs (analytic compression, stored
//!   energy in joules, rebound recovery).

use matterbaby::{Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }


#[test]
fn f3_displacement_trajectory_measured() {
    // Drop from 10 m: airborne z(t) = z0 - 0.5 g t^2, then lands (contact).
    let mut world = w();
    world.backend_mut().set_rigid_plane(Vec3::ZERO,Vec3::new(0.0,0.0,1.0)).unwrap();
    let h = Handle::new(0, 1);
    let z0 = 10.0;
    world.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, z0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 10.0, mu: 0.6 });
    world.advance(Advance { requested: 1.0 / 120.0 });
    // 30 steps = 0.25 s: analytic drop = 0.5 * 9.81 * 0.0625 = 0.307 m.
    for _ in 0..29 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let z_early = world.backend().body_pose(h).unwrap().z;
    let analytic = z0 - 0.5 * 9.81 * 0.25 * 0.25;
    assert!((z_early - analytic).abs() < 0.15, "free-fall z {z_early} vs analytic {analytic}");
    // Continue to landing: body settles near floor plane (>= 0, stationary).
    for _ in 0..240 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let z_land = world.backend().body_pose(h).unwrap().z;
    let v_land = world.backend().body_vel(h).unwrap().z.abs();
    assert!(z_land >= 0.0 && z_land < 2.0, "landed near floor: {z_land}");
    assert!(v_land < 1.0, "settled velocity {v_land}");
}

#[test]
fn constitutive_units_sk_and_yield() {
    // Multiplicative: Fe/Fp via SVD-polar; yield caps elastic stress, Fp accumulates.
    use matterbaby::constitutive::{return_mapping_mult, polar, det3};
    let f = [[0.9, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let (r, _s) = polar(f);
    assert!((det3(r) - 1.0).abs() < 1e-9, "rotation det ~1: {}", det3(r));
    let mu = 1.0e6; let lam = 0.5e6;
    let (fp1, fe1, sig1) = return_mapping_mult(f, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], mu, lam, 0.0);
    assert!(sig1[0][0].is_finite() && sig1[0][0] < 0.0, "compressive sigma: {sig1:?}");
    assert!((det3(fe1) - det3(f)).abs() < 1e-9, "elastic-only preserves J");
    assert!((det3(fp1) - 1.0).abs() < 1e-9, "plastic identity when elastic-only");
    // Yield caps large compression: Fp deviates from identity.
    let f2 = [[0.5, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let (fp2, _fe2, _sig2) = return_mapping_mult(f2, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], mu, lam, 1.0e3);
    assert!((fp2[0][0] - 1.0).abs() > 1e-6, "plastic deformation accumulated: {fp2:?}");
}

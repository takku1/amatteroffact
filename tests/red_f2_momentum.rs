//! RED GATE companion to red_f2_draft (review finding F1):
//! Buoyancy must (a) actually act on a submerged body and (b) be paid
//! for by the fluid — momentum is conserved, not created.
//!
//! Setup: pool 2x2x2 m water (8000 kg). Body 1x1x1 m, 500 kg, spawned
//! fully submerged at rest (center z = 1.4, surface at z = 2).
//! Displaced mass = 1000 kg, so the Archimedes impulse over one step
//! is J = 1000 * 9.81 * dt upward on the body.
//! (a) The body's momentum change beyond its own gravity share must be
//!     at least half of J.
//! (b) Differencing the fluid's momentum change against an identical
//!     run without the body must recover -J within 10%: the fluid pays
//!     what the body gains. (Differencing cancels gravity-on-fluid and
//!     projection systematics to first order.)

use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::{Aabb, Backend, Edit, Handle, Vec3};

const DT: f64 = 1.0 / 120.0;
const G: f64 = 9.81;
const BODY_M: f64 = 500.0;
const DISPLACED_M: f64 = 1000.0;

fn backend(with_body: bool) -> VolumetricSparse {
    let mut v = VolumetricSparse::new(1.0);
    v.apply_edit(&Edit::AddMatter {
        region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)),
        material: Handle::new(4, 1),
        mass_kg: 8000.0,
        phase: None,
        temp_c: None,
    })
    .unwrap();
    if with_body {
        v.apply_edit(&Edit::SpawnBody {
            pose: Vec3::new(1.0, 1.0, 1.4),
            size: Vec3::new(1.0, 1.0, 1.0),
            mass_kg: BODY_M,
            mu: 0.6,
        })
        .unwrap();
    }
    v
}

fn body_momentum_z(v: &VolumetricSparse) -> f64 {
    BODY_M * v.body_vel(Handle::new(0, 1)).unwrap().z
}

/// Fluid-only momentum. matter_totals() deliberately includes
/// rigid bodies since the N2 budget work (2026-12-26), so the
/// fluid subsystem is summed from the particles directly.
fn fluid_momentum_z(v: &VolumetricSparse) -> f64 {
    v.particles().iter().map(|p| p.mass * p.vel.z).sum()
}

#[test]
fn red_f2_buoyancy_acts_on_submerged_body() {
    let mut v = backend(true);
    let p0 = body_momentum_z(&v);
    v.step(DT).unwrap();
    let dp_body = body_momentum_z(&v) - p0;
    let gravity_only = -BODY_M * G * DT;
    let j_arch = DISPLACED_M * G * DT;
    assert!(
        dp_body - gravity_only > 0.5 * j_arch,
        "buoyancy impulse on body: got {} beyond gravity, Archimedes J = {j_arch:.3}",
        dp_body - gravity_only
    );
}

#[test]
fn red_f2_fluid_pays_for_buoyancy() {
    let mut wet = backend(true);
    let mut dry = backend(false);
    let f0_wet = fluid_momentum_z(&wet);
    let f0_dry = fluid_momentum_z(&dry);
    let b0 = body_momentum_z(&wet);
    wet.step(DT).unwrap();
    dry.step(DT).unwrap();
    let d_fluid = (fluid_momentum_z(&wet) - f0_wet) - (fluid_momentum_z(&dry) - f0_dry);
    let d_body = body_momentum_z(&wet) - b0 + BODY_M * G * DT; // body's gain beyond its gravity share
    let j_arch = DISPLACED_M * G * DT;
    // Existence precondition: without it this balance passes vacuously
    // at 0 = 0 on uncoupled code (it did — recorded 2026-12-26).
    assert!(
        d_body > 0.5 * j_arch,
        "no buoyancy to balance: body gain {d_body:.3}, Archimedes J = {j_arch:.3}"
    );
    assert!(
        (d_fluid + d_body).abs() < 0.10 * j_arch,
        "reaction mismatch: fluid delta {d_fluid:.3} vs body gain {d_body:.3} (J = {j_arch:.3})"
    );
}

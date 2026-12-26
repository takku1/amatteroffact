//! Buoyancy gates (review finding F1). Written RED on 2026-12-26
//! against a tree with no body-fluid coupling (body free-fell to
//! z = -75.880 with and without the pool; raw submerged fraction
//! 78.380 vs analytic 0.5). Green since the conservative Archimedes
//! coupling landed the same day. Do not weaken the bands, clamp the
//! fraction, or drop the dry control to keep these passing.
//!
//! Apparatus notes (measured, not assumed):
//! - The pool needs its tank: liquid_box is the engine's container.
//!   Uncontained, the "pool" is a falling, dispersing blob and no
//!   draft equilibrium exists to measure.
//! - The coupling is an undamped Archimedes spring (v1: no drag).
//!   Violent entries excite body+sloshing modes that persist for
//!   >12 s, so gates spawn bodies GENTLY, near their equilibrium,
//!   and assert the mean center height over the final second plus a
//!   bounded-amplitude window. Verified during gate design: the
//!   gentle-spawn mean is dt-independent (1.837 vs 1.838 at T=4 for
//!   the violent spawn; 2.016 at equilibrium for the gentle one) —
//!   the discrete equilibrium is the analytic one; the transient is
//!   the apparatus's problem, not the mechanism's.
//! - Drop energy still matters: a body released too high above a
//!   shallow tank overshoots through the floor physically.

use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::{Aabb, Advance, Edit, Handle, Vec3, World, WorldConfig};

/// Settle a body of `kg` spawned at `spawn_z` (in the tank, or in
/// empty space when `with_water` is false) for 6 s; return
/// (mean z, min z, max z) over the final second.
fn settle(kg: f64, spawn_z: f64, with_water: bool) -> (f64, f64, f64) {
    let mut world = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    if with_water {
        world
            .backend_mut()
            .set_liquid_box(Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)))
            .unwrap();
        world.stage(Edit::AddMatter {
            region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)),
            material: Handle::new(4, 1), // water in the Earth preset DB
            mass_kg: 8000.0,
            phase: None,
            temp_c: None,
        });
    }
    world.stage(Edit::SpawnBody {
        pose: Vec3::new(1.0, 1.0, spawn_z),
        size: Vec3::new(1.0, 1.0, 1.0),
        mass_kg: kg,
        mu: 0.6,
    });
    let h = Handle::new(0, 1);
    let mut tail = vec![];
    for i in 0..720 {
        world.advance(Advance { requested: 1.0 / 120.0 });
        if i >= 600 {
            tail.push(world.backend().body_pose(h).unwrap().z);
        }
    }
    let mean = tail.iter().sum::<f64>() / tail.len() as f64;
    let min = tail.iter().copied().fold(f64::INFINITY, f64::min);
    let max = tail.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (mean, min, max)
}

#[test]
fn f2_body_reaches_equilibrium_draft() {
    // 500 kg in 1000 kg/m^3: analytic submerged fraction 0.5,
    // equilibrium center z = 2.0. Spawned 0.05 above it.
    let (mean, min, max) = settle(500.0, 2.05, true);
    assert!(
        (mean - 2.0).abs() < 0.1,
        "equilibrium draft: mean center z {mean:.3} vs analytic 2.0 (window {min:.3}..{max:.3})"
    );
    assert!(
        max - min < 0.35,
        "oscillation must stay bounded: window {min:.3}..{max:.3}"
    );
}

#[test]
fn f2_water_must_change_the_outcome() {
    let (wet, _, _) = settle(500.0, 2.05, true);
    let (dry, _, _) = settle(500.0, 2.05, false);
    assert!(
        wet > dry + 1.0,
        "water must matter: with pool mean z {wet:.3}, without pool mean z {dry:.3}"
    );
}

#[test]
fn f2_heavier_body_floats_lower_at_equilibrium() {
    // 800 kg: analytic fraction 0.8, equilibrium center z = 1.7.
    let (heavy, _, _) = settle(800.0, 1.75, true);
    let (light, _, _) = settle(500.0, 2.05, true);
    assert!(
        (heavy - 1.7).abs() < 0.12,
        "heavy equilibrium: mean center z {heavy:.3} vs analytic 1.7"
    );
    assert!(
        heavy < light - 0.18,
        "ordering at equilibrium: heavy {heavy:.3} must sit below light {light:.3}"
    );
}

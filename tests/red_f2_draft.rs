//! RED GATE (recorded 2026-12-26, Muse review finding F1):
//! A floating body must reach an equilibrium draft, and the water must
//! matter. On the code this gate was written against there is NO
//! body-fluid coupling at all: bodies integrate gravity/push/rigid-plane
//! only, so the body free-falls identically with and without the pool.
//! This test is expected to FAIL until conservative fluid traction on
//! bodies exists. Do not weaken the band or reintroduce clamping to
//! make it pass; implement the mechanism.
//!
//! RED RECORD (2026-12-26, commit-pinned tree 06bddbd):
//!   red_f2_body_reaches_equilibrium_draft .. FAILED
//!     center z -75.880 vs analytic 2 (raw submerged fraction 78.380)
//!   red_f2_water_must_change_the_outcome ... FAILED
//!     with pool z -75.880, without pool z -75.880 (identical)
//! The pool changes nothing today. That is the finding.
//!
//! Setup: pool 2x2x2 m of water (1000 kg/m^3, surface at z = 2).
//! Body 1x1x1 m, 500 kg -> analytic submerged fraction 0.5,
//! equilibrium center z = 2.0 (bottom at 1.5). Spawned at z = 2.6,
//! settled for 4 s of simulated time.
//! Assertions use the RAW submerged fraction (no clamp): a body that
//! sank through the pool reads fraction >> 1 and fails, which is the
//! point — the previous f2 gates passed via clamp(0,1) + free-fall
//! equality and certified nothing.

use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::{Aabb, Advance, Edit, Handle, Vec3, World, WorldConfig};

const SURFACE_Z: f64 = 2.0;
const EQUILIBRIUM_Z: f64 = 2.0; // center height for rho_body/rho_fluid = 0.5

fn settle(with_water: bool) -> f64 {
    let mut world = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    if with_water {
        world.stage(Edit::AddMatter {
            region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)),
            material: Handle::new(4, 1), // water in the Earth preset DB
            mass_kg: 8000.0,
            phase: None,
            temp_c: None,
        });
    }
    world.stage(Edit::SpawnBody {
        pose: Vec3::new(1.0, 1.0, 2.6),
        size: Vec3::new(1.0, 1.0, 1.0),
        mass_kg: 500.0,
        mu: 0.6,
    });
    for _ in 0..480 {
        world.advance(Advance { requested: 1.0 / 120.0 });
    }
    world.backend().body_pose(Handle::new(0, 1)).unwrap().z
}

#[test]
fn red_f2_body_reaches_equilibrium_draft() {
    let z = settle(true);
    let raw_frac = SURFACE_Z - (z - 0.5); // unclamped on purpose
    assert!(
        (z - EQUILIBRIUM_Z).abs() < 0.25,
        "equilibrium draft: center z {z:.3} vs analytic {EQUILIBRIUM_Z} (raw submerged fraction {raw_frac:.3})"
    );
}

#[test]
fn red_f2_water_must_change_the_outcome() {
    let z_wet = settle(true);
    let z_dry = settle(false);
    assert!(
        z_wet > z_dry + 1.0,
        "water must matter: with pool z {z_wet:.3}, without pool z {z_dry:.3}"
    );
}

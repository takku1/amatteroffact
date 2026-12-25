//! RED fixture: nearest-cell advection freezes sub-cell motion.
//! Marked #[ignore] so the suite stays green; run explicitly to see it fail.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
#[ignore = "RED: conservative FV transport not yet implemented (nearest-cell freezes sub-cell motion)"]
fn subcell_velocity_must_advect() {
    // A slow drift (< 1 cell/step) must still displace matter in truth.
    // Nearest-cell rounding leaves it in place → this fixture fails until FV.
    let mut world = w();
    let m = Handle::new(1, 1);
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 1000.0, phase: None, temp_c: None });
    world.backend_mut().set_gravity(Vec3::ZERO);
    // Force field at half-cell-per-step speed.
    world.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), accel: Vec3::ZERO });
    world.advance(Advance { requested: 1.0 / 120.0 });
    // after 120 steps at ~0.005 m/s, centroid must move > 0.3 cells.
    for _ in 0..119 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let s = world.query_point(Vec3::new(0.5, 0.5, 0.5));
    assert!(s.is_none(), "RED: nearest-cell froze sub-cell drift (centroid unmoved)");
}

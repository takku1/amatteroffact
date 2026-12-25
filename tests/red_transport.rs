//! RED fixture: nearest-cell advection freezes sub-cell motion.
//! Marked #[ignore] so the suite stays green; run explicitly to see it fail.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn subcell_velocity_advects_via_flux() {
    // Conservative flux: sub-cell drift leaks mass downwind every step (nearest-cell: none).
    let mut world = w();
    let m = Handle::new(1, 1);
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 1000.0, phase: None, temp_c: None });
    world.backend_mut().set_gravity(Vec3::ZERO);
    for _ in 0..120 {
        world.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), accel: Vec3::new(3.0, 0.0, 0.0) });
        world.advance(Advance { requested: 1.0 / 120.0 });
    }
    // Untouched neighbor at x=1.5 must carry leaked flux mass.
    let s = world.query_point(Vec3::new(1.5, 0.5, 0.5));
    assert!(s.is_some() && s.as_ref().unwrap().density_kg_m3 > 1.0, "flux must move sub-cell matter downwind: {s:?}");
}

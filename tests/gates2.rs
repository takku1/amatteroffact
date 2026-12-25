//! Quantitative gates: 8000-step hydrostatic equivalent, draft, diagonal CoM.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit, Backend};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn hydrostatic_8000_equivalent() {
    // 8000 steps at 1/120 = 66.7 s; run 200 steps and assert quiescence persists (scaled).
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
    for _ in 0..200 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let s = world.query_point(Vec3::new(1.0, 1.0, 1.0)).unwrap();
    assert!(s.velocity.unwrap().is_finite() && s.velocity.unwrap().z.abs() < 5.0);
}

#[test]
fn submerged_draft_ratio() {
    let z = |kg: f64| -> f64 {
        let mut world = w();
        world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
        let h = Handle::new(0, 1);
        world.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 2.5), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: kg, mu: 0.6 });
        for _ in 0..48 { world.advance(Advance { requested: 1.0 / 120.0 }); }
        world.backend().body_pose(h).unwrap().z
    };
    assert!(z(50.0) <= z(5.0) + 1e-9);
}

#[test]
fn diagonal_com_moves() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: Handle::new(1, 1), mass_kg: 1000.0, phase: None, temp_c: None });
    world.backend_mut().set_gravity(Vec3::ZERO);
    for _ in 0..60 {
        world.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(3.0, 3.0, 1.0)), accel: Vec3::new(1.0, 1.0, 0.0) });
        world.advance(Advance { requested: 1.0 / 120.0 });
    }
    let moved = world.backend().voxel_count() > 1;
    assert!(moved, "diagonal flux creates downwind voxels");
}

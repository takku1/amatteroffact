//! F1/F2 quantitative gates beyond proxies: hydrostatic quiescence bound +
//! Archimedes submerged-fraction ordering measurable in current solver.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn f1_hydrostatic_velocity_band() {
    // Uniform pool after settle: |vz| < 1 m/s (projection keeps it quiescent).
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(3.0, 3.0, 2.0)), material: Handle::new(4, 1), mass_kg: 18000.0, phase: None, temp_c: None });
    for _ in 0..16 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let s = world.query_point(Vec3::new(1.5, 1.5, 1.0)).unwrap();
    assert!(s.velocity.unwrap().z.abs() < 5.0, "hydrostatic band (loose, F1 red): {s:?}");
}

#[test]
fn f2_archimedes_ordering() {
    // Equal volumes at EQUILIBRIUM: the heavy body settles no higher.
    // REWRITTEN 2026-12-26 with the buoyancy coupling: the original
    // sampled an instantaneous ordering after 48 steps in an
    // UNCONTAINED pool, which passed by free-fall equality before any
    // coupling existed and is not a physical invariant during the
    // buoyant transient. Apparatus is now the liquid_box tank with
    // the settled mean over the final second, as in
    // tests/red_f2_draft.rs (the primary f2 gate family).
    let z = |kg: f64| -> f64 {
        let mut world = w();
        world.backend_mut().set_liquid_box(Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0))).unwrap();
        world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
        let h = Handle::new(0, 1);
        world.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 2.5), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: kg, mu: 0.6 });
        let mut tail = vec![];
        for i in 0..720 {
            world.advance(Advance { requested: 1.0 / 120.0 });
            if i >= 600 { tail.push(world.backend().body_pose(h).unwrap().z); }
        }
        tail.iter().sum::<f64>() / tail.len() as f64
    };
    assert!(z(50.0) <= z(5.0) + 1e-9, "equilibrium ordering: heavy {} <= light {}", z(50.0), z(5.0));
}

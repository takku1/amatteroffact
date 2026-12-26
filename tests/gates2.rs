//! Short free fall and trajectory checks.
use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn freefall_velocity_after_200_steps() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
    for _ in 0..200 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let expected = world.backend().gravity().scale(200.0 / 120.0);
    assert_eq!(world.backend().particles().len(), 8);
    for p in world.backend().particles() {
        assert!(p.vel.sub(expected).norm() < 1e-8, "velocity {:?}", p.vel);
    }
}

#[test]
fn body_pose_ordering() {
    // REWRITTEN 2026-12-26 with the buoyancy coupling: the original
    // sampled an instantaneous ordering after 48 steps in an
    // UNCONTAINED pool, which passed by free-fall equality before any
    // coupling existed and is not a physical invariant during the
    // buoyant transient. This is now the equilibrium ordering in the
    // liquid_box tank, sampled as the settled mean over the final
    // second — the same apparatus as tests/red_f2_draft.rs.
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

#[test]
fn diagonal_com_moves() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: Handle::new(1, 1), mass_kg: 1000.0, phase: None, temp_c: None });
    world.backend_mut().set_gravity(Vec3::ZERO);
    for _ in 0..60 {
        world.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(3.0, 3.0, 1.0)), accel: Vec3::new(1.0, 1.0, 0.0) });
        world.advance(Advance { requested: 1.0 / 120.0 });
    }
    let points = world.backend().particles();
    let com = points.iter().fold(Vec3::ZERO, |sum, p| sum.add(p.pos.scale(p.mass / 1000.0)));
    let exact = Vec3::new(0.625, 0.625, 0.5);
    assert!(com.sub(exact).norm() < 0.003, "com={com:?}");
}

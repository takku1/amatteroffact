//! Campaign A: fundamental numerical mechanics (0/10 → quantitative).

use matterbaby::{Aabb, Backend, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn free_fall_analytical() {
    let mut world = w();
    let h = Handle::new(0, 1);
    world.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 5.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 10.0, mu: 0.6 });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let v = world.backend().body_vel(h).unwrap();
    assert!((v.z + 9.81 / 120.0).abs() < 1e-9, "one-step gravity exact: {v:?}");
}

#[test]
fn zero_gravity_momentum_held() {
    let mut world = w();
    world.backend_mut().set_gravity(Vec3::ZERO);
    let h = Handle::new(0, 1);
    world.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 5.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 10.0, mu: 0.6 });
    world.stage(Edit::SetBodyPush { body: h, force: Vec3::new(100.0, 0.0, 0.0) });
    world.advance(Advance { requested: 1.0 / 120.0 });
    world.stage(Edit::SetBodyPush { body: h, force: Vec3::ZERO });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let v = world.backend().body_vel(h).unwrap();
    assert!((v.z).abs() < 1e-9, "zero-g holds z: {v:?}");
    assert!(v.x > 0.0, "push moves x: {v:?}");
}

#[test]
fn rotated_gravity_axis_bias() {
    let mut a = w(); a.backend_mut().set_gravity(Vec3::new(0.0, 0.0, -9.81));
    let mut b = w(); b.backend_mut().set_gravity(Vec3::new(-9.81, 0.0, 0.0));
    let h = Handle::new(0, 1);
    a.stage(Edit::SpawnBody { pose: Vec3::new(5.0, 0.5, 5.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 10.0, mu: 0.6 });
    b.stage(Edit::SpawnBody { pose: Vec3::new(5.0, 0.5, 5.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 10.0, mu: 0.6 });
    a.advance(Advance { requested: 1.0 / 120.0 }); b.advance(Advance { requested: 1.0 / 120.0 });
    let va = a.backend().body_vel(h).unwrap(); let vb = b.backend().body_vel(h).unwrap();
    assert!(va.z < 0.0 && vb.x < 0.0, "script rotates with world: a={va:?} b={vb:?}");
}

#[test]
fn friction_never_accelerates() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: Handle::new(1, 1), mass_kg: 4000.0, phase: Some(0.0), temp_c: None });
    let h = Handle::new(0, 1);
    world.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 0.01), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 20.0, mu: 0.3 });
    world.advance(Advance { requested: 1.0 / 120.0 });
    world.stage(Edit::SetBodyPush { body: h, force: Vec3::new(200.0, 0.0, 0.0) });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let v1 = world.backend().body_vel(h).unwrap().x;
    world.stage(Edit::SetBodyPush { body: h, force: Vec3::ZERO });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let v2 = world.backend().body_vel(h).unwrap().x;
    assert!(v2.abs() <= v1.abs() + 1e-9, "friction cone: {v1} -> {v2} must not grow");
}

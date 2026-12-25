//! Campaign B-G expansion: multi-step trajectories, multi-entity interactions.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn multi_body_two_trajectories() {
    let mut world = w();
    let a = Handle::new(0, 1); let b = Handle::new(1, 1);
    world.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 3.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 10.0, mu: 0.6 });
    world.stage(Edit::SpawnBody { pose: Vec3::new(5.5, 5.5, 5.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 30.0, mu: 0.6 });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let pa = world.backend().body_pose(a).unwrap(); let pb = world.backend().body_pose(b).unwrap();
    assert!(pa.z < 3.0 && pb.z < 5.0);
    for _ in 0..48 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let pa2 = world.backend().body_pose(a).unwrap(); let pb2 = world.backend().body_pose(b).unwrap();
    assert!(pa2.z < pa.z && pb2.z < pb.z);
}

#[test]
fn heat_thermo_path() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: Handle::new(4, 1), mass_kg: 1000.0, phase: None, temp_c: Some(20.0) });
    world.advance(Advance { requested: 1.0 / 120.0 });
    world.stage(Edit::Heat { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), watts: 1200.0 });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let s = world.query_point(Vec3::new(0.5, 0.5, 0.5)).unwrap();
    assert!(s.celsius.unwrap() > 20.0, "heat path raises temp: {s:?}");
}

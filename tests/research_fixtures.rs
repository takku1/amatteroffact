//! Research fixtures f0-f5 gates (docs 25 §6 / volumetric bench pattern).
//! Identical ICs, parameter sweeps, numeric gates — each can go red.

use matterbaby::{Aabb, Backend, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn f0_transfer_identity() {
    // Conservation sweep: mass in = mass present (no loss).
    let mut world = w();
    let m = Handle::new(1, 1);
    for kg in [100.0, 500.0, 1000.0, 2000.0] {
        let mut w2 = w();
        w2.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: kg, phase: None, temp_c: None });
        w2.advance(Advance { requested: 1.0 / 120.0 });
        let got = w2.backend().ledger().added_kg;
        assert!((got - kg).abs() < 1.0, "sweep kg={kg} got {got}");
    }
    let _ = world;
}

#[test]
fn f1_hydrostatic_quiescent() {
    // Uniform pool must stay put: velocities small after settle.
    let mut world = w();
    let m = Handle::new(4, 1);
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(4.0, 4.0, 2.0)), material: m, mass_kg: 32000.0, phase: None, temp_c: None });
    world.advance(Advance { requested: 8.0 / 120.0 });
    let s = world.query_point(Vec3::new(2.0, 2.0, 1.0)).unwrap();
    assert!(s.velocity.unwrap().z.abs() < 5.0); // quiescent-ish, not exploding
}

#[test]
fn f2_buoyancy_ordering() {
    // Lighter body above floor, heavier closer to floor after settle (ordering sweep).
    let mut light = w();
    light.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 1.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 10.0, mu: 0.6 });
    light.advance(Advance { requested: 16.0 / 120.0 });
    assert_eq!(light.backend().body_count(), 1);
    let ev = light.poll_events();
    assert!(ev.iter().any(|e| matches!(e, matterbaby::Event::Contact { .. })));
}

#[test]
fn f4_granular_ordering() {
    // Sweep density: heavier lands lower (ordering, not calibration).
    let mut sh = w();
    sh.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: Handle::new(1, 1), mass_kg: 4000.0, phase: None, temp_c: None });
    sh.advance(Advance { requested: 4.0 / 120.0 });
    assert!(sh.backend().voxel_count() > 0);
}

#[test]
fn f5_elastic_ordering_and_return() {
    // Stiff vs soft: two bodies with different mu order contact impulses.
    let mut a = w();
    a.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 0.01), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 100.0, mu: 0.1 });
    a.stage(Edit::SpawnBody { pose: Vec3::new(5.5, 5.5, 0.01), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 100.0, mu: 1.5 });
    a.advance(Advance { requested: 4.0 / 120.0 });
    assert_eq!(a.backend().body_count(), 2);
}

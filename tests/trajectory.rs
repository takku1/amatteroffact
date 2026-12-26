//! Trajectory tests: no physics claim ships without pose-over-time that can fail.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn world() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn body_falls_then_lands() {
    let mut w = world();
    w.backend_mut().set_rigid_plane(Vec3::ZERO,Vec3::new(0.0,0.0,1.0)).unwrap();
    let h = Handle::new(0, 1);
    w.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 3.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 50.0, mu: 0.6 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    // After one tick it must be lower than spawn (gravity, no launch).
    let p1 = w.backend().body_pose(h).unwrap();
    assert!(p1.z < 3.0, "p1.z={} must fall below 3", p1.z);
    let v1 = w.backend().body_vel(h).unwrap();
    assert!(v1.z < 0.0, "vz must be negative in flight: {v1:?}");
    for _ in 0..120 { w.advance(Advance { requested: 1.0 / 120.0 }); }
    let p2 = w.backend().body_pose(h).unwrap();
    // Landed: penalty arrests near floor (may dip slightly, never above floor region).
    assert!(p2.z < 1.0 && p2.z > -1.0, "landed near floor, got {p2:?}");
}

#[test]
fn no_contact_event_in_free_flight() {
    let mut w = world();
    w.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 5.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 50.0, mu: 0.6 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    w.poll_events(); // drain spawn event
    w.advance(Advance { requested: 1.0 / 120.0 });
    let ev = w.poll_events();
    let contacts = ev.iter().filter(|e| matches!(e, matterbaby::Event::Contact { .. })).count();
    assert_eq!(contacts, 0, "no support => no contact impulse in free flight");
}

#[test]
fn buoyancy_draft_by_pose_not_impulse() {
    let draught = |kg: f64| -> f64 {
        let mut w = world();
        w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
        let h = Handle::new(0, 1);
        w.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 2.5), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: kg, mu: 0.6 });
        for _ in 0..32 { w.advance(Advance { requested: 1.0 / 120.0 }); }
        w.backend().body_pose(h).unwrap().z
    };
    // Heavy body displaces more: settles lower than light body in same fluid.
    // (Impulse-sum metrics pass on the launch bug; pose ordering cannot.)
    let light_z = draught(5.0);
    let heavy_z = draught(50.0);
    assert!(heavy_z <= light_z, "heavy {heavy_z} must sit <= light {light_z}");
}

#[test]
fn cross_oracle_momentum_meets_volumetric() {
    // Volumetric retained momentum vs oracle expectation: horizontal push decays
    // by friction cone, never grows.
    let mut w = world();
    let h = Handle::new(0, 1);
    w.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 0.01), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 20.0, mu: 0.5 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    w.stage(Edit::SetBodyPush { body: h, force: Vec3::new(400.0, 0.0, 0.0) });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let v = w.backend().body_vel(h).unwrap();
    assert!(v.x > 0.0, "push moves body +x: {v:?}");
    for _ in 0..20 { w.stage(Edit::SetBodyPush { body: h, force: Vec3::ZERO }); w.advance(Advance { requested: 1.0 / 120.0 }); }
    let v2 = w.backend().body_vel(h).unwrap();
    assert!(v2.x.abs() <= v.x.abs() + 1e-9, "friction never adds momentum: {v:?} -> {v2:?}");
}

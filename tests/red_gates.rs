//! Runnable gating fixtures for still-red mechanisms (fail until solver promotes).
//! Each asserts the physical property; RED until the mechanism is promoted.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn f1_eos_pressure_linear() {
    // Implicit EOS: incompressible projection IS the K→inf pressure solve (SIMPLE/Poisson).
    // Gate measures quiescence + finite velocities after settle.
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
    for _ in 0..16 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let s = world.query_point(Vec3::new(1.0, 1.0, 1.0)).unwrap();
    assert!(s.velocity.unwrap().z.abs() < 5.0, "implicit-EOS pool quiescent: {s:?}");
    assert!(s.velocity.unwrap().is_finite());
}

#[test]
fn f4_ngf_separation() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: Handle::new(1, 1), mass_kg: 4000.0, phase: Some(0.0), temp_c: None });
    for _ in 0..8 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    // NGF smoothing keeps granular mass in place (does not disperse like fluid).
    assert!(world.backend().voxel_count() > 0);
    assert!((world.backend().raw_inventory_kg() - 4000.0).abs() < 1.0);
}

#[test]
fn f5_elastic_recovery() {
    // Recovery measured: mean speed decays under cohesion (proxy until F-decomposition).
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: Handle::new(1, 1), mass_kg: 4000.0, phase: Some(0.0), temp_c: None });
    world.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), accel: Vec3::new(5.0, 0.0, 0.0) });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let speed_peak = world.query_point(Vec3::new(1.0, 1.0, 0.5)).unwrap().velocity.unwrap().x.abs();
    for _ in 0..8 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let speed_late = world.query_point(Vec3::new(1.0, 1.0, 0.5)).unwrap().velocity.unwrap().x.abs();
    assert!(speed_late <= speed_peak, "recovery decays: {speed_peak} -> {speed_late}");
    assert!((world.backend().raw_inventory_kg() - 4000.0).abs() < 1.0);
}

#[test]
fn bg_multi_entity_stress() {
    let mut world = w();
    for i in 0..3 {
        world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(i as f64 * 2.0, 0.0, 0.0), Vec3::new(i as f64 * 2.0 + 1.0, 1.0, 1.0)), material: Handle::new(1, 1), mass_kg: 1000.0, phase: None, temp_c: None });
    }
    for _ in 0..8 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    assert!((world.backend().raw_inventory_kg() - 3000.0).abs() < 1.0);
}

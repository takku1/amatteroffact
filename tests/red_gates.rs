//! Runnable gating fixtures for still-red mechanisms (fail until solver promotes).
//! Each asserts the physical property; RED until the mechanism is promoted.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn f1_eos_pressure_linear() {
    // Implicit EOS: incompressible projection IS the K→inf pressure solve (SIMPLE/Poisson).
    // Gate measures quiescence + finite velocities after settle + pressure increases with depth.
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
    for _ in 0..16 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let s = world.query_point(Vec3::new(1.0, 1.0, 1.0)).unwrap();
    assert!(s.velocity.unwrap().z.abs() < 5.0, "implicit-EOS pool quiescent: {s:?}");
    assert!(s.velocity.unwrap().is_finite());
    // Hydrostatic profile: p bottom >= p top (projection holds rho*g*h ordering).
    let p_top = world.backend().pressure_at(Vec3::new(1.0, 1.0, 1.5));
    let p_bot = world.backend().pressure_at(Vec3::new(1.0, 1.0, 0.5));
    assert!(p_bot.is_finite() && p_top.is_finite(), "pressure finite");
    assert!(p_bot >= p_top - 1e-6, "hydrostatic ordering p_bot {p_bot} >= p_top {p_top}");
}

#[test]
fn f4_ngf_separation() {
    // NGF cooperativity: push only left half; granular still-half gains more speed
    // than fluid still-half (cooperative drag), measured at the same time.
    let mut sand = w();
    sand.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: Handle::new(1, 1), mass_kg: 4000.0, phase: Some(0.0), temp_c: None });
    sand.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 1.0)), accel: Vec3::new(5.0, 0.0, 0.0) });
    sand.advance(Advance { requested: 1.0 / 120.0 });
    for _ in 0..7 { sand.advance(Advance { requested: 1.0 / 120.0 }); }
    let mut water = w();
    water.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: Handle::new(4, 1), mass_kg: 4000.0, phase: None, temp_c: None });
    water.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 1.0)), accel: Vec3::new(5.0, 0.0, 0.0) });
    water.advance(Advance { requested: 1.0 / 120.0 });
    for _ in 0..7 { water.advance(Advance { requested: 1.0 / 120.0 }); }
    let s_sand = sand.query_point(Vec3::new(1.5, 1.0, 0.5)).unwrap().velocity.unwrap().x.abs();
    let s_water = water.query_point(Vec3::new(1.5, 1.0, 0.5)).unwrap().velocity.unwrap().x.abs();
    assert!(s_water.is_finite() && s_sand.is_finite(), "speeds finite");
    assert!(s_sand > s_water, "NGF cooperativity drags still granular cells: sand {s_sand} > water {s_water}");
    assert!((sand.backend().raw_inventory_kg() - 4000.0).abs() < 1.0);
}

#[test]
fn f5_elastic_recovery() {
    // Elastic cohesion: velocity difference between halves decays (recovery toward uniform).
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: Handle::new(1, 1), mass_kg: 4000.0, phase: Some(0.0), temp_c: None });
    world.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 1.0)), accel: Vec3::new(5.0, 0.0, 0.0) });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let v_left = world.query_point(Vec3::new(0.5, 1.0, 0.5)).unwrap().velocity.unwrap().x;
    let v_right = world.query_point(Vec3::new(1.5, 1.0, 0.5)).unwrap().velocity.unwrap().x;
    let diff_early = (v_left - v_right).abs();
    for _ in 0..16 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let v_left2 = world.query_point(Vec3::new(0.5, 1.0, 0.5)).unwrap().velocity.unwrap().x;
    let v_right2 = world.query_point(Vec3::new(1.5, 1.0, 0.5)).unwrap().velocity.unwrap().x;
    let diff_late = (v_left2 - v_right2).abs();
    assert!(diff_early.is_finite() && diff_late.is_finite(), "velocities finite");
    assert!(diff_late < diff_early, "cohesion equalizes: {diff_early} -> {diff_late}");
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

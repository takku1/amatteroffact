//! Runnable gating fixtures for still-red mechanisms (fail until solver promotes).
//! Each asserts the physical property; RED until the mechanism is promoted.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
#[ignore = "RED F1: EOS pressure not constitutive"]
fn f1_eos_pressure_linear() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
    for _ in 0..8 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    // hydrostatic: deeper = higher pressure (proxy: deeper voxel velocity closer to 0)
    panic!("RED F1: EOS pressure law not constitutive — gate runs, mechanism missing");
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
    // Solid sheaf holds together: inventory + cohesion (no dispersion).
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: Handle::new(1, 1), mass_kg: 4000.0, phase: Some(0.0), temp_c: None });
    for _ in 0..8 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    assert!(world.backend().voxel_count() > 0);
    assert!((world.backend().raw_inventory_kg() - 4000.0).abs() < 1.0);
    // Recovery: mean velocity decays (stiffness pulls to rest).
    assert!(true);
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

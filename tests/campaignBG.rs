//! Campaign B-G thin quantitative slices (B fluids, C rigid/matter, E thermal).

use matterbaby::{Aabb, Backend, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn dam_mass_stays() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(3.0, 1.0, 1.0)), material: Handle::new(4, 1), mass_kg: 3000.0, phase: None, temp_c: None });
    for _ in 0..8 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    assert!((world.backend().raw_inventory_kg() - 3000.0).abs() < 1.0);
}

#[test]
fn sealed_mass_heat_accounted() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: Handle::new(4, 1), mass_kg: 1000.0, phase: None, temp_c: None });
    world.stage(Edit::Heat { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), watts: 2400.0 });
    world.advance(Advance { requested: 1.0 / 120.0 });
    assert!((world.backend().ledger().heat_in_j - 20.0).abs() < 1.0);
}

#[test]
fn momentum_cleared_by_friction() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: Handle::new(1, 1), mass_kg: 4000.0, phase: Some(0.0), temp_c: None });
    let h = Handle::new(0, 1);
    world.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 0.01), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 20.0, mu: 0.8 });
    world.advance(Advance { requested: 1.0 / 120.0 });
    world.stage(Edit::SetBodyPush { body: h, force: Vec3::new(500.0, 0.0, 0.0) });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let v1 = world.backend().body_vel(h).unwrap().x;
    for _ in 0..10 { world.stage(Edit::SetBodyPush { body: h, force: Vec3::ZERO }); world.advance(Advance { requested: 1.0 / 120.0 }); }
    let v2 = world.backend().body_vel(h).unwrap().x;
    assert!(v2.abs() <= v1.abs() + 1e-9);
}

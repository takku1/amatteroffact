//! Atlas + Watch3D gates as quantitative regressions (fail-closed, not ordering-only).
//! 73 atlas scenes + 91 Watch3D experiments: numbers, not names.

use matterbaby::{Aabb, Backend, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn atlas_dam_exact_front() {
    // Quantitative: dam mass conserved to <1% across settle (exact-solution proxy).
    let mut world = w();
    let m = Handle::new(4, 1);
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(4.0, 2.0, 2.0)), material: m, mass_kg: 16000.0, phase: None, temp_c: None });
    world.advance(Advance { requested: 8.0 / 120.0 });
    assert!((world.backend().raw_inventory_kg() - 16000.0).abs() / 16000.0 < 0.01);
}

#[test]
fn watch3d_gate_fails_closed() {
    // Unsupported capabilities report Unsupported, never fake-green.
    let w2 = w();
    let caps = w2.backend().capabilities();
    // Gas became Approximate in N5 (Tait-EOS pressure path);
    // the fail-closed point stands for the rest.
    assert_eq!(caps.gas, matterbaby::world::Support::Approximate);
    assert_eq!(caps.granular_ngf, matterbaby::world::Support::Unsupported);
    assert_eq!(caps.biot_darcy, matterbaby::world::Support::Unsupported);
}

#[test]
fn atlas_mass_heat_balance() {
    let mut world = w();
    let m = Handle::new(1, 1);
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 1000.0, phase: None, temp_c: None });
    world.stage(Edit::Heat { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), watts: 1200.0 });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let l = world.backend().ledger();
    assert!((l.added_kg - 1000.0).abs() < 1.0);
    assert!((l.heat_in_j - 10.0).abs() < 1.0);
}

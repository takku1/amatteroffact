//! Conservation + restore gates with real mechanisms (can fail on the P0s).

use matterbaby::{Aabb, Backend, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn multi_material_inventory_preserved() {
    let mut world = w();
    let a = Handle::new(1, 1); let b = Handle::new(4, 1);
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: a, mass_kg: 1000.0, phase: None, temp_c: None });
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: b, mass_kg: 1000.0, phase: None, temp_c: None });
    world.advance(Advance { requested: 1.0 / 120.0 });
    assert!((world.backend().raw_inventory_kg() - 2000.0).abs() < 1.0);
    world.advance(Advance { requested: 4.0 / 120.0 });
    for material in [a, b] {
        let kg: f64 = world.backend().particles().iter()
            .flat_map(|p| &p.stock)
            .filter(|(id, _)| *id == material)
            .map(|(_, mass)| *mass).sum();
        assert!((kg - 1000.0).abs() < 1e-9, "{material:?} {kg} kg");
    }
    assert!((world.backend().raw_inventory_kg() - 2000.0).abs() < 1.0, "merges must not eat a species");
}

#[test]
fn source_sink_duration_scaled_and_capped() {
    let mut world = w();
    let m = Handle::new(1, 1);
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 100.0, phase: None, temp_c: None });
    world.advance(Advance { requested: 1.0 / 120.0 });
    world.stage(Edit::Source { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, rate_kg_s: 120.0 });
    world.advance(Advance { requested: 1.0 / 120.0 });
    assert!((world.backend().ledger().source_kg - 1.0).abs() < 1e-9, "120 kg/s * 1/120 s = 1 kg");
    world.stage(Edit::Sink { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, rate_kg_s: 1e9 });
    world.advance(Advance { requested: 1.0 / 120.0 });
    // Sink capped at available (~101+1 kg), never overbooks.
    assert!(world.backend().ledger().sink_kg <= 103.0 && world.backend().ledger().sink_kg > 0.0);
}

#[test]
fn world_save_restore_reproduces_continuation() {
    let mut a = w();
    let m = Handle::new(1, 1);
    a.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: m, mass_kg: 2000.0, phase: None, temp_c: None });
    a.advance(Advance { requested: 2.0 / 120.0 });
    let snap = a.save();
    let mut b = w();
    b.restore(&snap).unwrap();
    assert_eq!(a.backend().snapshot_blob(), b.backend().snapshot_blob());
    a.advance(Advance { requested: 2.0 / 120.0 });
    b.advance(Advance { requested: 2.0 / 120.0 });
    assert_eq!(a.backend().snapshot_blob(), b.backend().snapshot_blob());
}

#[test]
fn malformed_snapshot_errors_not_panics() {
    let mut b = w();
    assert!(Backend::restore(b.backend_mut(), b"").is_err());
    assert!(Backend::restore(b.backend_mut(), &[1, 2]).is_err());
    assert!(Backend::restore(b.backend_mut(), &[0xff; 100]).is_err());
}

#[test]
fn torque_integrates() {
    let mut w = world();
    w.backend_mut().set_rigid_plane(Vec3::ZERO,Vec3::new(0.0,0.0,1.0)).unwrap();
    let h = Handle::new(0, 1);
    w.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 0.5), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 20.0, mu: 0.05 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    w.stage(Edit::SetBodyPush { body: h, force: Vec3::new(3000.0, 0.0, 0.0) });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let r = w.backend().body_rot(h).unwrap();
    assert!(r.z != 0.0 || r.y != 0.0, "friction torque must spin the body: {r:?}");
}

fn world() -> World<VolumetricSparse> { w() }

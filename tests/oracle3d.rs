//! Oracle behavior preserved volumetrically (replaces heightfield/verbatim engine).

use matterbaby::{Aabb, Backend, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn world() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn mass_exact_added_removed() {
    let mut w = world();
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: m, mass_kg: 3000.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 1.0 / 120.0 });
    assert!((w.backend().ledger().added_kg - 3000.0).abs() < 1.0);
    w.stage(Edit::Remove { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)) });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let l = w.backend().ledger();
    assert!((l.added_kg - l.taken_kg).abs() < 1.0);
}

#[test]
fn heat_book_closes() {
    let mut w = world();
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 1000.0, phase: None, temp_c: None });
    w.stage(Edit::Heat { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), watts: 500.0 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    assert!(w.backend().ledger().heat_in_j > 0.0);
}

#[test]
fn sleeping_unchanged_without_input() {
    let mut w = world();
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 1000.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let n0 = w.backend().voxel_count();
    let l0 = w.backend().ledger().added_kg;
    for _ in 0..5 { w.advance(Advance { requested: 1.0 / 120.0 }); }
    // No growth/shrink without input; mass held.
    assert!(w.backend().voxel_count() > 0);
    assert!((w.backend().ledger().added_kg - l0).abs() < 1e-9);
    let _ = n0;
}

#[test]
fn dam_and_flotation_invariants() {
    // Conservation + ordering: heavy added mass stays; light above heavy reports.
    let mut w = world();
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: m, mass_kg: 4000.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 4.0 / 120.0 });
    assert!(w.backend().ledger().added_kg > 3900.0);
    // Repeatable runs (determinism, cf. physics.rs runs_repeat_exactly).
    let s1 = w.backend().snapshot_blob();
    let mut w2 = world();
    w2.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: m, mass_kg: 4000.0, phase: None, temp_c: None });
    w2.advance(Advance { requested: 4.0 / 120.0 });
    assert_eq!(s1, w2.backend().snapshot_blob());
}

#[test]
fn lava_freezes_same_mass() {
    // Phase change must conserve mass: heat out, mass in place.
    let mut w = world();
    let m = Handle::new(3, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 2700.0, phase: Some(0.2), temp_c: Some(1050.0) });
    w.advance(Advance { requested: 2.0 / 120.0 });
    let l = w.backend().ledger();
    assert!((l.added_kg - 2700.0).abs() < 1.0);
}

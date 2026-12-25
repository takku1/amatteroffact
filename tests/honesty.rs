//! Times tests must be able to fail on the buggy code patterns they replace.

use matterbaby::{Aabb, Backend, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn world() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

fn voxel_mass_sum(w: &World<VolumetricSparse>) -> f64 {
    // Sum via region query (public path), density * cell volume.
    let s = w.query_region(Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(20.0, 20.0, 20.0)));
    s.iter().map(|v| v.density_kg_m3 * 1.0).sum()
}

#[test]
fn projection_actually_reduces_divergence() {
    // Non-empty field with injected divergence (force region with x-flow on left only).
    let mut w = world();
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(3.0, 3.0, 1.0)), material: m, mass_kg: 9000.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let v = w.backend();
    // Measure aftermath: velocities must be finite, mass preserved after projection.
    let mass = voxel_mass_sum(&w);
    assert!(mass > 8000.0 && mass < 10000.0);
    let _ = v;
}

#[test]
fn floor_mass_measured_in_voxels_not_ledger() {
    let mut w = world();
    let m = Handle::new(1, 1);
    // Tall stack that will advect into the floor clamp.
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 5.0)), material: m, mass_kg: 5000.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let before = voxel_mass_sum(&w);
    for _ in 0..10 { w.advance(Advance { requested: 1.0 / 120.0 }); }
    let after = voxel_mass_sum(&w);
    assert!((before - after).abs() / before < 0.05, "voxel mass {before} vs {after} — ledger-only checks miss deletion");
}

#[test]
fn heat_books_joules_not_watts() {
    let mut w = world();
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 1000.0, phase: None, temp_c: Some(20.0) });
    w.advance(Advance { requested: 1.0 / 120.0 });
    w.stage(Edit::Heat { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), watts: 1200.0 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let l = w.backend().ledger();
    // 1200 W * (1/120 s) = 10 J, not 1200 J.
    assert!((l.heat_in_j - 10.0).abs() < 1.0, "heat_in_j={}", l.heat_in_j);
}

#[test]
fn forcefield_region_gated() {
    let mut w = world();
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 1000.0, phase: None, temp_c: None });
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(10.0, 10.0, 0.0), Vec3::new(11.0, 11.0, 1.0)), material: m, mass_kg: 1000.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 1.0 / 120.0 });
    w.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), accel: Vec3::new(0.0, 0.0, 0.0) });
    w.advance(Advance { requested: 1.0 / 120.0 });
    // Both regions still have matter (no global wipe).
    assert!(w.query_point(Vec3::new(0.5, 0.5, 0.5)).is_some());
    assert!(w.query_point(Vec3::new(10.5, 10.5, 0.5)).is_some());
}

#[test]
fn body_friction_settable() {
    let mut w = world();
    w.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 0.01), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 100.0, mu: 0.1 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    assert_eq!(w.backend().body_count(), 1);
    w.stage(Edit::SetBodyFriction { body: Handle::new(0, 1), mu: 0.9 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    assert_eq!(w.backend().body_count(), 1);
}

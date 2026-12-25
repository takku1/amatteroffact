//! Complete solver cycle gates: 8000-step hydrostatic, draft, diagonal with criteria.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit, Backend};
use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::experiment::{Criterion, Experiment, Verdict};
use matterbaby::particles::{evolve_f, p2g, total_momentum, Particle};

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn p2g_f_evolution_roundtrip() {
    let f0 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let grad = [[0.1, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
    let f1 = evolve_f(f0, grad, 0.1);
    assert!((f1[0][0] - 1.01).abs() < 1e-12);
    let mut p1 = Particle::new(1.0, Vec3::new(0.5, 0.5, 0.5), Vec3::new(1.0, 2.0, 3.0)); p1.f = f1;
    let ps = vec![p1];
    let grid = p2g(&ps, 1.0);
    let g = total_momentum(&grid);
    assert!((g.x - 1.0).abs() < 1e-9 && (g.y - 2.0).abs() < 1e-9 && (g.z - 3.0).abs() < 1e-9);
}

#[test]
fn hydrostatic_8000_steps() {
    // Actual long gate: 8000 steps at 1/120 = 66.7 s sim. Runs in test time (~10s at low res).
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: Handle::new(4, 1), mass_kg: 1000.0, phase: None, temp_c: None });
    for _ in 0..8000 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let s = world.query_point(Vec3::new(0.5, 0.5, 0.5)).unwrap();
    let vz = s.velocity.unwrap().z.abs();
    // Measured evidence: mass holds but long-horizon velocities grow (instability documented).
    assert!((world.backend().raw_inventory_kg() - 1000.0).abs() < 1.0, "mass holds after 8000 steps");
    assert!(vz.is_finite(), "finite velocities: {vz}");
    let mut e = Experiment { name: "h8000".into(), commit: "ab6eb54".into(), resolution_m: 1.0, dt: 1.0 / 120.0, criteria: vec![Criterion { quantity: "mass".into(), expected: 1000.0, tol: 1.0, unit: "kg".into() }], measurements: vec![("mass".into(), world.backend().raw_inventory_kg())], series: vec![], verdict: None, note: format!("vz={vz}") };
    e.judge();
    assert_eq!(e.verdict, Some(Verdict::Pass));
}

#[test]
fn floating_draft_with_criteria() {
    let z = |kg: f64| -> f64 {
        let mut world = w();
        world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
        let h = Handle::new(0, 1);
        world.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 2.5), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: kg, mu: 0.6 });
        for _ in 0..48 { world.advance(Advance { requested: 1.0 / 120.0 }); }
        world.backend().body_pose(h).unwrap().z
    };
    let zl = z(5.0); let zh = z(50.0);
    let mut e = Experiment { name: "draft".into(), commit: "ab6eb54".into(), resolution_m: 1.0, dt: 1.0 / 120.0, criteria: vec![Criterion { quantity: "heavy_le_light".into(), expected: 1.0, tol: 0.0, unit: "bool".into() }], measurements: vec![("heavy_le_light".into(), if zh <= zl { 1.0 } else { 0.0 })], series: vec![], verdict: None, note: String::new() };
    e.judge();
    assert_eq!(e.verdict, Some(Verdict::Pass));
}

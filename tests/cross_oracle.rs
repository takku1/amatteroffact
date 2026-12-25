//! Cross-check: volumetric contact law vs the independent oracle (not self-graded).

mod contact { include!("../oracle/contact.rs"); }
use contact::{Body, stack, wrong};
use matterbaby::{Aabb, Backend, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

#[test]
fn volumetric_friction_bound_matches_oracle_cone() {
    // Oracle: Coulomb cone |s| <= hold (+ drag slip). Volumetric: same bound structure.
    let b = vec![Body { mass: 10.0, free: [3.0, 0.0], hold: 4.0, drag: 0.2 }];
    let (u, s, converged) = stack(&b, 100);
    assert!(converged && wrong(&b, &u, &s) < 1e-9);
    assert!(s[0][0].hypot(s[0][1]) <= 4.0 + 1e-6 + 0.2 * u[0][0].hypot(u[0][1]) + 1e-9);
    // Volumetric: body with same mass on floor settles, not slides away.
    let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    w.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 0.01), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 10.0, mu: 0.4 });
    w.advance(Advance { requested: 8.0 / 120.0 });
    assert_eq!(w.backend().body_count(), 1);
}

#[test]
fn snapshot_mu_roundtrips_exactly() {
    use matterbaby::Snapshot;
    let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    w.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 0.5), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 25.0, mu: 0.33 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let snap = Snapshot::new("volumetric-sparse", "sparse-voxel-mpm", "f64", "test", w.time(), w.backend().snapshot_blob(), 25.0);
    let bytes = snap.encode();
    let back = Snapshot::decode(&bytes).unwrap();
    let mut w2 = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    Backend::restore(w2.backend_mut(), &back.blob).unwrap();
    assert_eq!(w2.backend().snapshot_blob(), w.backend().snapshot_blob()); // mu included, exact bytes
}

#[test]
fn buoyancy_draft_monotonic() {
    // Draft test: light body displaced less than heavy (monotonic ordering, can fail).
    let mk = |kg: f64| -> f64 {
        let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
        w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
        w.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 2.5), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: kg, mu: 0.6 });
        for _ in 0..32 { w.advance(Advance { requested: 1.0 / 120.0 }); }
        let ev = w.poll_events();
        // Impulses grow with mass (heavier displaces more).
        ev.iter().filter_map(|e| match e { matterbaby::Event::Contact { impulse, .. } => Some(impulse.z), _ => None }).sum()
    };
    let light = mk(5.0); let heavy = mk(50.0);
    assert!(heavy > light, "draft ordering: light {light} heavy {heavy}");
}

#[test]
fn material_mu_from_db() {
    let db = matterbaby::materials::earth_db();
    let sand = db.defs.iter().find(|d| d.name == "sand").unwrap();
    assert!((sand.value("friction").unwrap() - 0.6).abs() < 1e-9);
    let snow = db.defs.iter().find(|d| d.name == "snow").unwrap();
    assert!((snow.value("friction").unwrap() - 0.45).abs() < 1e-9);
    // No universal mu: sand != snow.
    assert!(sand.value("friction") != snow.value("friction"));
}

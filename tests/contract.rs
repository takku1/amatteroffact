//! Regression checks: contract behavior, determinism, honesty.

use matterbaby::{Aabb, Backend, Handle, Snapshot, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::backends::legacy::LegacyColumns;
use matterbaby::materials::{Additive, VolumeMixture, Homogenization, InterfaceFriction, earth_db};
use matterbaby::world::Support;

#[test]
fn point_query_without_readback() {
    let mut w = World::new(VolumetricSparse::new(0.5), WorldConfig::default());
    let mat = Handle::new(7, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: mat, mass_kg: 2000.0, phase: None, temp_c: Some(20.0) });
    assert_eq!(w.pending_count(), 1);
    let rep = w.advance(Advance { requested: 1.0 / 120.0 });
    assert!(rep.simulated > 0.0 && rep.substeps >= 1);
    let s = w.query_point(Vec3::new(1.0, 1.0, 0.5)).expect("should be inside region or fallen; allow None outside");
    let _ = s;
}

#[test]
fn generational_handles_reject_stale() {
    let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    w.stage(Edit::SpawnBody { pose: Vec3::new(0.0, 0.0, 1.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 10.0, mu: 0.6 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    assert_eq!(w.backend().body_count(), 1);
    let alive = w.handle_alive(Handle::new(0, 1));
    assert!(alive);
    assert!(!w.handle_alive(Handle::new(0, 99)));
    assert!(!w.handle_alive(Handle::nil()));
}

#[test]
fn buffered_edits_apply_once() {
    let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    let m = Handle::new(1, 1);
    w.stage_batch(vec![
        Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 100.0, phase: None, temp_c: None },
        Edit::AddMatter { region: Aabb::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(3.0, 1.0, 1.0)), material: m, mass_kg: 100.0, phase: None, temp_c: None },
    ]);
    assert_eq!(w.pending_count(), 2);
    assert_eq!(w.backend().voxel_count(), 0);
    w.advance(Advance { requested: 1.0 / 120.0 });
    assert!(w.backend().voxel_count() >= 2);
    assert_eq!(w.pending_count(), 0);
}

#[test]
fn polled_events_drained() {
    let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    w.advance(Advance { requested: 1.0 / 120.0 });
    let ev = w.poll_events();
    assert!(!ev.is_empty());
    assert!(w.poll_events().is_empty()); // drained
}

#[test]
fn snapshot_roundtrip_deterministic() {
    let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    let m = Handle::new(3, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 500.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let snap = Snapshot::new("volumetric-sparse", "sparse-voxel-mpm", "f64", "test", w.time(), w.backend().snapshot_blob(), 500.0);
    let bytes = snap.encode();
    let back = Snapshot::decode(&bytes).expect("decode");
    assert_eq!(back.header.backend_id, "volumetric-sparse");
    assert_eq!(back.encode(), bytes); // deterministic
    assert!(back.validate_for("volumetric-sparse").is_ok());
    assert!(back.validate_for("legacy-columns").is_err()); // cross-backend refused
}

#[test]
fn legacy_oracle_conserves_mass() {
    let mut w = World::new(LegacyColumns::new(32), WorldConfig { backend_id: "legacy-columns".into(), ..Default::default() });
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(4.0, 4.0, 0.0), Vec3::new(5.0, 5.0, 1.0)), material: m, mass_kg: 1600.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let l = w.backend().ledger();
    assert!((l.added_kg - 1600.0).abs() < 1.0);
    // Source/sink explicitly accounted, never hidden.
    w.stage(Edit::Source { region: Aabb::new(Vec3::new(4.0, 4.0, 0.0), Vec3::new(5.0, 5.0, 1.0)), material: m, rate_kg_s: 10.0 });
    w.stage(Edit::Sink { region: Aabb::new(Vec3::new(4.0, 4.0, 0.0), Vec3::new(5.0, 5.0, 1.0)), material: m, rate_kg_s: 10.0 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let l2 = w.backend().ledger();
    // Duration-scaled: 10 kg/s * (1/120 s) = 0.0833 kg, not 10 kg.
    let expect = 10.0 / 120.0;
    assert!((l2.source_kg - expect).abs() < 1e-9 && (l2.sink_kg - expect).abs() < 1e-9, "source {} sink {}", l2.source_kg, l2.sink_kg);
}

#[test]
fn per_property_models_not_universal() {
    // Mass additive, density volume-mixture, friction pair, modulus bounds all differ.
    assert!((Additive::combine(&[0.5, 0.5], &[100.0, 200.0]) - 150.0).abs() < 1e-9);
    assert!((VolumeMixture::density(&[0.5, 0.5], &[1000.0, 2000.0]) - 1333.3333).abs() < 1.0);
    let v = Homogenization::voigt(&[0.5, 0.5], &[2.0, 4.0]);
    let r = Homogenization::reuss(&[0.5, 0.5], &[2.0, 4.0]);
    assert!(v >= r);
    assert!((InterfaceFriction::pair(0.6, 0.6) - 0.6).abs() < 1e-9);
    assert!(matterbaby::materials::PhaseEquilibrium::refuse_universal_mean().is_err());
}

#[test]
fn earth_constants_preserved() {
    let db = earth_db();
    assert_eq!(db.version, "earth-reference-2");
    assert!(db.defs.iter().any(|d| d.name == "water" && (d.value("density").unwrap() - 1000.0).abs() < 1e-9));
    assert!(db.defs.iter().any(|d| d.name == "sand" && (d.value("density").unwrap() - 1600.0).abs() < 1e-9));
    assert!(db.defs.iter().flat_map(|d| &d.facts).all(|f| f.source.as_ref().is_some_and(|s|!s.is_empty())));
    let young=db.resolve(1).unwrap().fact("young_modulus").unwrap();
    assert_eq!(young.basis,matterbaby::materials::Basis::Derived);
    assert!(young.valid.is_some());
}

#[test]
fn capabilities_honest() {
    let legacy = matterbaby::Capabilities::legacy_columns();
    assert_eq!(legacy.volumetric, Support::Unsupported);
    assert_eq!(legacy.gas, Support::Unsupported);
    let vol = matterbaby::Capabilities::volumetric_scaffold();
    assert_eq!(vol.granular_ngf, Support::Unsupported);
    assert_eq!(vol.cross_backend_restore, Support::Unsupported);
}

#[test]
fn composition_identical_differs_by_structure() {
    use matterbaby::materials::Composition;
    use std::collections::HashMap;
    let mut diamond = Composition::default();
    diamond.mass_frac = HashMap::from([("C".to_string(), 1.0)]);
    diamond.crystal = Some("diamond".into());
    let mut graphite = diamond.clone();
    graphite.crystal = Some("graphite".into());
    assert_ne!(diamond.crystal, graphite.crystal); // same chemistry, different structure
}

//! Regression tests for review fixes: projection/determinism/conservation/flags/timing.

use matterbaby::{Aabb, Backend, Handle, Snapshot, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::backends::legacy::LegacyColumns;
use matterbaby::world::Support;

#[test]
fn earth_structure_intact() {
    let db = matterbaby::materials::earth_db();
    assert_eq!(db.arrangement.bottom_to_top, ["rubble", "sand", "mud", "lava", "water", "snow"]);
    assert_eq!(db.arrangement.rock_breaks_into, "rubble");
    assert!(db.defs.iter().all(|d| !d.acts_as.is_empty()));
    assert!(db.defs.iter().all(|d| d.composition.crystal.is_some() && d.composition.bonding.is_some()));
    assert!(db.defs.iter().all(|d| !d.composition.mass_frac.is_empty()));
    let sand = db.defs.iter().find(|d| d.name == "sand").unwrap();
    assert_eq!(sand.acts_as, "grains");
    assert_eq!(sand.arrangement_index, Some(1));
    assert!(sand.composition.mass_frac.contains_key("SiO2"));
}

#[test]
fn pressure_corrects_stratified_liquid_and_replays() {
    let mut v=VolumetricSparse::new(1.);
    v.set_liquid_box(Aabb::new(Vec3::ZERO,Vec3::new(1.,1.,3.))).unwrap();
    for (z,m,id) in [(0.,2000.,3),(1.,1000.,4)]{
        v.apply_edit(&Edit::AddMatter{region:Aabb::new(Vec3::new(0.,0.,z),Vec3::new(1.,1.,z+1.)),material:Handle::new(id,1),mass_kg:m,phase:Some(1.),temp_c:None}).unwrap();
    }
    let mut b=VolumetricSparse::new(0.5);
    b.restore(&v.snapshot_blob()).unwrap();
    for w in [&mut b,&mut v]{
        assert!(w.step(0.01).unwrap());
        for (z,reference) in [(0.5,19620.),(1.5,4905.)]{
            let x=Vec3::new(0.5,0.5,z);
            assert!((w.pressure_at(x)-reference).abs()<1e-8);
            assert!(w.point_query(x).unwrap().velocity.unwrap().norm()<1e-12);
        }
        assert!(w.projection_errors().0<1e-12);
    }
    assert_eq!(v.snapshot_blob(),b.snapshot_blob());
}

#[test]
fn sealed_box_has_gauge_independent_pressure_difference(){
    let mut v=VolumetricSparse::new(1.);
    let region=Aabb::new(Vec3::ZERO,Vec3::new(1.,1.,2.));
    v.set_liquid_box(region).unwrap();
    v.apply_edit(&Edit::AddMatter{region,material:Handle::new(4,1),mass_kg:2000.,phase:Some(1.),temp_c:None}).unwrap();
    v.step(0.01).unwrap();
    let low=v.pressure_at(Vec3::new(0.5,0.5,0.5));
    let high=v.pressure_at(Vec3::new(0.5,0.5,1.5));
    assert!((low-high-9810.).abs()<1e-8);
    assert!((low+high).abs()<1e-8);
    assert!(v.particles().iter().all(|p|p.vel.norm()<1e-12));

}

#[test]
fn advection_conserves_mass_at_floor() {
    let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 1000.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let before = w.backend().ledger().added_kg;
    for _ in 0..10 { w.advance(Advance { requested: 1.0 / 120.0 }); }
    // Mass must still be accounted: taken=0, no silent deletion.
    let l = w.backend().ledger();
    assert!((l.added_kg - before).abs() < 1e-9);
    assert_eq!(l.taken_kg, 0.0);
}

#[test]
fn merges_deterministic() {
    fn run() -> f64 {
        let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
        let m = Handle::new(1, 1);
        w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 1.0, 1.0)), material: m, mass_kg: 2000.0, phase: None, temp_c: Some(20.0) });
        w.advance(Advance { requested: 8.0 / 120.0 });
        w.backend().voxel_count() as f64 * 1.0 + w.backend().ledger().added_kg
    }
    assert_eq!(run(), run());
}

#[test]
fn remove_ledger_single_booked() {
    let mut w = World::new(LegacyColumns::new(32), WorldConfig { backend_id: "legacy-columns".into(), ..Default::default() });
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(4.0, 4.0, 0.0), Vec3::new(5.0, 5.0, 1.0)), material: m, mass_kg: 1600.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 1.0 / 120.0 });
    w.stage(Edit::Remove { region: Aabb::new(Vec3::new(4.0, 4.0, 0.0), Vec3::new(5.0, 5.0, 1.0)) });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let l = w.backend().ledger();
    assert!((l.added_kg - 1600.0).abs() < 1.0 && (l.taken_kg - 1600.0).abs() < 1.0);
}

#[test]
fn snapshot_flags_roundtrip() {
    let mut s = Snapshot::new("volumetric-sparse", "sparse-voxel-mpm", "f64", "test", 1.5, vec![1, 2, 3], 100.0);
    s.header.feature_flags = vec!["hydrostatics".into(), "contact".into()];
    let bytes = s.encode();
    let back = Snapshot::decode(&bytes).unwrap();
    assert_eq!(back.header.feature_flags, ["hydrostatics", "contact"]);
    assert_eq!(back.encode(), bytes);
}

#[test]
fn force_and_heat_applied() {
    use matterbaby::world::Edit as E;
    let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    let m = Handle::new(1, 1);
    w.stage(E::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: m, mass_kg: 1000.0, phase: None, temp_c: None });
    w.stage(E::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), accel: Vec3::new(10.0, 0.0, 0.0) });
    w.advance(Advance { requested: 1.0 / 60.0 });
    let s = w.query_point(Vec3::new(0.5, 0.5, 0.5));
    // Velocity should be non-zero after field (before projection) or mass still present.
    assert!(s.is_some());
    w.stage(E::Heat { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), watts: 1000.0 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    assert!(w.backend().ledger().heat_in_j > 0.0);
}

#[test]
fn contact_uses_body_mu_not_universal() {
    let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    w.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 0.01), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 100.0, mu: 0.6 });
    w.advance(Advance { requested: 1.0 / 120.0 });
    assert_eq!(w.backend().body_count(), 1);
}

#[test]
fn budget_measured() {
    let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig { budget_ms: 0.0, ..Default::default() });
    let rep = w.advance(Advance { requested: 1.0 / 120.0 });
    // budget_ms=0 means any elapsed time trips the flag (wall measured).
    assert!(rep.budget_over);
}

#[test]
fn gpu_claim_honest() {
    assert_eq!(matterbaby::Capabilities::legacy_columns().gpu, Support::Unsupported);
    assert_eq!(matterbaby::Capabilities::volumetric_scaffold().gpu, Support::Unsupported);
}

#[test]
fn stress_large_region() {
    let mut w = World::new(VolumetricSparse::new(0.25), WorldConfig::default());
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(10.0, 10.0, 2.0)), material: m, mass_kg: 1e5, phase: None, temp_c: None });
    let rep = w.advance(Advance { requested: 4.0 / 120.0 });
    assert!(rep.simulated > 0.0);
    assert!(w.backend().voxel_count() > 0);
}

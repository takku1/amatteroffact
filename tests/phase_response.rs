use matterbaby::{
    backends::volumetric::VolumetricSparse, materials::earth_db, Aabb, Backend, Edit, Handle,
    PhaseResponse, Vec3,
};
fn region() -> Aabb {
    Aabb::new(Vec3::ZERO, Vec3::new(1., 1., 1.))
}
fn sample(id: Handle, t: f64, f: Option<f64>) -> Edit {
    Edit::AddMatter {
        region: region(),
        material: id,
        mass_kg: 1.,
        phase: f,
        temp_c: Some(t),
    }
}
fn start() -> VolumetricSparse {
    let mut v = VolumetricSparse::new(1.);
    v.set_gravity(Vec3::ZERO);
    v
}
#[test]
fn identity_survives_reordering_and_missing_data_is_reported() {
    let mut db = earth_db();
    let id = db.handle("silicate.intact").unwrap();
    db.defs.reverse();
    for d in &mut db.defs {
        d.arrangement_index = None;
    }
    assert_eq!(db.resolve(id.index()).unwrap().id, "silicate.intact");
    assert_eq!(db.handle("silicate.intact"), Some(id));
    assert!(db.register(db.defs[0].clone()).is_err());
    let mut v = start();
    assert!(v
        .apply_edit(&sample(Handle::new(999, 1), 20., None))
        .is_err());
    assert!(v
        .apply_edit(&sample(Handle::new(id.index(), 3), 20., None))
        .is_err());
    assert_eq!(v.raw_inventory_kg(), 0.);
    // F11 repair: preset silicate.intact now carries sourced
    // mechanics facts, so it no longer serves as the missing-data
    // specimen. Strip the mechanics facts from THIS db's def and
    // run the backend on it — the reporting behavior for genuinely
    // missing data is what is under test.
    for d in &mut db.defs {
        if d.id == "silicate.intact" {
            d.facts.retain(|f| {
                !matches!(f.name.as_str(), "young_modulus" | "poisson_ratio" | "yield_stress")
            });
        }
    }
    let mut v = VolumetricSparse::with_materials(1., db, Vec3::ZERO).unwrap();
    v.apply_edit(&sample(id, 20., None)).unwrap();
    v.apply_edit(&Edit::Heat {
        region: region(),
        watts: 100.,
    })
    .unwrap();
    v.step(1.).unwrap();
    assert_eq!(v.matter_totals().missing_heat_capacity_kg, 1.);
    assert_eq!(v.matter_totals().unsupported_mechanics_kg, 1.);
    assert_eq!(v.ledger().heat_in_j, 0.);
    assert_eq!(v.particles()[0].temp_c, 20.);
    assert!(v
        .drain_events()
        .iter()
        .any(|e| matches!(e, matterbaby::Event::Refused { .. })));
}
#[test]
fn same_temperature_can_retain_different_histories() {
    let id = earth_db().handle("h2o.bulk").unwrap();
    let mut v = start();
    for f in [0., 1.] {
        v.apply_edit(&sample(id, -1., Some(f))).unwrap();
    }
    v.step(1.).unwrap();
    assert_eq!(v.particles()[0].liq, 0.);
    assert_eq!(v.particles()[1].liq, 1.);
    assert_eq!(v.matter_totals().latent_j, 333500.);
}
#[test]
fn relaxation_resolves_time_and_conserves_enthalpy() {
    let id = earth_db().handle("h2o.bulk").unwrap();
    for n in [1, 2, 10, 100] {
        let mut v = start();
        v.apply_edit(&sample(id, -1., Some(1.))).unwrap();
        v.set_phase_response(id, PhaseResponse::Relaxation { seconds: 2. }, 100000.)
            .unwrap();
        let mut restored = start();
        restored.restore(&v.snapshot_blob()).unwrap();
        for _ in 0..n {
            for w in [&mut v, &mut restored] {
                w.step(1. / n as f64).unwrap();
            }
        }
        assert_eq!(v.snapshot_blob(), restored.snapshot_blob());
        let exact = 1. - 4186. / 333500. * (1. - (-0.5_f64).exp());
        let p = &v.particles()[0];
        assert!((p.liq - exact).abs() < 1e-12);
        assert!(p.temp_c > -1. && p.temp_c < 0.);
        let t = v.matter_totals();
        assert!((t.sensible_j + t.latent_j - 329314.).abs() < 1e-7);
    }
}
#[test]
fn coexistence_shifts_with_absolute_pressure_at_equal_enthalpy() {
    let id = earth_db().handle("h2o.bulk").unwrap();
    for pressure in [100000., 1100000.] {
        let mut v = start();
        v.apply_edit(&sample(id, 0., Some(0.5))).unwrap();
        v.set_phase_response(id, PhaseResponse::Equilibrium, pressure)
            .unwrap();
        v.step(0.01).unwrap();
        let p = &v.particles()[0];
        let shift = if pressure == 100000. { 0. } else { -0.0742 };
        assert!((p.temp_c - shift).abs() < 1e-10);
        assert!((p.liq - (166750. - 2093. * shift) / (333500. + 2093. * shift)).abs() < 1e-12);
        let t = v.matter_totals();
        assert!((t.sensible_j + t.latent_j - 166750.).abs() < 1e-8);
    }
}

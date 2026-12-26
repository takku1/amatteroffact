use matterbaby::{backends::volumetric::VolumetricSparse, Aabb, Backend, Edit, Handle, Vec3};
fn region(i: u32) -> Aabb {
    let x = i as f64 * 3.;
    Aabb::new(Vec3::new(x, 0., 0.), Vec3::new(x + 1., 1., 1.))
}
#[test]
fn additions_and_sources_follow_material_records_including_unlayered_rock() {
    let mut v = VolumetricSparse::new(1.);
    v.set_gravity(Vec3::ZERO);
    let db = matterbaby::materials::earth_db();
    for i in 0..db.defs.len() as u32 {
        let material = Handle::new(i, 1);
        v.apply_edit(&Edit::AddMatter {
            region: region(i),
            material,
            mass_kg: 1.,
            phase: None,
            temp_c: None,
        })
        .unwrap();
        v.apply_edit(&Edit::Source {
            region: region(i),
            material,
            rate_kg_s: 100.,
        })
        .unwrap();
    }
    v.step(0.01).unwrap();
    assert_eq!(v.particle_count(), db.defs.len() * 2);
    for p in v.particles() {
        let c = &db.resolve(p.mat).unwrap().composition;
        assert_eq!(p.liq, c.phase.liquid);
        assert_eq!(p.porc, c.porosity.unwrap_or(0.));
    }
    let totals = v.matter_totals();
    assert_eq!(totals.mass_kg, 22.);
    assert_eq!(totals.constituent_kg["H2O"], 4.);
    assert_eq!(totals.constituent_kg["SiO2"], 14.);
    assert_eq!(totals.constituent_kg["clay"], 2.);
    // Dry air (wire 10, added in N5): 2 kg split by its
    // recorded mass fractions.
    assert!((totals.constituent_kg["N2"] - 2. * 0.7552).abs() < 1e-12);
    assert!((totals.constituent_kg["O2"] - 2. * 0.2319).abs() < 1e-12);
    assert!((totals.constituent_kg["Ar"] - 2. * 0.0129).abs() < 1e-12);
    assert_eq!(totals.uncharacterized_kg, 0.);
    assert_eq!(totals.unresolved_element_kg, 2.);
    assert!((totals.element_kg["H"] - 4. * 2.016 / 18.015).abs() < 1e-12);
    assert!((totals.element_kg["Si"] - 14. * 28.085 / 60.083).abs() < 1e-12);
    assert!(
        (totals.element_kg.values().sum::<f64>() + totals.unresolved_element_kg - 22.).abs()
            < 1e-12
    );
    assert_eq!(totals.material_kg.len(), 11);
}
#[test]
fn heat_applied_per_mass_uses_distinct_specific_heats() {
    let mut v = VolumetricSparse::new(1.);
    v.set_gravity(Vec3::ZERO);
    for (i, t) in [(3, 1150.), (4, 20.)] {
        v.apply_edit(&Edit::AddMatter {
            material: Handle::new(i, 1),
            region: region(i),
            mass_kg: 1.,
            phase: None,
            temp_c: Some(t),
        })
        .unwrap();
    }
    let e0 = v.matter_totals().sensible_j;
    v.apply_edit(&Edit::Heat {
        region: Aabb::new(region(3).min, region(4).max),
        watts: 24000.,
    })
    .unwrap();
    v.step(0.1).unwrap();
    assert!((v.matter_totals().sensible_j - e0 - 2400.).abs() < 1e-8);
    assert!((v.particles()[0].temp_c - 1151.).abs() < 1e-9);
    assert!((v.particles()[1].temp_c - 20. - 1200. / 4186.).abs() < 1e-9);
}
#[test]
fn deform_melt_resume_and_refreeze_by_energy() {
    let mut v = VolumetricSparse::new(1.);
    v.set_gravity(Vec3::ZERO);
    let r = Aabb::new(Vec3::ZERO, Vec3::new(2., 1., 1.));
    v.set_phase_response(
        Handle::new(5, 1),
        matterbaby::PhaseResponse::Equilibrium,
        100000.,
    )
    .unwrap();
    let dt = 0.001;
    v.apply_edit(&Edit::AddMatter {
        region: r,
        material: Handle::new(5, 1),
        mass_kg: 600.,
        phase: None,
        temp_c: Some(-1.),
    })
    .unwrap();
    v.apply_edit(&Edit::ForceField {
        region: region(0),
        accel: Vec3::new(100., 0., 0.),
    })
    .unwrap();
    v.step(dt).unwrap();
    assert!(v.particles()[0].f[0][0] < 1.);
    let heat = |w: &mut VolumetricSparse, j_per_kg: f64| {
        let before = w.matter_totals();
        w.apply_edit(&Edit::Heat {
            region: r,
            watts: j_per_kg * 600. / dt,
        })
        .unwrap();
        assert!(w.step(dt).unwrap());
        let t = w.matter_totals();
        // F11 closure repair: snow now carries elastic moduli, so
        // the deform step stores elastic energy and it exchanges
        // with kinetic during the heat step (~0.03 J here against
        // ~1e8 J transferred). The thermal books are the three-term
        // sum sensible + latent + elastic; the tolerance admits the
        // untracked kinetic exchange/dissipation while staying
        // ~1e-9 relative to the heat supplied.
        assert!(
            (t.sensible_j + t.latent_j + t.elastic_j
                - before.sensible_j
                - before.latent_j
                - before.elastic_j
                - 600. * j_per_kg)
                .abs()
                < 0.1
        );
        assert_eq!(t.constituent_kg["H2O"], 600.);
        assert!((t.momentum.x - before.momentum.x).abs() < 1e-8);
    };
    heat(&mut v, 2093. + 166750.);
    assert!(v.particles().iter().all(|p| p.liq == 0.5 && p.temp_c == 0.));
    let mut b = VolumetricSparse::new(2.);
    b.restore(&v.snapshot_blob()).unwrap();
    for w in [&mut v, &mut b] {
        heat(w, 166750. + 4186.);
        for p in w.particles() {
            // Temp is 1 C plus the thermalized elastic energy of
            // the original deformation (F6/F11): ~0.03 J over
            // 600 kg is ~1.3e-8 C — real energy arriving as heat,
            // so exact equality no longer applies. liq stays exact
            // (clamped at the phase boundary).
            assert!(
                (p.temp_c - 1.).abs() < 1e-6 && p.liq == 1.,
                "melted state: temp {} liq {}",
                p.temp_c,
                p.liq
            );
            assert_eq!(p.f, [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
            assert_eq!(p.fp, p.f);
            assert_eq!(w.point_query(p.pos).unwrap().frozen_frac, Some(0.));
        }
        heat(w, -4186. - 333500. - 2093.);
        // Same 1.3e-8 C elastic residue carries through the
        // refreeze leg; liq is exact, temp within 1e-6.
        assert!(
            w.particles()
                .iter()
                .all(|p| p.liq == 0. && (p.temp_c + 1.).abs() < 1e-6),
            "refrozen state"
        );
    }
    assert_eq!(b.snapshot_blob(), v.snapshot_blob());
}

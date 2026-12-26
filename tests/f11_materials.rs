//! F11 gate (data half): every solid Earth-preset material now
//! carries BOTH elastic moduli and a yield fact, so the production
//! return-mapping path can engage for matter a user can spawn.
//! Before this, moduli and yield lived on disjoint materials and
//! the path ran for nothing in the preset. Values are sourced per
//! fact (see materials.rs: FHWA, Mellor 1975, Hoek-Diederichs
//! 2006, soft-clay correlation, Drucker-Prager conversion) with
//! basis labels distinguishing Derived from Assumed. The
//! engagement half — preset snow/sand accumulating pbar through
//! step_mpm — is the in-crate gate f11_engagement_gate in
//! src/backends/volumetric.rs.

use matterbaby::materials::{earth_db, elastic_for_index, yield_for_index};

#[test]
fn f11_every_solid_preset_material_has_moduli_and_yield() {
    let db = earth_db();
    for wire in [0u32, 1, 2, 5, 6, 7, 8, 9] {
        assert!(
            elastic_for_index(&db, wire).is_some(),
            "wire {wire} must carry young_modulus + poisson_ratio + density"
        );
        assert!(
            yield_for_index(&db, wire).is_some_and(|y| y > 0.0),
            "wire {wire} must carry a positive yield_stress"
        );
    }
    // Liquids stay non-elastic: lava (3) and water (4) get no
    // moduli — the return mapping is a solid law.
    for wire in [3u32, 4] {
        assert!(
            elastic_for_index(&db, wire).is_none(),
            "wire {wire} is a liquid and must not gain elastic moduli"
        );
    }
}

#[test]
fn f11_yield_ordering_is_physical() {
    // Snow (50 Pa) < mud (200 Pa) < sand (~2e4 Pa, Drucker-Prager
    // at 1 m overburden) < rubble (5e6) < intact rock (1e7): the
    // preset's soft-to-hard ordering stays physical.
    let db = earth_db();
    let y = |w: u32| yield_for_index(&db, w).unwrap();
    assert!(y(5) < y(2) && y(2) < y(1) && y(1) < y(0) && y(0) < y(6));
    assert!(y(6) > y(7) && y(7) > y(8) && y(8) > y(9), "rock degradation ordering");
}

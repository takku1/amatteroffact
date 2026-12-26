//! F8 gate: elemental records must not claim CIAAW provenance for
//! isotope mass numbers. Elements without a standard atomic weight
//! (Tc, Pm, Po..Og except Th/Pa/U) are labeled as mass-number
//! records; the rest cite CIAAW 2021 abridged values.
use matterbaby::materials::science_elements;

fn fact(symbol: &str) -> (f64, String) {
    let db = science_elements();
    let def = db.defs.iter().find(|d| d.name == symbol).unwrap();
    let f = def.facts.iter().find(|f| f.name == "atomic_mass").unwrap();
    (f.value, f.source.clone().unwrap())
}

#[test]
fn f8_provenance_labels_are_honest() {
    let (fe, src) = fact("Fe");
    assert_eq!(fe, 55.845);
    assert!(src.contains("CIAAW"), "Fe source: {src}");
    for sym in ["Tc", "Pm", "Po", "Og", "Pu"] {
        let (_, src) = fact(sym);
        assert!(
            src.contains("mass number") && !src.contains("CIAAW 2021 abridged"),
            "{sym} must be labeled a mass number, got: {src}"
        );
    }
    // Th, Pa, U have real CIAAW weights and now carry them.
    for (sym, want) in [("Th", 232.04), ("Pa", 231.04), ("U", 238.03), ("Bi", 208.98)] {
        let (v, src) = fact(sym);
        assert_eq!(v, want, "{sym} value");
        assert!(src.contains("CIAAW"), "{sym} source: {src}");
    }
    // Exactly 34 mass-number records in the 118-element table.
    let db = science_elements();
    let n = db
        .defs
        .iter()
        .filter(|d| {
            d.facts
                .iter()
                .any(|f| f.name == "atomic_mass" && f.source.as_deref().is_some_and(|s| s.contains("mass number")))
        })
        .count();
    assert_eq!(n, 34, "mass-number record count");
}

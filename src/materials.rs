//! Composition-aware material science, per-property models.
//!
//! Composition alone never determines behavior (diamond vs graphite).
//! Identity spans: composition, bonding/structure, microstructure,
//! phase fractions, thermodynamic state, measured/validated parameters.

use crate::foundation::Error;
use crate::foundation::Result;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Basis {
    Measured,
    Derived,
    Assumed,
    Predictive,
}

#[derive(Debug, Clone)]
pub struct Fact {
    pub name: String,
    pub value: f64,
    pub unit: String,
    pub basis: Basis,
    pub source: Option<String>,
    pub uncertainty: Option<f64>,
    pub valid: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PhaseFrac {
    pub solid: f64, // crystalline+amorphous share
    pub liquid: f64,
    pub gas: f64, // present in model, supported later
}

#[derive(Debug, Clone, Default)]
pub struct Composition {
    /// Mass fractions keyed by element/compound id ("C", "SiO2", ...).
    pub mass_frac: HashMap<String, f64>,
    pub stoichiometry: Option<String>,
    pub crystal: Option<String>, // "diamond", "graphite", "hcp", ...
    pub bonding: Option<String>, // "covalent", "ionic", "metallic", ...
    pub microstructure: Option<String>, // grain size/orientation/porosity note
    pub porosity: Option<f64>,
    pub phase: PhaseFrac,
    pub processing: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MaterialDef {
    /// Stable external identity and its fixed numeric wire alias. Neither is a vector offset.
    pub id: String,
    pub wire_id: u32,
    pub reference_c: f64,
    pub incompressible_melt: bool,
    pub name: String,
    pub acts_as: String, // family: grains|paste|melt|water|snow|rock 1..4
    pub arrangement_index: Option<usize>,
    pub composition: Composition,
    pub facts: Vec<Fact>,
    pub db_version: String,
}

impl MaterialDef {
    pub fn fact(&self, name: &str) -> Option<&Fact> {
        self.facts.iter().find(|f| f.name == name)
    }
    pub fn value(&self, name: &str) -> Option<f64> {
        self.fact(name).map(|f| f.value)
    }
}

/// Per-property combination, not one universal law.
pub trait PropertyModel: Send + Sync {
    fn name(&self) -> &'static str;
    fn valid_range(&self) -> Option<String> {
        None
    }
    fn validity_error(&self) -> Result<()> {
        Ok(())
    }
}

pub struct Additive {
    pub property: String,
}
impl Additive {
    /// Mass, element inventories: sum by fraction.
    pub fn combine(frac: &[f64], val: &[f64]) -> f64 {
        frac.iter().zip(val).map(|(f, v)| f * v).sum()
    }
}
impl PropertyModel for Additive {
    fn name(&self) -> &'static str {
        "additive"
    }
}

pub struct VolumeMixture;
impl VolumeMixture {
    pub fn density(frac_mass: &[f64], rho: &[f64]) -> f64 {
        let s: f64 = frac_mass
            .iter()
            .zip(rho)
            .map(|(w, r)| w / r.max(1e-9))
            .sum();
        1.0 / s.max(1e-12)
    }
}
impl PropertyModel for VolumeMixture {
    fn name(&self) -> &'static str {
        "volume-mixture"
    }
}

pub struct Homogenization;
impl Homogenization {
    pub fn voigt(frac: &[f64], m: &[f64]) -> f64 {
        m.iter().zip(frac).map(|(x, f)| x * f).sum()
    }
    pub fn reuss(frac: &[f64], m: &[f64]) -> f64 {
        let s: f64 = frac.iter().zip(m).map(|(f, x)| f / x.max(1e-9)).sum();
        1.0 / s.max(1e-12)
    }
    pub fn hill(frac: &[f64], m: &[f64]) -> f64 {
        0.5 * (Self::voigt(frac, m) + Self::reuss(frac, m))
    }
}
impl PropertyModel for Homogenization {
    fn name(&self) -> &'static str {
        "homogenization"
    }
}

pub struct InterfaceFriction;
impl InterfaceFriction {
    /// Coulomb-like: effective mu for pair, never a bulk average.
    pub fn pair(mu_a: f64, mu_b: f64) -> f64 {
        (mu_a * mu_b).sqrt()
    }
}
impl PropertyModel for InterfaceFriction {
    fn name(&self) -> &'static str {
        "interface-friction"
    }
}

pub struct PhaseEquilibrium;
impl PhaseEquilibrium {
    pub fn refuse_universal_mean() -> Result<()> {
        Err(Error::Unsupported(
            "no universal combine for phase behavior; use phase-equilibrium data".into(),
        ))
    }
}
impl PropertyModel for PhaseEquilibrium {
    fn name(&self) -> &'static str {
        "phase-equilibrium"
    }
}

pub type Err<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Default)]
pub struct Arrangement {
    pub bottom_to_top: Vec<String>,
    pub rock_breaks_into: String,
}
#[derive(Debug, Clone, Default)]
pub struct MaterialDb {
    pub version: String,
    pub arrangement: Arrangement,
    pub defs: Vec<MaterialDef>,
    /// Constituent identifier to elemental mass fractions.
    pub formulae: HashMap<String, Vec<(String, f64)>>,
}
impl MaterialDb {
    pub fn new(version: &str) -> Self {
        Self {
            version: version.to_string(),
            arrangement: Arrangement::default(),
            defs: vec![],
            formulae: HashMap::new(),
        }
    }
    pub fn register(&mut self, def: MaterialDef) -> Result<()> {
        if def.id.is_empty()
            || self
                .defs
                .iter()
                .any(|d| d.id == def.id || d.wire_id == def.wire_id)
        {
            return Err(Error::Unsupported(
                "duplicate or empty material identity".into(),
            ));
        }
        self.defs.push(def);
        Ok(())
    }
    pub fn resolve(&self, wire: u32) -> Option<&MaterialDef> {
        self.defs.iter().find(|d| d.wire_id == wire)
    }
    pub fn handle(&self, id: &str) -> Option<crate::foundation::Handle> {
        self.defs
            .iter()
            .find(|d| d.id == id)
            .map(|d| crate::foundation::Handle::new(d.wire_id, 1))
    }
}

// ---- Legacy constants, preserved from earth.toml (verbatim structure) ----
pub const ARRANGEMENT_BOTTOM_TO_TOP: &[&str] = &["rubble", "sand", "mud", "lava", "water", "snow"];

/// Yield stress (Pa) for a material handle index; None if DB has no yield fact (elastic-only).
pub fn yield_for_index(db: &MaterialDb, index: u32) -> Option<f64> {
    if let Some(def) = db.resolve(index) {
        if let Some(s) = def.value("yield_stress") {
            return Some(s);
        }
    }
    None
}

/// A missing friction measurement is not a material property.
pub fn friction_for_index(db: &MaterialDb, index: u32) -> Option<f64> {
    db.resolve(index)?.value("friction")
}

pub fn earth_db() -> MaterialDb {
    fn f(n: &str, v: f64, u: &str) -> Fact {
        Fact {
            name: n.to_string(),
            value: v,
            unit: u.to_string(),
            basis: Basis::Assumed,
            source: Some("earth.toml (legacy)".into()),
            uncertainty: None,
            valid: None,
        }
    }
    fn comp(
        chemistry: &[(&str, f64)],
        crystal: &str,
        bonding: &str,
        micro: &str,
        porosity: Option<f64>,
        phase: PhaseFrac,
    ) -> Composition {
        let mut c = Composition::default();
        for (k, w) in chemistry {
            c.mass_frac.insert(k.to_string(), *w);
        }
        c.crystal = Some(crystal.into());
        c.bonding = Some(bonding.into());
        c.microstructure = Some(micro.into());
        c.porosity = porosity;
        c.phase = phase;
        c
    }
    fn ice_water_facts(mut facts: Vec<Fact>) -> Vec<Fact> {
        for (key, value, unit, source) in [
            (
                "melting_point",
                0.,
                "degC",
                "Pure water reference near 1 atm",
            ),
            (
                "melting_slope",
                -7.42e-8,
                "K/Pa",
                "Dynamics of Ice Sheets and Glaciers, pure ice pressure coefficient",
            ),
            (
                "latent_fusion",
                333500.,
                "J/kg",
                "Physics of Glaciers I, HS 2013, table of ice properties",
            ),
            (
                "solid_heat_capacity",
                2093.,
                "J/(kg K)",
                "Physics of Glaciers I, HS 2013, table of ice properties",
            ),
            (
                "heat_capacity",
                4186.,
                "J/(kg K)",
                "Legacy water reference, constant approximation",
            ),
        ] {
            let mut fact = f(key, value, unit);
            fact.source = Some(source.into());
            fact.valid = Some("Pure ice/water near melting, ambient pressure".into());
            facts.push(fact);
        }
        facts
    }
    fn loose_quartz(mut facts: Vec<Fact>) -> Vec<Fact> {
        for (name, value, unit, source, valid) in [
            (
                "heat_capacity",
                44.57 / 0.0600843,
                "J/(kg K)",
                "NIST SRD 69 quartz, 298 K",
                "Dry quartz near room temperature",
            ),
            (
                "young_modulus",
                200. * 47880.25898,
                "Pa",
                "FHWA NHI-14-007 Table 4.3a, midpoint 200 ksf",
                "Loose fine sand, small strain estimate",
            ),
            (
                "poisson_ratio",
                0.25,
                "1",
                "FHWA NHI-14-007 Table 4.3a",
                "Loose fine sand, small strain estimate",
            ),
        ] {
            let mut fact = f(name, value, unit);
            fact.source = Some(source.into());
            fact.valid = Some(valid.into());
            fact.basis = Basis::Derived;
            facts.push(fact);
        }
        facts
    }
    let mut db = MaterialDb::new("earth-reference-2");
    // CIAAW abridged atomic weights. Unspecified constituents remain unresolved.
    for (formula, parts) in [
        ("H2O", [("H", 2. * 1.0080), ("O", 15.999)]),
        ("SiO2", [("Si", 28.085), ("O", 2. * 15.999)]),
    ] {
        let molar_mass: f64 = parts.iter().map(|(_, mass)| mass).sum();
        db.formulae.insert(
            formula.into(),
            parts
                .into_iter()
                .map(|(e, m)| (e.into(), m / molar_mass))
                .collect(),
        );
    }
    db.arrangement = Arrangement {
        bottom_to_top: ARRANGEMENT_BOTTOM_TO_TOP
            .iter()
            .map(|s| s.to_string())
            .collect(),
        rock_breaks_into: "rubble".into(),
    };
    let mk = |id: &str,
              wire_id: u32,
              reference_c: f64,
              incompressible_melt: bool,
              name: &str,
              acts: &str,
              idx: Option<usize>,
              c: Composition,
              facts: Vec<Fact>| MaterialDef {
        id: id.into(),
        wire_id,
        reference_c,
        incompressible_melt,
        name: name.into(),
        acts_as: acts.into(),
        arrangement_index: idx,
        composition: c,
        facts,
        db_version: "earth-reference-2".into(),
    };
    db.register(mk(
        "silicate.rubble",
        0,
        20.,
        false,
        "rubble",
        "grains",
        Some(0),
        comp(
            &[("SiO2", 1.0)],
            "polycrystalline",
            "ionic",
            "angular rubble, cemented",
            Some(0.4),
            PhaseFrac {
                solid: 1.0,
                liquid: 0.0,
                gas: 0.0,
            },
        ),
        vec![
            f("density", 1800.0, "kg/m3"),
            f("friction", 0.7, ""),
            f("porosity", 0.4, ""),
            f("seepage", 1e-2, "m/s"),
            f("cement_strength", 5e6, "Pa"),
            f("breaking_slip", 0.05, "m"),
        ],
    ))
    .expect("unique built-in material");
    db.register(mk(
        "quartz.loose-fine",
        1,
        20.,
        false,
        "sand",
        "grains",
        Some(1),
        comp(
            &[("SiO2", 1.0)],
            "quartz",
            "covalent",
            "rounded grains",
            Some(0.4),
            PhaseFrac {
                solid: 1.0,
                liquid: 0.0,
                gas: 0.0,
            },
        ),
        loose_quartz(vec![
            f("density", 1600.0, "kg/m3"),
            f("friction", 0.6, ""),
            f("porosity", 0.4, ""),
            f("seepage", 1e-3, "m/s"),
            f("lift_stress", 0.8, "Pa"),
            f("settling_speed", 0.1, "m/s"),
            f("cement_strength", 5e6, "Pa"),
            f("breaking_slip", 0.05, "m"),
        ]),
    ))
    .expect("unique built-in material");
    db.register(mk(
        "clay.suspension",
        2,
        20.,
        false,
        "mud",
        "paste",
        Some(2),
        comp(
            &[("clay", 1.0), ("SiO2", 0.0)],
            "amorphous",
            "mixed",
            "flocculated suspension",
            None,
            PhaseFrac {
                solid: 0.6,
                liquid: 0.4,
                gas: 0.0,
            },
        ),
        vec![
            f("density", 1800.0, "kg/m3"),
            f("yield_stress", 200.0, "Pa"),
            f("viscosity", 50.0, "Pa s"),
            f("bond_strength", 400.0, "Pa"),
            f("breaking_slip", 0.2, "m"),
            f("healing", 2e-3, "1/s"),
        ],
    ))
    .expect("unique built-in material");
    db.register(mk(
        "silicate.melt",
        3,
        1150.,
        true,
        "lava",
        "melt",
        Some(3),
        comp(
            &[("SiO2", 1.0)],
            "amorphous",
            "ionic",
            "molten silicate",
            None,
            PhaseFrac {
                solid: 0.0,
                liquid: 1.0,
                gas: 0.0,
            },
        ),
        vec![
            f("density", 2700.0, "kg/m3"),
            f("yield_stress", 20.0, "Pa"),
            f("viscosity", 100.0, "Pa s"),
            f("viscosity_at", 1150.0, "C"),
            f("stiffening", 0.046, "1/C"),
            f("emissivity", 0.6, ""),
            f("heat_capacity", 1200.0, "J/(kg C)"),
            f("solid_below", 1000.0, "C"),
        ],
    ))
    .expect("unique built-in material");
    db.register(mk(
        "h2o.bulk",
        4,
        20.,
        true,
        "water",
        "water",
        Some(4),
        comp(
            &[("H2O", 1.0)],
            "liquid",
            "hydrogen-bonded",
            "pure liquid",
            None,
            PhaseFrac {
                solid: 0.0,
                liquid: 1.0,
                gas: 0.0,
            },
        ),
        ice_water_facts(vec![
            f("density", 1000.0, "kg/m3"),
            f("manning", 0.03, "s/m^(1/3)"),
            f("bond_strength", 1e5, "Pa"),
            f("ice_friction", 0.05, ""),
            f("slush_locks_at", 0.4, ""),
        ]),
    ))
    .expect("unique built-in material");
    db.register(mk(
        "h2o.sintered",
        5,
        0.,
        true,
        "snow",
        "snow",
        Some(5),
        comp(
            &[("H2O", 1.0)],
            "ice-Ih",
            "hydrogen-bonded",
            "sintered dendritic",
            None,
            PhaseFrac {
                solid: 1.0,
                liquid: 0.0,
                gas: 0.0,
            },
        ),
        ice_water_facts(vec![
            f("density", 300.0, "kg/m3"),
            f("friction", 0.45, ""),
            f("yield_stress", 50.0, "Pa"),
            f("bond_strength", 1000.0, "Pa"),
            f("breaking_slip", 0.01, "m"),
            f("healing", 1e-4, "1/s"),
        ]),
    ))
    .expect("unique built-in material");
    db.register(mk(
        "silicate.intact",
        6,
        20.,
        false,
        "rock",
        "rock 1",
        None,
        comp(
            &[("SiO2", 1.0)],
            "polycrystalline",
            "ionic",
            "intact rock",
            None,
            PhaseFrac {
                solid: 1.0,
                liquid: 0.0,
                gas: 0.0,
            },
        ),
        vec![f("strength", 1e7, "Pa")],
    ))
    .expect("unique built-in material");
    db.register(mk(
        "silicate.weathered",
        7,
        20.,
        false,
        "rock, second kind",
        "rock 2",
        None,
        comp(
            &[("SiO2", 1.0)],
            "polycrystalline",
            "ionic",
            "weathered rock",
            None,
            PhaseFrac {
                solid: 1.0,
                liquid: 0.0,
                gas: 0.0,
            },
        ),
        vec![f("strength", 3e5, "Pa")],
    ))
    .expect("unique built-in material");
    db.register(mk(
        "silicate.fractured",
        8,
        20.,
        false,
        "rock, third kind",
        "rock 3",
        None,
        comp(
            &[("SiO2", 1.0)],
            "polycrystalline",
            "ionic",
            "fractured rock",
            None,
            PhaseFrac {
                solid: 1.0,
                liquid: 0.0,
                gas: 0.0,
            },
        ),
        vec![f("strength", 5e4, "Pa")],
    ))
    .expect("unique built-in material");
    db.register(mk(
        "silicate.weak",
        9,
        20.,
        false,
        "rock, fourth kind",
        "rock 4",
        None,
        comp(
            &[("SiO2", 1.0)],
            "polycrystalline",
            "ionic",
            "weak rock",
            None,
            PhaseFrac {
                solid: 1.0,
                liquid: 0.0,
                gas: 0.0,
            },
        ),
        vec![f("strength", 4.6e3, "Pa")],
    ))
    .expect("unique built-in material");
    db
}

/// Stable wire aliases identify the built-in materials. Arrangement
/// metadata is optional and must not control access to intact rocks.
pub(crate) fn reference_db() -> &'static MaterialDb {
    static DB: std::sync::OnceLock<MaterialDb> = std::sync::OnceLock::new();
    DB.get_or_init(earth_db)
}

pub(crate) fn initial_fractions(index: u32) -> Result<(f64, f64)> {
    let d = reference_db()
        .resolve(index)
        .ok_or_else(|| Error::Unsupported("unknown material identity".into()))?;
    Ok((
        d.composition.phase.liquid,
        d.composition.porosity.unwrap_or(0.0),
    ))
}

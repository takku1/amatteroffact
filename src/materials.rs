//! Composition-aware material science, per-property models.
//!
//! Composition alone never determines behavior (diamond vs graphite).
//! Identity spans: composition, bonding/structure, microstructure,
//! phase fractions, thermodynamic state, measured/validated parameters.

use crate::foundation::Result;
use crate::foundation::Error;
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
    pub solid: f64,  // crystalline+amorphous share
    pub liquid: f64,
    pub gas: f64,    // present in model, supported later
}

#[derive(Debug, Clone, Default)]
pub struct Composition {
    /// Mass fractions keyed by element/compound id ("C", "SiO2", ...).
    pub mass_frac: HashMap<String, f64>,
    pub stoichiometry: Option<String>,
    pub crystal: Option<String>,      // "diamond", "graphite", "hcp", ...
    pub bonding: Option<String>,      // "covalent", "ionic", "metallic", ...
    pub microstructure: Option<String>, // grain size/orientation/porosity note
    pub porosity: Option<f64>,
    pub phase: PhaseFrac,
    pub processing: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MaterialDef {
    pub name: String,
    pub acts_as: String, // family: grains|paste|melt|water|snow|rock 1..4
    pub arrangement_index: Option<usize>,
    pub composition: Composition,
    pub facts: Vec<Fact>,
    pub db_version: String,
}

impl MaterialDef {
    pub fn fact(&self, name: &str) -> Option<&Fact> { self.facts.iter().find(|f| f.name == name) }
    pub fn value(&self, name: &str) -> Option<f64> { self.fact(name).map(|f| f.value) }
}

/// Per-property combination, not one universal law.
pub trait PropertyModel: Send + Sync {
    fn name(&self) -> &'static str;
    fn valid_range(&self) -> Option<String> { None }
    fn validity_error(&self) -> Result<()> { Ok(()) }
}

pub struct Additive { pub property: String }
impl Additive {
    /// Mass, element inventories: sum by fraction.
    pub fn combine(frac: &[f64], val: &[f64]) -> f64 { frac.iter().zip(val).map(|(f, v)| f * v).sum() }
}
impl PropertyModel for Additive { fn name(&self) -> &'static str { "additive" } }

pub struct VolumeMixture;
impl VolumeMixture {
    pub fn density(frac_mass: &[f64], rho: &[f64]) -> f64 {
        let s: f64 = frac_mass.iter().zip(rho).map(|(w, r)| w / r.max(1e-9)).sum();
        1.0 / s.max(1e-12)
    }
}
impl PropertyModel for VolumeMixture { fn name(&self) -> &'static str { "volume-mixture" } }

pub struct Homogenization;
impl Homogenization {
    pub fn voigt(frac: &[f64], m: &[f64]) -> f64 { m.iter().zip(frac).map(|(x, f)| x * f).sum() }
    pub fn reuss(frac: &[f64], m: &[f64]) -> f64 { let s: f64 = frac.iter().zip(m).map(|(f, x)| f / x.max(1e-9)).sum(); 1.0 / s.max(1e-12) }
    pub fn hill(frac: &[f64], m: &[f64]) -> f64 { 0.5 * (Self::voigt(frac, m) + Self::reuss(frac, m)) }
}
impl PropertyModel for Homogenization { fn name(&self) -> &'static str { "homogenization" } }

pub struct InterfaceFriction;
impl InterfaceFriction {
    /// Coulomb-like: effective mu for pair, never a bulk average.
    pub fn pair(mu_a: f64, mu_b: f64) -> f64 { (mu_a * mu_b).sqrt() }
}
impl PropertyModel for InterfaceFriction { fn name(&self) -> &'static str { "interface-friction" } }

pub struct PhaseEquilibrium;
impl PhaseEquilibrium {
    pub fn refuse_universal_mean() -> Result<()> { Err(Error::Unsupported("no universal combine for phase behavior; use phase-equilibrium data".into())) }
}
impl PropertyModel for PhaseEquilibrium { fn name(&self) -> &'static str { "phase-equilibrium" } }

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
}
impl MaterialDb {
    pub fn new(version: &str) -> Self { Self { version: version.to_string(), arrangement: Arrangement::default(), defs: vec![] } }
    pub fn register(&mut self, def: MaterialDef) { self.defs.push(def); }
}

// ---- Legacy constants, preserved from earth.toml (verbatim structure) ----
pub const ARRANGEMENT_BOTTOM_TO_TOP: &[&str] = &["rubble", "sand", "mud", "lava", "water", "snow"];

/// Yield stress (Pa) for a material handle index; None if DB has no yield fact (elastic-only).
pub fn yield_for_index(db: &MaterialDb, index: u32) -> Option<f64> {
    if let Some(def) = db.defs.get(index as usize) {
        if let Some(s) = def.value("yield_stress") { return Some(s); }
    }
    None
}

/// Friction for a material handle index via registration order; absent falls back to DB mean fact.
pub fn friction_for_index(db: &MaterialDb, index: u32) -> f64 {
    if let Some(def) = db.defs.get(index as usize) {
        if let Some(mu) = def.value("friction") { return mu; }
        if let Some(mu) = def.value("ice_friction") { return mu; }
    }
    let vals: Vec<f64> = db.defs.iter().filter_map(|d| d.value("friction")).collect();
    vals.iter().sum::<f64>() / (vals.len().max(1) as f64)
}

pub fn earth_db() -> MaterialDb {
    fn f(n: &str, v: f64, u: &str) -> Fact {
        Fact { name: n.to_string(), value: v, unit: u.to_string(), basis: Basis::Assumed, source: Some("earth.toml (legacy)".into()), uncertainty: None, valid: None }
    }
    fn comp(chemistry: &[(&str, f64)], crystal: &str, bonding: &str, micro: &str, porosity: Option<f64>, phase: PhaseFrac) -> Composition {
        let mut c = Composition::default();
        for (k, w) in chemistry { c.mass_frac.insert(k.to_string(), *w); }
        c.crystal = Some(crystal.into()); c.bonding = Some(bonding.into()); c.microstructure = Some(micro.into());
        c.porosity = porosity; c.phase = phase;
        c
    }
    fn ice_water_facts(mut facts:Vec<Fact>)->Vec<Fact> {
        for (key,value,unit,source) in [
            ("melting_point",0.,"degC","Pure water reference near 1 atm"),
            ("latent_fusion",333500.,"J/kg","Physics of Glaciers I, HS 2013, table of ice properties"),
            ("solid_heat_capacity",2093.,"J/(kg K)","Physics of Glaciers I, HS 2013, table of ice properties"),
            ("heat_capacity",4186.,"J/(kg K)","Legacy water reference, constant approximation"),
        ]{
            let mut fact=f(key,value,unit);
            fact.source=Some(source.into());
            fact.valid=Some("Pure ice/water near melting, ambient pressure".into());
            facts.push(fact);
        }
        facts
    }
    let mut db = MaterialDb::new("earth.toml-2026-12-24+fusion1");
    db.arrangement = Arrangement { bottom_to_top: ARRANGEMENT_BOTTOM_TO_TOP.iter().map(|s| s.to_string()).collect(), rock_breaks_into: "rubble".into() };
    let mk = |name: &str, acts: &str, idx: Option<usize>, c: Composition, facts: Vec<Fact>| MaterialDef { name: name.into(), acts_as: acts.into(), arrangement_index: idx, composition: c, facts, db_version: "earth.toml-2026-12-24+fusion1".into() };
    db.register(mk("rubble", "grains", Some(0), comp(&[("SiO2", 1.0)], "polycrystalline", "ionic", "angular rubble, cemented", Some(0.4), PhaseFrac { solid: 1.0, liquid: 0.0, gas: 0.0 }), vec![f("density", 1800.0, "kg/m3"), f("friction", 0.7, ""), f("porosity", 0.4, ""), f("seepage", 1e-2, "m/s"), f("cement_strength", 5e6, "Pa"), f("breaking_slip", 0.05, "m")]));
    db.register(mk("sand", "grains", Some(1), comp(&[("SiO2", 1.0)], "quartz", "covalent", "rounded grains", Some(0.4), PhaseFrac { solid: 1.0, liquid: 0.0, gas: 0.0 }), vec![f("density", 1600.0, "kg/m3"), f("friction", 0.6, ""), f("porosity", 0.4, ""), f("seepage", 1e-3, "m/s"), f("lift_stress", 0.8, "Pa"), f("settling_speed", 0.1, "m/s"), f("cement_strength", 5e6, "Pa"), f("breaking_slip", 0.05, "m")]));
    db.register(mk("mud", "paste", Some(2), comp(&[("clay", 1.0), ("SiO2", 0.0)], "amorphous", "mixed", "flocculated suspension", None, PhaseFrac { solid: 0.6, liquid: 0.4, gas: 0.0 }), vec![f("density", 1800.0, "kg/m3"), f("yield_stress", 200.0, "Pa"), f("viscosity", 50.0, "Pa s"), f("bond_strength", 400.0, "Pa"), f("breaking_slip", 0.2, "m"), f("healing", 2e-3, "1/s")]));
    db.register(mk("lava", "melt", Some(3), comp(&[("SiO2", 1.0)], "amorphous", "ionic", "molten silicate", None, PhaseFrac { solid: 0.0, liquid: 1.0, gas: 0.0 }), vec![f("density", 2700.0, "kg/m3"), f("yield_stress", 20.0, "Pa"), f("viscosity", 100.0, "Pa s"), f("viscosity_at", 1150.0, "C"), f("stiffening", 0.046, "1/C"), f("emissivity", 0.6, ""), f("heat_capacity", 1200.0, "J/(kg C)"), f("solid_below", 1000.0, "C")]));
    db.register(mk("water", "water", Some(4), comp(&[("H2O", 1.0)], "liquid", "hydrogen-bonded", "pure liquid", None, PhaseFrac { solid: 0.0, liquid: 1.0, gas: 0.0 }), ice_water_facts(vec![f("density", 1000.0, "kg/m3"), f("manning", 0.03, "s/m^(1/3)"), f("bond_strength", 1e5, "Pa"), f("ice_friction", 0.05, ""), f("slush_locks_at", 0.4, "")])));
    db.register(mk("snow", "snow", Some(5), comp(&[("H2O", 1.0)], "ice-Ih", "hydrogen-bonded", "sintered dendritic", None, PhaseFrac { solid: 1.0, liquid: 0.0, gas: 0.0 }), ice_water_facts(vec![f("density", 300.0, "kg/m3"), f("friction", 0.45, ""), f("yield_stress", 50.0, "Pa"), f("bond_strength", 1000.0, "Pa"), f("breaking_slip", 0.01, "m"), f("healing", 1e-4, "1/s")])));
    db.register(mk("rock", "rock 1", None, comp(&[("SiO2", 1.0)], "polycrystalline", "ionic", "intact rock", None, PhaseFrac { solid: 1.0, liquid: 0.0, gas: 0.0 }), vec![f("strength", 1e7, "Pa")]));
    db.register(mk("rock, second kind", "rock 2", None, comp(&[("SiO2", 1.0)], "polycrystalline", "ionic", "weathered rock", None, PhaseFrac { solid: 1.0, liquid: 0.0, gas: 0.0 }), vec![f("strength", 3e5, "Pa")]));
    db.register(mk("rock, third kind", "rock 3", None, comp(&[("SiO2", 1.0)], "polycrystalline", "ionic", "fractured rock", None, PhaseFrac { solid: 1.0, liquid: 0.0, gas: 0.0 }), vec![f("strength", 5e4, "Pa")]));
    db.register(mk("rock, fourth kind", "rock 4", None, comp(&[("SiO2", 1.0)], "polycrystalline", "ionic", "weak rock", None, PhaseFrac { solid: 1.0, liquid: 0.0, gas: 0.0 }), vec![f("strength", 4.6e3, "Pa")]));
    db
}

/// Built-in registration order is the material handle index. Arrangement
/// metadata is optional and must not control access to intact rocks.
pub(crate) fn reference_db() -> &'static MaterialDb {
    static DB:std::sync::OnceLock<MaterialDb>=std::sync::OnceLock::new();
    DB.get_or_init(earth_db)
}

pub(crate) fn initial_fractions(index:u32)->(f64,f64){
    reference_db().defs.get(index as usize).map_or((1.0,0.0),|d|{
        (d.composition.phase.liquid,d.composition.porosity.unwrap_or(0.0))
    })
}

/// Constant pressure specific heat in J/(kg K). Water-reference fallback
/// remains an estimate for records without a measured heat capacity.
pub(crate) fn specific_heat(index:u32)->f64{
    reference_db().defs.get(index as usize).and_then(|d|d.value("heat_capacity")).unwrap_or(4186.0)
}

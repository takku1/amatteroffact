//! Materials as data. A definition says what a material *is*, in units, where each number comes from, and which family of
//! laws it follows. No name in it means anything to the engine. What the engine cannot do for a family is refused, never
//! quietly left out. See `materials/earth.toml` and `docs/current/14-programming-model.md`.

use crate::*;
use toml::Value;

/// The families of laws there are, in the order of the slots of a column. **Each family has one slot, and the slot is also
/// the place in the stack.** That is a limit of today's columns, not of the materials.
pub const FAMILIES: [&str; LAYERS] = ["coarse grains", "fine grains", "paste", "melt", "water", "snow"];
const ROCKS: [&str; 4] = ["rock 1", "rock 2", "rock 3", "rock 4"];

/// How a number came about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis { Measured, Derived, Assumed }
/// One number of a material, as its definition gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub name: &'static str,
    /// In the engine's unit, named by `unit`.
    pub value: f64, pub unit: &'static str,
    /// `Assumed` unless the definition says otherwise.
    pub basis: Basis,
    pub source: Option<String>,
    /// Give or take, in the same unit.
    pub uncertainty: Option<f64>,
    /// Under which conditions it holds, in words. Nothing checks this yet.
    pub valid: Option<String>,
}

/// Six loose materials and four rocks, ready for a world.
#[derive(Clone, Debug)]
pub struct Materials { pub(crate) names: [String; LAYERS + 4], facts: Vec<Vec<Fact>>, pub(crate) mats: [Material; LAYERS], pub(crate) rock_pa: [f32; 4], pub(crate) dissolve: [f32; 4] }

/// A number a definition may hold: name, unit, the families whose laws use it, those that must have it, least and greatest
/// value, and how it is kept.
struct Number { name: &'static str, unit: &'static str, families: &'static [usize], must: &'static [usize], least: f64, most: f64, put: fn(&mut Material, f64) }
const ALL: &[usize] = &[RUBBLE, SAND, MUD, LAVA, WATER, SNOW];
const GRAINS: &[usize] = &[RUBBLE, SAND];
const NONE: &[usize] = &[];
const NUMBERS: [Number; 20] = [
    Number { name: "density", unit: "kg/m3", families: ALL, must: ALL, least: 1.0, most: 3e4, put: |m, x| m.rho = x as f32 },
    Number { name: "friction", unit: "", families: ALL, must: NONE, least: 0.0, most: 5.0, put: |m, x| m.mu = x as f32 },
    Number { name: "yield_stress", unit: "Pa", families: ALL, must: NONE, least: 0.0, most: 1e9, put: |m, x| m.yield_pa = x as f32 },
    Number { name: "viscosity", unit: "Pa s", families: ALL, must: NONE, least: 0.0, most: 1e12, put: |m, x| m.eta = x as f32 },
    Number { name: "manning", unit: "s/m^(1/3)", families: ALL, must: NONE, least: 0.0, most: 1.0, put: |m, x| m.manning = x as f32 },
    Number { name: "porosity", unit: "", families: GRAINS, must: GRAINS, least: 0.0, most: 0.9, put: |m, x| m.set_pores(x) },
    Number { name: "seepage", unit: "m/s", families: GRAINS, must: NONE, least: 0.0, most: 1.0, put: |m, x| m.seep = x as f32 },
    Number { name: "lift_stress", unit: "Pa", families: &[SAND], must: NONE, least: 0.0, most: 1e6, put: |m, x| m.lift_pa = x as f32 },
    Number { name: "settling_speed", unit: "m/s", families: &[SAND], must: NONE, least: 0.0, most: 100.0, put: |m, x| m.fall = x as f32 },
    Number { name: "bond_strength", unit: "Pa", families: &[RUBBLE, SAND, MUD, WATER, SNOW], must: NONE, least: 0.0, most: 1e10, put: |m, x| m.bond_pa = x as f32 },
    Number { name: "breaking_slip", unit: "m", families: &[RUBBLE, SAND, MUD, SNOW], must: NONE, least: 1e-6, most: 100.0, put: |m, x| m.snap = x as f32 },
    Number { name: "healing", unit: "1/s", families: &[RUBBLE, SAND, MUD, SNOW], must: NONE, least: 0.0, most: 1e3, put: |m, x| m.heal = x as f32 },
    Number { name: "cement_strength", unit: "Pa", families: GRAINS, must: NONE, least: 0.0, most: 1e10, put: |m, x| m.cement_pa = x as f32 },
    Number { name: "stiffening", unit: "1/C", families: &[LAVA], must: &[LAVA], least: 0.0, most: 10.0, put: |m, x| m.stiffen = x as f32 },
    Number { name: "viscosity_at", unit: "C", families: &[LAVA], must: &[LAVA], least: -273.0, most: 5000.0, put: |m, x| m.at_c = x as f32 },
    Number { name: "emissivity", unit: "", families: &[LAVA], must: &[LAVA], least: 0.0, most: 1.0, put: |m, x| m.glow = x as f32 },
    Number { name: "heat_capacity", unit: "J/(kg C)", families: &[LAVA], must: &[LAVA], least: 1.0, most: 1e5, put: |m, x| m.heat = x as f32 },
    Number { name: "solid_below", unit: "C", families: &[LAVA], must: &[LAVA], least: -273.0, most: 5000.0, put: |m, x| m.solid_c = x as f32 },
    Number { name: "slush_locks_at", unit: "", families: &[WATER], must: &[WATER], least: 0.0, most: 0.99, put: |m, x| (m.lock, m.melt) = (x as f32, (1.0 - x) as f32) },
    Number { name: "ice_friction", unit: "", families: &[WATER], must: &[WATER], least: 0.0, most: 5.0, put: |m, x| m.slick = x as f32 },
];
/// The heat of melting, freezing and boiling is counted for these densities only, until each phase has its own heat curve.
const COUNTED: [(usize, f64); 3] = [(LAVA, 2700.0), (WATER, 1000.0), (SNOW, 300.0)];

/// How many of the engine's units one of these is, or `None` if it measures something else.
fn scale(from: &str, to: &str) -> Option<f64> {
    if from == to { return Some(1.0); }
    [("kPa", "Pa", 1e3), ("MPa", "Pa", 1e6), ("GPa", "Pa", 1e9), ("mPa s", "Pa s", 1e-3), ("g/cm3", "kg/m3", 1e3), ("t/m3", "kg/m3", 1e3), ("mm", "m", 1e-3), ("cm", "m", 1e-2), ("mm/s", "m/s", 1e-3), ("cm/s", "m/s", 1e-2), ("J/(kg K)", "J/(kg C)", 1.0), ("1/K", "1/C", 1.0), ("%", "", 1e-2)]
        .iter().find(|u| u.0 == from && u.1 == to).map(|u| u.2)
}
fn number(v: &Value) -> Option<f64> { v.as_float().or(v.as_integer().map(|i| i as f64)).filter(|x| x.is_finite()) }

/// Reads `key = 5.0` or `key = { value = 5.0, unit = "Pa", basis = "measured", source = "…", uncertainty = 1.0, valid = "…" }`.
fn fact(name: &'static str, unit: &'static str, v: &Value, source: Option<&str>) -> Result<Fact, String> {
    let mut f = Fact { name, value: 0.0, unit, basis: Basis::Assumed, source: source.map(str::to_string), uncertainty: None, valid: None };
    if let Some(x) = number(v) { f.value = x; return Ok(f); }
    let t = v.as_table().ok_or(format!("{name} is no number: {v:?}"))?;
    let text = |k: &str| t.get(k).map(|v| v.as_str().ok_or(format!("{k} of {name} must be text"))).transpose();
    if let Some(k) = t.keys().find(|k| !["value", "unit", "basis", "source", "uncertainty", "valid"].contains(&k.as_str())) { return Err(format!("{name} has an unknown entry {k}")); }
    let times = match text("unit")? { None => 1.0, Some(u) => scale(u, unit).ok_or(format!("{name} is counted in {unit:?}, which {u:?} cannot be turned into"))? };
    // Dividing by a whole number keeps 5 mm exactly what 0.005 m is.
    let turned = |x: f64| if times < 1.0 { x / (1.0 / times).round() } else { x * times };
    f.value = turned(t.get("value").and_then(number).ok_or(format!("{name} has no value that is a number"))?);
    if let Some(u) = t.get("uncertainty") { f.uncertainty = Some(turned(number(u).filter(|u| *u >= 0.0).ok_or(format!("uncertainty of {name} must be a number, 0 or more"))?)); }
    f.basis = match text("basis")? { None | Some("assumed") => Basis::Assumed, Some("measured") => Basis::Measured, Some("derived") => Basis::Derived, Some(b) => return Err(format!("basis of {name} is measured, derived or assumed, not {b:?}")) };
    if let Some(s) = text("source")? { f.source = Some(s.into()); }
    if f.basis == Basis::Measured && f.source.is_none() { return Err(format!("{name} is said to be measured, so it needs a source")); }
    f.valid = text("valid")?.map(str::to_string);
    Ok(f)
}

impl Materials {
    /// The materials the engine comes with.
    pub fn earth() -> Self { Self::read(include_str!("../materials/earth.toml")).unwrap_or_else(|e| panic!("materials/earth.toml: {}", e.join("; "))) }
    /// Reads definitions in TOML. Every fault is told, not only the first, unless the text is no TOML at all.
    pub fn read(text: &str) -> Result<Self, Vec<String>> {
        let all: toml::Table = text.parse().map_err(|e: toml::de::Error| vec![e.to_string()])?;
        let mut faults = vec![]; let mut names: [String; LAYERS + 4] = Default::default(); let mut facts = vec![vec![]; LAYERS + 4];
        let mut mats = [Material::zeroed(); LAYERS]; let (mut rock_pa, mut dissolve) = ([0.0; 4], [0.0; 4]);
        for (name, body) in &all {
            let Some(body) = body.as_table() else { faults.push(format!("{name} stands outside any material")); continue };
            let Some(family) = body.get("acts_as").and_then(Value::as_str) else { faults.push(format!("{name}: acts_as is missing")); continue };
            let Some(slot) = FAMILIES.iter().chain(&ROCKS).position(|f| *f == family) else { faults.push(format!("{name}: no family of laws is called {family:?}. There are {}, {}", FAMILIES.join(", "), ROCKS.join(", "))); continue };
            if !names[slot].is_empty() { faults.push(format!("{name}: a column has one place for {family}, and {} has it", names[slot])); continue; }
            names[slot] = name.clone(); let mut m = Material::zeroed(); let source = body.get("source");
            if source.is_some_and(|s| s.as_str().is_none()) { faults.push(format!("{name}: source must be text")); }
            for (key, value) in body.iter().filter(|(k, _)| *k != "acts_as" && *k != "source") {
                let known = if slot < LAYERS { NUMBERS.iter().find(|q| q.name == key && q.families.contains(&slot)).map(|q| (q.name, q.unit, q.least, q.most)) }
                    else { [("strength", "Pa", 1.0, 1e10), ("dissolving_speed", "m/s", 0.0, 1.0)].into_iter().find(|q| q.0 == key) };
                let Some((known, unit, least, most)) = known else { faults.push(format!("{name}: the engine has no use for {key} in {family}")); continue };
                let f = match fact(known, unit, value, source.and_then(Value::as_str)) { Ok(f) => f, Err(e) => { faults.push(format!("{name}: {e}")); continue } };
                if !(least..=most).contains(&f.value) { faults.push(format!("{name}: {key} is {} {unit}, allowed is {least} to {most}", f.value)); continue; }
                if slot >= LAYERS { if known == "strength" { rock_pa[slot - LAYERS] = f.value as f32 } else { dissolve[slot - LAYERS] = f.value as f32 } }
                else { (NUMBERS.iter().find(|q| q.name == known).unwrap().put)(&mut m, f.value); }
                facts[slot].push(f);
            }
            let has = |k: &str| body.contains_key(k);
            if slot >= LAYERS { if !has("strength") { faults.push(format!("{name}: strength is missing")); } continue; }
            for q in NUMBERS.iter().filter(|q| q.must.contains(&slot) && !has(q.name)) { faults.push(format!("{name}: {} is missing", q.name)); }
            if slot != WATER && m.bond_pa + m.cement_pa > 0.0 && !has("breaking_slip") { faults.push(format!("{name}: bonds or cement need a breaking_slip")); }
            if m.mu > 0.0 && m.eta > 0.0 { faults.push(format!("{name}: a layer with friction does not use its viscosity in this engine; give one of them")); }
            if GRAINS.contains(&slot) && m.rho.fract() != 0.0 { faults.push(format!("{name}: grains need a density in whole kg/m3, so that no weight is lost when they turn to rock")); }
            if let Some((_, d)) = COUNTED.iter().find(|c| c.0 == slot && has("density") && m.rho as f64 != c.1) { faults.push(format!("{name}: melting, freezing and boiling are counted for {d} kg/m3 only, for now")); }
            mats[slot] = m;
        }
        for (slot, family) in FAMILIES.iter().chain(&ROCKS).enumerate() { if names[slot].is_empty() { faults.push(format!("no material acts as {family}")); } }
        if faults.is_empty() { Ok(Materials { names, facts, mats, rock_pa, dissolve }) } else { Err(faults) }
    }
    /// The slot of a material in today's columns, by its name. `None` for rock and for names that are not there.
    pub fn slot(&self, name: &str) -> Option<usize> { self.names[..LAYERS].iter().position(|n| n == name) }
    /// Everything a definition says about a material, with where it comes from. What is not in it was not given, and is zero.
    pub fn facts(&self, name: &str) -> &[Fact] { self.names.iter().position(|n| n == name).map_or(&[], |i| &self.facts[i]) }
}

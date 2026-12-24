//! Materials as data. A definition says what a material *is*, in units, where each number comes from, and which family of
//! laws it follows. No name in it means anything to the engine. What the engine cannot do for a family is refused, never
//! quietly left out. See `materials/earth.toml` and `docs/current/14-programming-model.md`.

use crate::*;
use toml::Value;

/// The families of laws there are. Several materials may follow the same one.
pub const FAMILIES: [&str; 5] = ["grains", "paste", "melt", "water", "snow"];
const G: usize = 0; const P: usize = 1; const M: usize = 2; const W: usize = 3; const S: usize = 4;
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

/// Six loose materials in the order in which they lie, and four rocks, ready for a world.
#[derive(Clone, Debug)]
pub struct Materials { pub(crate) names: [String; LAYERS + 4], facts: Vec<Vec<Fact>>, pub(crate) mats: [Material; LAYERS], pub(crate) rock_pa: [f32; 4], pub(crate) dissolve: [f32; 4], pub(crate) roles: [u32; 4] }

/// A number a definition may hold: name, unit, the families whose laws use it, those that must have it, least and greatest
/// value, and how it is kept.
struct Number { name: &'static str, unit: &'static str, families: &'static [usize], must: &'static [usize], least: f64, most: f64, put: fn(&mut Material, f64) }
const ALL: &[usize] = &[G, P, M, W, S];
const GRAINS: &[usize] = &[G];
const NONE: &[usize] = &[];
const NUMBERS: [Number; 20] = [
    Number { name: "density", unit: "kg/m3", families: ALL, must: ALL, least: 1.0, most: 3e4, put: |m, x| m.rho = x as f32 },
    Number { name: "friction", unit: "", families: ALL, must: NONE, least: 0.0, most: 5.0, put: |m, x| m.mu = x as f32 },
    Number { name: "yield_stress", unit: "Pa", families: ALL, must: NONE, least: 0.0, most: 1e9, put: |m, x| m.yield_pa = x as f32 },
    Number { name: "viscosity", unit: "Pa s", families: ALL, must: NONE, least: 0.0, most: 1e12, put: |m, x| m.eta = x as f32 },
    Number { name: "manning", unit: "s/m^(1/3)", families: ALL, must: NONE, least: 0.0, most: 1.0, put: |m, x| m.manning = x as f32 },
    Number { name: "porosity", unit: "", families: GRAINS, must: GRAINS, least: 0.001, most: 0.9, put: |m, x| m.set_pores(x) },
    Number { name: "seepage", unit: "m/s", families: GRAINS, must: NONE, least: 0.0, most: 1.0, put: |m, x| m.seep = x as f32 },
    Number { name: "lift_stress", unit: "Pa", families: &[G], must: NONE, least: 0.0, most: 1e6, put: |m, x| m.lift_pa = x as f32 },
    Number { name: "settling_speed", unit: "m/s", families: &[G], must: NONE, least: 0.0, most: 100.0, put: |m, x| m.fall = x as f32 },
    Number { name: "bond_strength", unit: "Pa", families: &[G, P, W, S], must: NONE, least: 0.0, most: 1e10, put: |m, x| m.bond_pa = x as f32 },
    Number { name: "breaking_slip", unit: "m", families: &[G, P, S], must: NONE, least: 1e-6, most: 100.0, put: |m, x| m.snap = x as f32 },
    Number { name: "healing", unit: "1/s", families: &[G, P, S], must: NONE, least: 0.0, most: 1e3, put: |m, x| m.heal = x as f32 },
    Number { name: "cement_strength", unit: "Pa", families: GRAINS, must: NONE, least: 0.0, most: 1e10, put: |m, x| m.cement_pa = x as f32 },
    Number { name: "stiffening", unit: "1/C", families: &[M], must: &[M], least: 0.0, most: 10.0, put: |m, x| m.stiffen = x as f32 },
    Number { name: "viscosity_at", unit: "C", families: &[M], must: &[M], least: -273.0, most: 5000.0, put: |m, x| m.at_c = x as f32 },
    Number { name: "emissivity", unit: "", families: &[M], must: &[M], least: 0.0, most: 1.0, put: |m, x| m.glow = x as f32 },
    Number { name: "heat_capacity", unit: "J/(kg C)", families: &[M], must: &[M], least: 1.0, most: 1e5, put: |m, x| m.heat = x as f32 },
    Number { name: "solid_below", unit: "C", families: &[M], must: &[M], least: -273.0, most: 5000.0, put: |m, x| m.solid_c = x as f32 },
    Number { name: "slush_locks_at", unit: "", families: &[W], must: &[W], least: 0.0, most: 0.99, put: |m, x| (m.lock, m.melt) = (x as f32, (1.0 - x) as f32) },
    Number { name: "ice_friction", unit: "", families: &[W], must: &[W], least: 0.0, most: 5.0, put: |m, x| m.slick = x as f32 },
];
/// The heat of melting, freezing and boiling is counted for these densities only, until each phase has its own heat curve.
const COUNTED: [(usize, f64); 3] = [(M, 2700.0), (W, 1000.0), (S, 300.0)];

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
        let mut faults = vec![]; let mut rocks: [Option<(String, Vec<Fact>)>; 4] = Default::default(); let mut loose: Vec<(String, usize, Material, Vec<Fact>)> = vec![];
        let (mut rock_pa, mut dissolve) = ([0.0; 4], [0.0; 4]);
        for (name, body) in all.iter().filter(|(n, _)| *n != "arrangement") {
            let Some(body) = body.as_table() else { faults.push(format!("{name} stands outside any material")); continue };
            let Some(family) = body.get("acts_as").and_then(Value::as_str) else { faults.push(format!("{name}: acts_as is missing")); continue };
            let Some(acts) = FAMILIES.iter().chain(&ROCKS).position(|f| *f == family) else { faults.push(format!("{name}: no family of laws is called {family:?}. There are {}, {}", FAMILIES.join(", "), ROCKS.join(", "))); continue };
            let rock = acts.checked_sub(FAMILIES.len());
            if let Some((other, _)) = rock.and_then(|r| rocks[r].as_ref()) { faults.push(format!("{name}: there is one {family}, and {other} is it")); continue; }
            let mut m = Material::zeroed(); let mut facts = vec![]; let source = body.get("source");
            if source.is_some_and(|s| s.as_str().is_none()) { faults.push(format!("{name}: source must be text")); }
            for (key, value) in body.iter().filter(|(k, _)| *k != "acts_as" && *k != "source") {
                let known = if rock.is_none() { NUMBERS.iter().find(|q| q.name == key && q.families.contains(&acts)).map(|q| (q.name, q.unit, q.least, q.most)) }
                    else { [("strength", "Pa", 1.0, 1e10), ("dissolving_speed", "m/s", 0.0, 1.0)].into_iter().find(|q| q.0 == key) };
                let Some((known, unit, least, most)) = known else { faults.push(format!("{name}: the engine has no use for {key} in {family}")); continue };
                let f = match fact(known, unit, value, source.and_then(Value::as_str)) { Ok(f) => f, Err(e) => { faults.push(format!("{name}: {e}")); continue } };
                if !(least..=most).contains(&f.value) { faults.push(format!("{name}: {key} is {} {unit}, allowed is {least} to {most}", f.value)); continue; }
                if let Some(r) = rock { if known == "strength" { rock_pa[r] = f.value as f32 } else { dissolve[r] = f.value as f32 } }
                else { (NUMBERS.iter().find(|q| q.name == known).unwrap().put)(&mut m, f.value); }
                facts.push(f);
            }
            let has = |k: &str| body.contains_key(k);
            if let Some(r) = rock { if !has("strength") { faults.push(format!("{name}: strength is missing")); } rocks[r] = Some((name.clone(), facts)); continue; }
            for q in NUMBERS.iter().filter(|q| q.must.contains(&acts) && !has(q.name)) { faults.push(format!("{name}: {} is missing", q.name)); }
            if acts != W && m.bond_pa + m.cement_pa > 0.0 && !has("breaking_slip") { faults.push(format!("{name}: bonds or cement need a breaking_slip")); }
            if has("lift_stress") != has("settling_speed") { faults.push(format!("{name}: lift_stress and settling_speed go together")); }
            if m.mu > 0.0 && m.eta > 0.0 { faults.push(format!("{name}: a layer with friction does not use its viscosity in this engine; give one of them")); }
            if acts == G && m.rho.fract() != 0.0 { faults.push(format!("{name}: grains need a density in whole kg/m3, so that no weight is lost when they turn to rock")); }
            if let Some((_, d)) = COUNTED.iter().find(|c| c.0 == acts && has("density") && m.rho as f64 != c.1) { faults.push(format!("{name}: melting, freezing and boiling are counted for {d} kg/m3 only, for now")); }
            loose.push((name.clone(), acts, m, facts));
        }
        for (r, rock) in rocks.iter().enumerate() { if rock.is_none() { faults.push(format!("no material acts as {}", ROCKS[r])); } }
        // The order in which they lie belongs to the world, not to the materials.
        let place = all.get("arrangement").and_then(Value::as_table);
        for k in place.iter().flat_map(|t| t.keys()).filter(|k| !["bottom_to_top", "rock_breaks_into"].contains(&k.as_str())) { faults.push(format!("arrangement has an unknown entry {k}")); }
        let order: Vec<&str> = place.and_then(|t| t.get("bottom_to_top")).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        if order.len() != LAYERS { faults.push(format!("arrangement needs bottom_to_top, with the names of {LAYERS} loose materials")); }
        for (i, n) in order.iter().enumerate() {
            if !loose.iter().any(|m| m.0 == *n) { faults.push(format!("arrangement: {n} is no loose material with a sound definition")); }
            if order[..i].contains(n) { faults.push(format!("arrangement: {n} cannot lie in two places yet")); }
        }
        for m in loose.iter().filter(|m| !order.contains(&m.0.as_str())) { faults.push(format!("{}: has no place in bottom_to_top", m.0)); }
        let debris = place.and_then(|t| t.get("rock_breaks_into")).and_then(Value::as_str);
        if debris.is_none() { faults.push("arrangement needs rock_breaks_into, the grains that broken rock becomes".into()); }
        if !faults.is_empty() { return Err(faults); }
        let mut placed: Vec<_> = order.iter().map(|n| loose.swap_remove(loose.iter().position(|m| m.0 == *n).unwrap())).collect();
        let acts: Vec<usize> = placed.iter().map(|m| m.1).collect(); let debris = placed.iter().position(|m| Some(m.0.as_str()) == debris);
        if acts[LAVA..] != [M, W, S] || acts[0] != G || acts[..LAVA].iter().any(|a| *a > P) || !acts[..LAVA].is_sorted() { faults.push("this engine's columns hold, bottom to top, one to three layers of grains, pastes up to the third layer, then melt, water and snow".into()); }
        if debris.is_none_or(|k| acts[k] != G) { faults.push("rock_breaks_into must name grains that have a place".into()); }
        let carried: Vec<usize> = (0..LAYERS).filter(|&k| placed[k].3.iter().any(|f| f.name == "lift_stress")).collect();
        if carried.len() > 1 { faults.push(format!("water keeps count of one kind of grains it carries, but {} both have a lift_stress", carried.iter().map(|&k| placed[k].0.as_str()).collect::<Vec<_>>().join(" and "))); }
        if !faults.is_empty() { return Err(faults); }
        let roles = [debris.unwrap() as u32, carried.first().map_or(LAYERS, |&k| k) as u32, 0, 0]; let mats = std::array::from_fn(|k| placed[k].2);
        let (names, facts): (Vec<_>, Vec<_>) = placed.drain(..).map(|m| (m.0, m.3)).chain(rocks.into_iter().flatten()).unzip();
        Ok(Materials { names: names.try_into().unwrap(), facts, mats, rock_pa, dissolve, roles })
    }
    /// The slot of a material in today's columns, by its name. `None` for rock and for names that are not there.
    pub fn slot(&self, name: &str) -> Option<usize> { self.names[..LAYERS].iter().position(|n| n == name) }
    /// Everything a definition says about a material, with where it comes from. What is not in it was not given, and is zero.
    pub fn facts(&self, name: &str) -> &[Fact] { self.names.iter().position(|n| n == name).map_or(&[], |i| &self.facts[i]) }
}

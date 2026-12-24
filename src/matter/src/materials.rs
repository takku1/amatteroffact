//! Materials as data. A definition says what a material *is*, in units, and which family of laws it follows. No name in it
//! means anything to the engine. What the engine cannot do for a family is refused, never quietly left out.
//! See `materials/earth.toml` and `docs/current/14-programming-model.md`.

use crate::*;

/// The families of laws there are, in the order of the slots of a column. **Each family has one slot, and the slot is also
/// the place in the stack.** That is a limit of today's columns, not of the materials.
pub const FAMILIES: [&str; LAYERS] = ["coarse grains", "fine grains", "paste", "melt", "water", "snow"];
const ROCKS: [&str; 4] = ["rock 1", "rock 2", "rock 3", "rock 4"];

/// Six loose materials and four rocks, ready for a world.
#[derive(Clone, Debug)]
pub struct Materials { pub(crate) names: [String; LAYERS + 4], pub(crate) mats: [Material; LAYERS], pub(crate) rock_pa: [f32; 4], pub(crate) dissolve: [f32; 4] }

/// A number a definition may hold: its name, the families whose laws use it, least and greatest value, and where it is kept.
struct Number { name: &'static str, families: &'static [usize], least: f32, most: f32, put: fn(&mut Material) -> &mut f32 }
const ALL: &[usize] = &[RUBBLE, SAND, MUD, LAVA, WATER, SNOW];
const NUMBERS: [Number; 14] = [
    Number { name: "density", families: ALL, least: 1.0, most: 3e4, put: |m| &mut m.rho },
    Number { name: "friction", families: ALL, least: 0.0, most: 5.0, put: |m| &mut m.mu },
    Number { name: "yield_stress", families: ALL, least: 0.0, most: 1e9, put: |m| &mut m.yield_pa },
    Number { name: "viscosity", families: ALL, least: 0.0, most: 1e12, put: |m| &mut m.eta },
    Number { name: "manning", families: ALL, least: 0.0, most: 1.0, put: |m| &mut m.manning },
    Number { name: "seepage", families: &[RUBBLE, SAND], least: 0.0, most: 1.0, put: |m| &mut m.seep },
    Number { name: "lift_stress", families: &[SAND], least: 0.0, most: 1e6, put: |m| &mut m.lift_pa },
    Number { name: "settling_speed", families: &[SAND], least: 0.0, most: 100.0, put: |m| &mut m.fall },
    Number { name: "bond_strength", families: &[RUBBLE, SAND, MUD, WATER, SNOW], least: 0.0, most: 1e10, put: |m| &mut m.bond_pa },
    Number { name: "breaking_slip", families: &[RUBBLE, SAND, MUD, SNOW], least: 1e-6, most: 100.0, put: |m| &mut m.snap },
    Number { name: "healing", families: &[RUBBLE, SAND, MUD, SNOW], least: 0.0, most: 1e3, put: |m| &mut m.heal },
    Number { name: "cement_strength", families: &[RUBBLE, SAND], least: 0.0, most: 1e10, put: |m| &mut m.cement_pa },
    Number { name: "stiffening", families: &[LAVA], least: 0.0, most: 10.0, put: |m| &mut m.stiffen },
    Number { name: "emissivity", families: &[LAVA], least: 0.0, most: 1.0, put: |m| &mut m.glow },
];

impl Materials {
    /// The materials the engine comes with.
    pub fn earth() -> Self { Self::read(include_str!("../materials/earth.toml")).unwrap_or_else(|e| panic!("materials/earth.toml: {}", e.join("; "))) }
    /// Reads definitions: a small part of TOML, with `[name]`, `key = number`, `key = "text"` and `# remarks`. Every fault is
    /// told, not only the first.
    pub fn read(text: &str) -> Result<Self, Vec<String>> {
        let mut faults = vec![]; let mut sections: Vec<(String, Vec<(usize, String, String)>)> = vec![];
        for (n, line) in text.lines().enumerate().map(|(n, l)| (n + 1, l)) {
            // A # inside quotes belongs to the text.
            let mut quoted = false; let end = line.char_indices().find(|&(_, c)| { if c == '"' { quoted = !quoted; } c == '#' && !quoted }).map_or(line.len(), |(i, _)| i); let line = line[..end].trim();
            if line.is_empty() { continue; }
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                let name = name.trim().trim_matches('"').to_string();
                if sections.iter().any(|s| s.0 == name) { faults.push(format!("line {n}: {name} is defined twice")); }
                sections.push((name, vec![]));
            } else if let (Some((key, value)), Some(s)) = (line.split_once('='), sections.last_mut()) {
                let key = key.trim().to_string();
                if s.1.iter().any(|k| k.1 == key) { faults.push(format!("line {n}: {key} is given twice")); }
                s.1.push((n, key, value.trim().to_string()));
            } else { faults.push(format!("line {n}: neither [name] nor key = value")); }
        }
        let mut names: [String; LAYERS + 4] = Default::default(); let mut mats = [Material::zeroed(); LAYERS]; let (mut rock_pa, mut dissolve) = ([0.0; 4], [0.0; 4]);
        for (name, keys) in &sections {
            let text = |v: &str| v.strip_prefix('"').and_then(|v| v.strip_suffix('"')).map(str::to_string);
            let Some(family) = keys.iter().find(|k| k.1 == "acts_as").and_then(|k| text(&k.2)) else { faults.push(format!("{name}: acts_as is missing")); continue };
            let Some(slot) = FAMILIES.iter().chain(&ROCKS).position(|f| *f == family) else { faults.push(format!("{name}: no family of laws is called {family:?}. There are {}, {}", FAMILIES.join(", "), ROCKS.join(", "))); continue };
            if !names[slot].is_empty() { faults.push(format!("{name}: a column has one place for {family}, and {} has it", names[slot])); continue; }
            names[slot] = name.clone(); let mut m = Material { snap: 0.05, ..Zeroable::zeroed() }; let mut given = vec![];
            for (n, key, value) in keys.iter().filter(|k| k.1 != "acts_as") {
                if key == "source" { if text(value).is_none() { faults.push(format!("line {n}: source must be text in quotes")); } continue; }
                let Some(x) = value.parse::<f32>().ok().filter(|x| x.is_finite()) else { faults.push(format!("line {n}: {key} of {name} is no number: {value}")); continue };
                let mut within = |least: f32, most: f32| { let ok = (least..=most).contains(&x); if !ok { faults.push(format!("line {n}: {key} of {name} is {x}, allowed is {least} to {most}")); } ok };
                if slot >= LAYERS {
                    match key.as_str() {
                        "strength" => { if within(1.0, 1e10) { rock_pa[slot - LAYERS] = x; } }
                        "dissolving_speed" => { if within(0.0, 1.0) { dissolve[slot - LAYERS] = x; } }
                        _ => faults.push(format!("line {n}: the engine has no use for {key} in {family}")),
                    }
                } else {
                    match NUMBERS.iter().find(|q| q.name == key) {
                        Some(q) if q.families.contains(&slot) => { if within(q.least, q.most) { *(q.put)(&mut m) = x; } }
                        _ => faults.push(format!("line {n}: the engine has no use for {key} in {family}")),
                    }
                }
                given.push(key.as_str());
            }
            let must = if slot < LAYERS { "density" } else { "strength" };
            if !given.contains(&must) { faults.push(format!("{name}: {must} is missing")); }
            if m.mu > 0.0 && m.eta > 0.0 { faults.push(format!("{name}: with friction the engine does not use viscosity; give one of them")); }
            if slot < LAYERS { mats[slot] = m; }
        }
        for (slot, family) in FAMILIES.iter().chain(&ROCKS).enumerate() { if names[slot].is_empty() { faults.push(format!("no material acts as {family}")); } }
        if faults.is_empty() { Ok(Materials { names, mats, rock_pa, dissolve }) } else { Err(faults) }
    }
    /// The slot of a material in today's columns, by its name. `None` for rock and for names that are not there.
    pub fn slot(&self, name: &str) -> Option<usize> { self.names[..LAYERS].iter().position(|n| n == name) }
}

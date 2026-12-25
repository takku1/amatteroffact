//! Generalized rules: no bespoke constants. Defaults derive from MaterialDb;
//! overrides carry provenance. Reference: doc 25 identity axes, doc 28 S1-S5.

use crate::materials::{MaterialDb, earth_db};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct RuleSet {
    /// Per-material mu from DB facts (no universal default).
    pub mu_by_material: HashMap<String, f64>,
    pub g: f64,
    pub cp_water: f64,
}
impl RuleSet {
    pub fn from_db(db: &MaterialDb) -> Self {
        let mut m = HashMap::new();
        for d in &db.defs {
            if let Some(mu) = d.value("friction") { m.insert(d.name.clone(), mu); }
        }
        Self { mu_by_material: m, g: 9.81, cp_water: 4186.0 }
    }
    pub fn earth() -> Self { Self::from_db(&earth_db()) }
    pub fn mu_for(&self, name: &str) -> Option<f64> { self.mu_by_material.get(name).copied() }
}

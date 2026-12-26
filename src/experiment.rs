//! Experiment runner: manifest, series, verdict (JSON, no rendering invention).
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict { Pass, Fail, Unsupported, Inconclusive }

#[derive(Debug, Clone, Default)]
pub struct Criterion { pub quantity: String, pub expected: f64, pub tol: f64, pub unit: String }

#[derive(Debug, Clone, Default)]
pub struct Experiment {
    pub name: String,
    pub commit: String,
    pub resolution_m: f64,
    pub dt: f64,
    pub series: Vec<(f64, f64, f64)>, // t, max_vel, div_after
    pub criteria: Vec<Criterion>,    // per-experiment analytical gates (no universal threshold)
    pub measurements: Vec<(String, f64)>,
    pub verdict: Option<Verdict>,
    pub note: String,
}

impl Experiment {
    pub fn manifest(&self) -> HashMap<String, String> {
        let mut m = HashMap::new();
        m.insert("experiment".into(), self.name.clone());
        m.insert("commit".into(), self.commit.clone());
        m.insert("resolution_m".into(), self.resolution_m.to_string());
        m.insert("dt".into(), self.dt.to_string());
        m
    }
    /// Per-criterion gate: each measurement must match its analytical expected value.
    /// No universal finite-value threshold — stability alone never validates physics.
    pub fn judge(&mut self) {
        if self.verdict==Some(Verdict::Unsupported) { return; }
        if self.criteria.is_empty() { self.verdict = Some(Verdict::Inconclusive); self.note = "no criteria defined".into(); return; }
        let mut ok = true;
        for c in &self.criteria {
            match self.measurements.iter().find(|(n, _)| n == &c.quantity) {
                Some((_, m)) if m.is_finite() && c.expected.is_finite() && c.tol.is_finite() && (m - c.expected).abs() <= c.tol => {}
                _ => { ok = false; break; }
            }
        }
        self.verdict = Some(if ok { Verdict::Pass } else { Verdict::Fail });
    }
}

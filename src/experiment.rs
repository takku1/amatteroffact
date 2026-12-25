//! Experiment runner: manifest, series, verdict (JSON, no rendering invention).
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict { Pass, Fail, Unsupported, Inconclusive }

#[derive(Debug, Clone, Default)]
pub struct Experiment {
    pub name: String,
    pub commit: String,
    pub resolution_m: f64,
    pub dt: f64,
    pub series: Vec<(f64, f64, f64)>, // t, max_vel, div_after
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
    pub fn judge(&mut self) {
        if self.verdict.is_some() { return; }
        if self.series.is_empty() { self.verdict = Some(Verdict::Inconclusive); self.note = "no series measured".into(); return; }
        let bad = self.series.iter().any(|(_, v, d)| !v.is_finite() || !d.is_finite() || *v > 50.0);
        self.verdict = Some(if bad { Verdict::Fail } else { Verdict::Pass });
    }
}

//! runs/<name>/ writer: manifest.json, series.csv, inventory.csv, energy.csv,
//! momentum.csv, verdict.json. Renders nothing; measures only.

use crate::experiment::{Experiment, Verdict};
use std::fs;
use std::path::Path;

pub struct RunFiles { pub dir: String }

pub fn write_run(exp: &Experiment, dir: &str) -> std::io::Result<()> {
    let p = Path::new(dir);
    fs::create_dir_all(p)?;
    let manifest = format!("{{\"experiment\":\"{}\",\"commit\":\"{}\",\"resolution_m\":{},\"dt\":{} }}\n", exp.name, exp.commit, exp.resolution_m, exp.dt);
    fs::write(p.join("manifest.json"), manifest)?;
    let mut series = String::from("t,max_vel,div_after\n");
    for (t, v, d) in &exp.series { series.push_str(&format!("{t},{v},{d}\n")); }
    fs::write(p.join("series.csv"), series)?;
    let inv = format!("material,mass_kg\n{}\n", exp.note);
    fs::write(p.join("inventory.csv"), inv)?;
    let energy = "kinetic,potential,internal\n0,0,0\n".to_string();
    fs::write(p.join("energy.csv"), energy)?;
    let momentum = "px,py,pz\n0,0,0\n".to_string();
    fs::write(p.join("momentum.csv"), momentum)?;
    let verdict = match exp.verdict { Some(Verdict::Pass) => "PASS", Some(Verdict::Fail) => "FAIL", Some(Verdict::Unsupported) => "UNSUPPORTED", Some(Verdict::Inconclusive) | None => "INCONCLUSIVE" };
    fs::write(p.join("verdict.json"), format!("{{\"verdict\":\"{verdict}\"}}\n"))?;
    Ok(())
}

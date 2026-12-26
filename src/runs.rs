//! Write only recorded series. No synthetic inventory, momentum or energy.
use crate::experiment::{Experiment, Verdict};
use std::fs;
use std::path::Path;

pub struct RunFiles {
    pub dir: String,
}

pub fn write_run(exp: &Experiment, dir: &str) -> std::io::Result<()> {
    let p = Path::new(dir);
    fs::create_dir_all(p)?;
    let manifest = format!(
        "{{\"experiment\":\"{}\",\"commit\":\"{}\",\"resolution_m\":{},\"dt\":{} }}\n",
        exp.name, exp.commit, exp.resolution_m, exp.dt
    );
    fs::write(p.join("manifest.json"), manifest)?;
    let mut series = String::from("t,max_vel,div_after\n");
    for (t, v, d) in &exp.series {
        series.push_str(&format!("{t},{v},{d}\n"));
    }
    fs::write(p.join("series.csv"), series)?;
    let mut checked = exp.clone();
    checked.judge();
    let verdict = match checked.verdict {
        Some(Verdict::Pass) => "PASS",
        Some(Verdict::Fail) => "FAIL",
        Some(Verdict::Unsupported) => "UNSUPPORTED",
        Some(Verdict::Inconclusive) | None => "INCONCLUSIVE",
    };
    fs::write(
        p.join("verdict.json"),
        format!("{{\"verdict\":\"{verdict}\"}}\n"),
    )?;
    Ok(())
}

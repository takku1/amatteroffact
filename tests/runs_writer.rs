use matterbaby::experiment::{Criterion, Experiment, Verdict};
use matterbaby::runs::write_run;

#[test]
fn writes_run_dir_files_with_gates() {
    let mut exp = Experiment { name: "canary".into(), commit: "784f993".into(), resolution_m: 1.0, dt: 1.0 / 120.0, criteria: vec![], measurements: vec![], series: vec![], verdict: None, note: "gold,1000".into() };
    exp.criteria = vec![Criterion { quantity: "q".into(), expected: 1.0, tol: 0.1, unit: "".into() }];
    exp.measurements = vec![("q".into(), 1.0)];
    exp.judge();
    let _ = write_run(&exp, "runs/canary");
    for f in ["manifest.json", "series.csv", "inventory.csv", "energy.csv", "momentum.csv", "verdict.json"] {
        assert!(std::path::Path::new(&format!("runs/canary/{f}")).exists(), "missing {f}");
        let _ = std::fs::remove_file(format!("runs/canary/{f}"));
    }
    let _ = std::fs::remove_dir("runs/canary");
    let _ = std::fs::remove_dir("runs");
    assert_eq!(exp.verdict, Some(Verdict::Pass));
}

use matterbaby::experiment::{Criterion, Experiment, Verdict};
use matterbaby::runs::write_run;

#[test]
fn writes_run_dir_files_with_gates() {
    let mut exp = Experiment {
        name: "canary".into(),
        commit: String::from_utf8(
            std::process::Command::new("git")
                .args(["rev-parse", "HEAD"])
                .output()
                .unwrap()
                .stdout,
        )
        .unwrap()
        .trim()
        .into(),
        resolution_m: 1.0,
        dt: 1.0 / 120.0,
        criteria: vec![],
        measurements: vec![],
        series: vec![],
        verdict: None,
        note: "gold,1000".into(),
    };
    exp.criteria = vec![Criterion {
        quantity: "q".into(),
        expected: 1.0,
        tol: 0.1,
        unit: "".into(),
    }];
    exp.measurements = vec![("q".into(), 1.0)];
    exp.judge();
    write_run(&exp, "target/run-canary").unwrap();
    for name in ["inventory.csv", "momentum.csv", "energy.csv"] {
        assert!(!std::path::Path::new("target/run-canary")
            .join(name)
            .exists());
    }
    for f in ["manifest.json", "series.csv", "verdict.json"] {
        assert!(
            std::path::Path::new(&format!("target/run-canary/{f}")).exists(),
            "missing {f}"
        );
        let _ = std::fs::remove_file(format!("target/run-canary/{f}"));
    }
    let _ = std::fs::remove_dir("target/run-canary");

    assert_eq!(exp.verdict, Some(Verdict::Pass));
}

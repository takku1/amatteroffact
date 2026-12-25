use matterbaby::RuleSet;

#[test]
fn rules_derive_from_db_not_constants() {
    let r = RuleSet::earth();
    assert!((r.mu_for("sand").unwrap() - 0.6).abs() < 1e-9);
    assert!((r.mu_for("snow").unwrap() - 0.45).abs() < 1e-9);
    assert!(r.mu_for("nonexistent").is_none()); // no universal fallback
    assert!((r.g - 9.81).abs() < 1e-9);
}

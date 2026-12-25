use matterbaby::constitutive::{eos_linear, eos_tait, mu_i, stress_trace};

#[test]
fn eos_and_mu_units() {
    assert_eq!(eos_linear(1.0, 2e6), 0.0);
    assert!(eos_tait(1000.0, 1000.0, 2e6).abs() < 1e-6);
    assert!((mu_i(0.0, 0.5, 0.7, 0.1) - 0.5).abs() < 1e-9);
    assert!(stress_trace(1.0, 1e6, 1e6).abs() < 1e-3);
}

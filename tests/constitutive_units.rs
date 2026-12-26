use matterbaby::constitutive::{eos_linear, eos_tait, mu_i, stress_trace};

#[test]
fn eos_and_mu_units() {
    assert_eq!(eos_linear(1.0, 2e6), 0.0);
    assert!(eos_tait(1000.0, 1000.0, 2e6, 7.0).abs() < 1e-6);
    // 1% compression of water-like Tait (B = 300 MPa, gamma = 7):
    // p = B * (1.01^7 - 1) = 2.164e7 Pa.
    let p = eos_tait(1010.0, 1000.0, 3.0e8, 7.0);
    assert!((p - 2.164e7).abs() < 0.01 * 2.164e7, "tait 1%: {p}");
    assert!((mu_i(0.0, 0.5, 0.7, 0.1) - 0.5).abs() < 1e-9);
    assert!(stress_trace(1.0, 1e6, 1e6).abs() < 1e-3);
}

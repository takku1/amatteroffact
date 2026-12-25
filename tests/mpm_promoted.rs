use matterbaby::mpm::{bspline1, weights_sum};

#[test]
fn f0_partition_of_unity() {
    for px in [0.1, 0.5, 1.3, 2.9, 10.7] {
        let s = weights_sum(px, 1.0);
        assert!((s - 1.0).abs() < 1e-12, "px={px} sum={s}");
        let _ = bspline1(0.5);
    }
}

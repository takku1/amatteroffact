//! Independent oracle check: ported contact.rs (N dims here: 2 for CPU oracle).
//! The volumetric backend's friction cone must satisfy the same laws.
mod contact { include!("../oracle/contact.rs"); }

use contact::{Body, motion, stack, wrong};

#[test]
fn oracle_obeys_laws() {
    // Fixed ground + one body: reference residual near zero.
    let b = vec![Body { mass: 10.0, free: [1.0, 0.0], hold: 5.0, drag: 0.5 }];
    let (u, s, converged) = stack(&b, 100);
    assert!(converged);
    assert!(wrong(&b, &u, &s) < 1e-9);
    assert!(motion(&b, &u) <= motion(&b, &b.iter().map(|x| x.free).collect::<Vec<_>>()) + 1e-12);
}

#[test]
fn oracle_two_body_momentum() {
    let b = vec![
        Body { mass: 8.0, free: [2.0, 0.5], hold: 8.0, drag: 0.3 },
        Body { mass: 5.0, free: [0.0, 0.0], hold: 6.0, drag: 0.3 },
    ];
    let (u, s, converged) = stack(&b, 100);
    assert!(converged);
    assert!(wrong(&b, &u, &s) < 1e-9);
}

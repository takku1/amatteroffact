use matterbaby::foundation::Vec3;
use matterbaby::particles::{g2p_vel, grid_mass, p2g, Particle};

#[test]
fn p2g_g2p_roundtrip_velocity() {
    let ps = vec![Particle { mass: 1.0, pos: Vec3::new(0.5, 0.5, 0.5), vel: Vec3::new(1.0, 0.0, 0.0), f: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] }];
    let mom = p2g(&ps, 1.0);
    let mass = grid_mass(&ps, 1.0);
    let v = g2p_vel(Vec3::new(0.5, 0.5, 0.5), &mom, &mass, 1.0);
    assert!((v.x - 1.0).abs() < 1e-9 && v.y.abs() < 1e-9, "roundtrip v={v:?}");
}

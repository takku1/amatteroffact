use matterbaby::foundation::Vec3;
use matterbaby::particles::{p2g, total_momentum, Particle};

#[test]
fn p2g_conserves_momentum() {
    let ps = vec![
        Particle { mass: 2.0, pos: Vec3::new(0.5, 0.5, 0.5), vel: Vec3::new(1.0, 0.0, 0.0), f: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] },
        Particle { mass: 3.0, pos: Vec3::new(1.5, 0.5, 0.5), vel: Vec3::new(0.0, 2.0, 0.0), f: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] },
    ];
    let grid = p2g(&ps, 1.0);
    let g = total_momentum(&grid);
    assert!((g.x - 2.0).abs() < 1e-9 && (g.y - 6.0).abs() < 1e-9 && g.z.abs() < 1e-9, "grid p={g:?}");
}

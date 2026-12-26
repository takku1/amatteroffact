//! Unbounded shear in an inviscid liquid. Each stream has a constant
//! tangential velocity and equal normal velocity at its interface.
use matterbaby::{backends::volumetric::VolumetricSparse, Aabb, Backend, Edit, Handle, Vec3};

#[test]
fn tangential_slip_preserves_angular_momentum_and_energy() {
    for h in [1., 0.5] {
        let mut v = VolumetricSparse::new(h);
        v.set_gravity(Vec3::ZERO);
        for sign in [-1., 1.] {
            let y = if sign < 0. { -1. } else { 0. };
            let region = Aabb::new(Vec3::new(-1., y, 0.), Vec3::new(1., y + 1., 1.));
            v.apply_edit(&Edit::AddMatter {
                region,
                material: Handle::new(4, 1),
                mass_kg: 2000.,
                phase: Some(1.),
                temp_c: None,
            })
            .unwrap();
            v.apply_edit(&Edit::ForceField {
                region,
                accel: Vec3::new(100. * sign, 0., 0.),
            })
            .unwrap();
        }
        for step in 1..=100 {
            assert!(v.step(0.01).unwrap());
            let t = v.matter_totals();
            if step == 1 || step == 100 {
                println!(
                    "h={h} step={step} K={} Lz={}",
                    t.kinetic_j, t.angular_momentum.z
                );
            }
            assert!((t.kinetic_j - 2000.).abs() < 1e-7);
            assert!((t.angular_momentum.z + 2000.).abs() < 1e-7);
            assert!(t.momentum.norm() < 1e-8);
            for p in v.particles() {
                assert!((p.vel.x - p.pos.y.signum()).abs() < 1e-10);
            }
        }
    }
}

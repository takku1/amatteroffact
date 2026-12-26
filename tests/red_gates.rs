//! Runnable gating fixtures for still-red mechanisms (fail until solver promotes).
//! Each asserts the physical property; RED until the mechanism is promoted.

use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::{Aabb, Advance, Edit, Handle, Vec3, World, WorldConfig};

fn w() -> World<VolumetricSparse> {
    World::new(VolumetricSparse::new(1.0), WorldConfig::default())
}

#[test]
fn liquid_box_pressure_and_speed() {
    let mut world = w();
    world
        .backend_mut()
        .set_liquid_box(Aabb::new(Vec3::ZERO, Vec3::new(2., 2., 3.)))
        .unwrap();
    world.stage(Edit::AddMatter {
        region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)),
        material: Handle::new(4, 1),
        mass_kg: 8000.0,
        phase: None,
        temp_c: None,
    });
    for _ in 0..16 {
        world.advance(Advance {
            requested: 1.0 / 120.0,
        });
    }
    let s = world.query_point(Vec3::new(1.0, 1.0, 1.0)).unwrap();
    assert!(s.velocity.unwrap().norm() < 1e-10);
    for z in [0.5, 1.5] {
        let p = world.backend().pressure_at(Vec3::new(1.0, 1.0, z));
        assert!((p - 9810. * (2. - z)).abs() < 1e-7);
    }
}

#[test]
fn unsupported_granular_flow_is_not_inferred_from_speed_ordering() {
    use matterbaby::Backend;
    assert_eq!(
        w().backend().capabilities().granular_ngf,
        matterbaby::world::Support::Unsupported
    );
}

#[test]
fn elastic_compression_and_recovered_kinetic_energy() {
    use matterbaby::Backend;
    // Two equal points one spacing apart. The shared node is stationary.
    // The discrete small-strain mode has omega^2=(lambda+2mu)/(rho h^2).
    let mut v = VolumetricSparse::new(1.);
    v.set_gravity(Vec3::ZERO);
    let db = matterbaby::materials::earth_db();
    let material = db.handle("quartz.loose-fine").unwrap();
    let d = db.resolve(material.index()).unwrap();
    let e = d.value("young_modulus").unwrap();
    let nu = d.value("poisson_ratio").unwrap();
    let rho = d.value("density").unwrap();
    let longitudinal = e * (1. - nu) / ((1. + nu) * (1. - 2. * nu));
    let omega = (longitudinal / rho).sqrt();
    let dt = std::f64::consts::PI / (400. * omega);
    let speed = 0.01;
    for i in 0..2 {
        let region = Aabb::new(
            Vec3::new(i as f64, 0., 0.),
            Vec3::new(i as f64 + 1., 1., 1.),
        );
        v.apply_edit(&Edit::AddMatter {
            material,
            region,
            mass_kg: rho,
            phase: None,
            temp_c: None,
        })
        .unwrap();
        let sign = if i == 0 { 1. } else { -1. };
        v.apply_edit(&Edit::ForceField {
            region,
            accel: Vec3::new(sign * speed / dt, 0., 0.),
        })
        .unwrap();
    }
    let initial = rho * speed * speed;
    for step in 1..=400 {
        assert!(v.step(dt).unwrap());
        if step == 200 {
            let strain = 1. - v.particles()[0].f[0][0];
            assert!((strain - speed / omega).abs() < 1e-6, "strain={strain}");
            assert!((longitudinal * strain * strain / initial - 1.).abs() < 0.01);
            assert!(v.matter_totals().kinetic_j < 0.001 * initial);
        }
    }
    assert!(v.particles()[0].vel.x < -0.99 * speed);
    assert!((v.particles()[0].f[0][0] - 1.).abs() < 1e-6);
    assert!((v.matter_totals().kinetic_j / initial - 1.).abs() < 0.01);
}

#[test]
fn bg_multi_entity_stress() {
    let mut world = w();
    for i in 0..3 {
        world.stage(Edit::AddMatter {
            region: Aabb::new(
                Vec3::new(i as f64 * 2.0, 0.0, 0.0),
                Vec3::new(i as f64 * 2.0 + 1.0, 1.0, 1.0),
            ),
            material: Handle::new(1, 1),
            mass_kg: 1000.0,
            phase: None,
            temp_c: None,
        });
    }
    for _ in 0..8 {
        world.advance(Advance {
            requested: 1.0 / 120.0,
        });
    }
    assert!((world.backend().raw_inventory_kg() - 3000.0).abs() < 1.0);
}

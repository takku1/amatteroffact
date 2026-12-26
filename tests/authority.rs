use matterbaby::{
    backends::{volumetric::VolumetricSparse, Backend},
    Aabb, Edit, Handle, Vec3,
};
fn region(x: f64, w: f64) -> Aabb {
    Aabb::new(Vec3::new(x, 0., 0.), Vec3::new(x + w, 1., 1.))
}
fn add(r: Aabb, id: u32, m: f64) -> Edit {
    Edit::AddMatter {
        region: r,
        material: Handle::new(id, 1),
        mass_kg: m,
        temp_c: None,
        phase: Some(1.),
    }
}
#[test]
fn overlap_and_last_sink() {
    let mut v = VolumetricSparse::new(1.);
    v.set_gravity(Vec3::ZERO);
    let r = region(-0.25, 1.);
    v.apply_edit(&add(r, 4, 8.)).unwrap();
    v.step(0.01).unwrap();
    v.apply_edit(&add(r, 3, 2.)).unwrap();
    assert_eq!(v.raw_inventory_kg(), 10.);
    assert_eq!(v.particle_count(), 4);
    v.apply_edit(&Edit::Sink {
        region: r,
        material: Handle::new(4, 1),
        rate_kg_s: 1000.,
    })
    .unwrap();
    v.step(0.01).unwrap();
    assert_eq!(v.raw_inventory_kg(), 2.);
    assert_eq!(v.ledger().sink_kg, 8.);
    assert!(v
        .particles()
        .iter()
        .all(|p| p.mat == 3 && p.stock == vec![(Handle::new(3, 1), p.mass)]));
    v.apply_edit(&Edit::Remove {
        region: region(-1., 1.),
    })
    .unwrap();
    assert_eq!(v.ledger().taken_kg, 0.5);
    v.apply_edit(&Edit::Sink {
        region: r,
        material: Handle::new(3, 1),
        rate_kg_s: 150.,
    })
    .unwrap();
    v.step(0.01).unwrap();
    v.step(0.01).unwrap();
    assert_eq!((v.particle_count(), v.voxel_count()), (0, 0));
}
#[test]
fn local_impulse_crosses_partition_and_replays() {
    let mut v = VolumetricSparse::new(1.);
    v.set_gravity(Vec3::ZERO);
    let r = region(15., 1.);
    v.apply_edit(&add(r, 4, 2.)).unwrap();
    v.apply_edit(&add(region(-8., 1.), 3, 5.)).unwrap();
    v.apply_edit(&Edit::ForceField {
        region: r,
        accel: Vec3::new(100., 0., 0.),
    })
    .unwrap();
    v.apply_edit(&Edit::Heat {
        region: r,
        watts: 83720.,
    })
    .unwrap();
    let blob = v.snapshot_blob();
    let mut b = VolumetricSparse::new(0.25);
    b.restore(&blob).unwrap();
    for i in 0..blob.len() {
        assert!(b.restore(&blob[..i]).is_err());
    }
    assert_eq!(blob, b.snapshot_blob());
    for _ in 0..2 {
        v.step(0.1).unwrap();
        b.step(0.1).unwrap();
    }
    assert_eq!(v.snapshot_blob(), b.snapshot_blob());
    let p = &v.particles()[0];
    assert_eq!((p.pos.x, p.mass * p.vel.x, p.temp_c), (17.5, 20., 21.));
    assert_eq!(v.particles()[1].vel.norm(), 0.);
    assert!(v.point_query(r.center()).is_none());
    assert_eq!(v.point_query(p.pos).unwrap().density_kg_m3, 2.);
}
#[test]
fn deform_and_resume() {
    let mut v = VolumetricSparse::new(1.);
    v.set_gravity(Vec3::ZERO);
    let mut e = add(region(0., 2.), 1, 4000.);
    if let Edit::AddMatter { phase, .. } = &mut e {
        *phase = Some(0.);
    }
    v.apply_edit(&e).unwrap();
    v.apply_edit(&Edit::ForceField {
        region: region(0., 1.),
        accel: Vec3::new(100., 0., 0.),
    })
    .unwrap();
    v.step(0.001).unwrap();
    let p = &v.particles()[0];
    assert!(p.f[0][0] < 1.);
    assert_eq!(v.point_query(p.pos).unwrap().velocity.unwrap().x, p.vel.x);
    let mut b = VolumetricSparse::new(2.);
    b.restore(&v.snapshot_blob()).unwrap();
    for _ in 0..10 {
        v.step(0.001).unwrap();
        b.step(0.001).unwrap();
    }
    assert_eq!(v.snapshot_blob(), b.snapshot_blob());
}
#[test]
fn rate_duration_independent_of_substeps() {
    use matterbaby::{Advance, World, WorldConfig};
    for dt_max in [0.01, 0.005, 0.0025] {
        let mut v = VolumetricSparse::new(1.);
        v.set_gravity(Vec3::ZERO);
        let mut w = World::new(
            v,
            WorldConfig {
                dt_max,
                ..Default::default()
            },
        );
        let r = region(0., 1.);
        w.stage(add(r, 4, 2.));
        w.stage(Edit::Source {
            region: r,
            material: Handle::new(3, 1),
            rate_kg_s: 10.,
        });
        w.stage(Edit::Sink {
            region: r,
            material: Handle::new(4, 1),
            rate_kg_s: 5.,
        });
        w.advance(Advance { requested: 0.01 });
        let t = w.backend().matter_totals();
        assert!((t.material_kg[&Handle::new(4, 1)] - 1.95).abs() < 1e-12);
        assert!((t.material_kg[&Handle::new(3, 1)] - 0.1).abs() < 1e-12);
        assert!((t.mass_kg - 2.05).abs() < 1e-12);
    }
}
#[test]
fn stress_ablation_changes_relative_motion() {
    let run = |phase| {
        let mut v = VolumetricSparse::new(1.);
        v.set_gravity(Vec3::ZERO);
        v.apply_edit(&Edit::AddMatter {
            region: region(0., 2.),
            material: Handle::new(1, 1),
            mass_kg: 4000.,
            temp_c: None,
            phase: Some(phase),
        })
        .unwrap();
        v.apply_edit(&Edit::ForceField {
            region: region(0., 1.),
            accel: Vec3::new(100., 0., 0.),
        })
        .unwrap();
        v.step(0.001).unwrap();
        let t = v.matter_totals();
        assert!((t.momentum.x - 200.).abs() < 1e-9);
        assert!((t.angular_momentum.y - 100.).abs() < 1e-9);
        v.particles()[0].vel.x - v.particles()[1].vel.x
    };
    let loaded = run(0.);
    let disabled = run(1.);
    println!("relative velocity {loaded} vs {disabled}");
    assert!(loaded < disabled - 1e-8);
}

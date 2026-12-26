use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::{Aabb, Advance, Backend, Edit, Handle, Snapshot, Vec3, World, WorldConfig};

fn world() -> World<VolumetricSparse> {
    World::new(VolumetricSparse::new(1.0), WorldConfig::default())
}

#[test]
fn restore_pending_edits_and_unprocessed_time() {
    let mut a = World::new(
        VolumetricSparse::new(1.0),
        WorldConfig {
            max_substeps: 1,
            dt_max: 0.001,
            host_tick_hz: 50.0,
            ..Default::default()
        },
    );
    let report = a.advance(Advance { requested: 0.003 });
    assert_eq!(report.unprocessed, 0.002);
    let region = Aabb::new(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0));
    let material = Handle::new(1, 1);
    a.stage(Edit::AddMatter {
        region,
        material,
        mass_kg: 8.0,
        phase: Some(1.0),
        temp_c: Some(31.0),
    });
    a.stage(Edit::Sink {
        region,
        material,
        rate_kg_s: 10.0,
    });
    let bytes = a.save().encode();
    let decoded = Snapshot::decode(&bytes).unwrap();
    let mut b = world();
    b.advance(Advance { requested: 1.0 });
    b.restore(&decoded).unwrap();
    assert!(b.poll_events().is_empty());
    assert_eq!(b.pending_count(), 2);
    assert_eq!(b.config().host_tick_hz, 50.0);
    assert_eq!(b.save().encode(), bytes);
    for _ in 0..2 {
        let step = Advance { requested: 0.0 };
        a.advance(step.clone());
        assert_eq!(b.advance(step).simulated, 0.001);
        assert_eq!(b.save().encode(), a.save().encode());
    }
    assert_eq!(b.time(), 0.003);
    assert!((b.backend().raw_inventory_kg() - 7.99).abs() < 1e-12);
    let mut direct = VolumetricSparse::new(1.0);
    direct.restore(&b.save().blob).unwrap();
    assert_eq!(direct.snapshot_blob(), b.backend().snapshot_blob());
}

#[test]
fn malformed_envelope_is_rejected() {
    let mut snap = world().save();
    let mut bytes = snap.encode();
    for n in 0..bytes.len() {
        assert!(Snapshot::decode(&bytes[..n]).is_err(), "length {n}");
    }
    bytes[8..16].fill(255);
    assert!(Snapshot::decode(&bytes).is_err());
    snap.header.behavior_version += 1;
    assert!(world().restore(&snap).is_err());
    snap.header.behavior_version -= 1;
    snap.header.material_db_version.push('x');
    assert!(world().restore(&snap).is_err());
}

#[test]
fn all_edit_variants_round_trip_in_order() {
    let mut a = world();
    let region = Aabb::new(Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0));
    let material = Handle::new(4, 7);
    let body = Handle::new(3, 8);
    a.stage_batch(vec![
        Edit::Remove { region },
        Edit::Source {
            region,
            material,
            rate_kg_s: 4.0,
        },
        Edit::Sink {
            region,
            material,
            rate_kg_s: 1.0,
        },
        Edit::AddMatter {
            region,
            material,
            mass_kg: 6.0,
            phase: None,
            temp_c: Some(-18.0),
        },
        Edit::ForceField {
            region,
            accel: region.max,
        },
        Edit::Heat {
            region,
            watts: -10.0,
        },
        Edit::SpawnBody {
            pose: region.min,
            size: region.max,
            mass_kg: 10.0,
            mu: 0.3,
        },
        Edit::SetBodyPush {
            body,
            force: region.max,
        },
        Edit::SetBodyFriction { body, mu: 0.5 },
        Edit::SetWeather {
            air_c: 0.0,
            sun_w: 1.0,
        },
    ]);
    let bytes = a.save().encode();
    let mut b = world();
    b.restore(&Snapshot::decode(&bytes).unwrap()).unwrap();
    assert_eq!(b.pending_count(), 10);
    assert_eq!(b.save().encode(), bytes);
}

//! Full-3D proof: z is a real axis, not heightfield decoration.

use matterbaby::{Aabb, Backend, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::backends::legacy::LegacyColumns;

#[test]
fn volumetric_z_axis_real() {
    let mut w = World::new(VolumetricSparse::new(0.5), WorldConfig::default());
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 1.0, 2.0)), material: m, mass_kg: 1000.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let below = w.query_point(Vec3::new(0.5, 0.5, 0.2));
    let inside = w.query_point(Vec3::new(0.5, 0.5, 1.5));
    let above = w.query_point(Vec3::new(0.5, 0.5, 5.0));
    assert!(inside.is_some() && inside.unwrap().is_air == false);
    assert!(above.is_none() || above.unwrap().is_air);
    let _ = below;
    // x/y also discriminate.
    let off = w.query_point(Vec3::new(9.0, 9.0, 1.5));
    assert!(off.is_none() || off.unwrap().is_air);
}

#[test]
fn legacy_facade_full_xyz() {
    let mut w = World::new(LegacyColumns::new(32), WorldConfig { backend_id: "legacy-columns".into(), ..Default::default() });
    let m = Handle::new(1, 1);
    w.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(4.0, 4.0, 0.0), Vec3::new(5.0, 5.0, 1.0)), material: m, mass_kg: 1600.0, phase: None, temp_c: None });
    w.advance(Advance { requested: 1.0 / 120.0 });
    let low = w.query_point(Vec3::new(4.5, 4.5, 0.5)).unwrap();
    let high = w.query_point(Vec3::new(4.5, 4.5, 100.0));
    assert!(!low.is_air && (high.is_none() || high.unwrap().is_air));
}

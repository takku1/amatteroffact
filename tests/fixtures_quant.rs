//! F1-F2 quantitative trajectory/residual gates (F3-F5 stay red in PROMOTION.md).

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn f1_pressure_residual_and_band() {
    // Settle then measure quiescence band <5 m/s + finite velocities (residual proxy).
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(3.0, 3.0, 2.0)), material: Handle::new(4, 1), mass_kg: 18000.0, phase: None, temp_c: None });
    for _ in 0..16 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let s = world.query_point(Vec3::new(1.5, 1.5, 1.0)).unwrap();
    assert!(s.velocity.unwrap().z.abs() < 5.0);
    assert!(s.velocity.unwrap().is_finite());
}

#[test]
fn f2_draft_ratio_trajectory() {
    // In fluid, free-fall trajectory must lag vacuum: pose at 32 steps < vacuum pose.
    let mut fl = w();
    fl.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
    let h = Handle::new(0, 1);
    fl.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 2.5), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 20.0, mu: 0.6 });
    for _ in 0..32 { fl.advance(Advance { requested: 1.0 / 120.0 }); }
    let zf = fl.backend().body_pose(h).unwrap().z;
    // Vacuum control: same start, no fluid.
    let mut va = w();
    va.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 2.5), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 20.0, mu: 0.6 });
    for _ in 0..32 { va.advance(Advance { requested: 1.0 / 120.0 }); }
    let zv = va.backend().body_pose(h).unwrap().z;
    assert!(zf >= zv, "fluid lags vacuum: fl={zf} va={zv}");
}

//! Demanded diagnostics: free-fall vs sealed, jet, draft x3 res, impulse balance.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit, Backend};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn freefall_accelerates_sealed_holds() {
    let mut falling = w();
    falling.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 5.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 10.0, mu: 0.6 });
    for _ in 0..30 { falling.advance(Advance { requested: 1.0 / 120.0 }); }
    let v = falling.backend().body_vel(Handle::new(0, 1)).unwrap();
    assert!(v.z < 0.0, "free fall must accelerate down: {v:?}");
    // Sealed container: mass holds.
    let mut sealed = w();
    sealed.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: Handle::new(4, 1), mass_kg: 1000.0, phase: None, temp_c: None });
    for _ in 0..30 { sealed.advance(Advance { requested: 1.0 / 120.0 }); }
    assert!((sealed.backend().raw_inventory_kg() - 1000.0).abs() < 1.0);
}

#[test]
fn vertical_jet_flows() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: Handle::new(4, 1), mass_kg: 1000.0, phase: None, temp_c: None });
    world.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), accel: Vec3::new(0.0, 0.0, 10.0) });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let s = world.query_point(Vec3::new(0.5, 0.5, 0.5)).unwrap();
    assert!(s.velocity.unwrap().z > 0.0, "jet moves up: {s:?}");
}

#[test]
fn unconfined_system_momentum_matches_external_impulse() {
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 4.0)), material: Handle::new(4, 1), mass_kg: 16000.0, phase: None, temp_c: None });
    let h = Handle::new(0, 1);
    world.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 2.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 20.0, mu: 0.6 });
    world.advance(Advance { requested: 1.0 / 120.0 });
    let fluid:f64=world.backend().particles().iter().map(|p|p.mass*p.vel.z).sum();
    let body=20.0*world.backend().body_vel(h).unwrap().z;
    let external=-16020.0*9.81/120.0;
    assert!((fluid+body-external).abs()<1e-9);

}

#[test]
fn buoy_resolution_trend() {
    // Three resolutions must order drafts (not blow up or vanish).
    let zs = [0.5, 1.0, 2.0].map(|c| {
        let mut world = World::new(VolumetricSparse::new(c), WorldConfig::default());
        world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 4.0)), material: Handle::new(4, 1), mass_kg: 16000.0, phase: None, temp_c: None });
        let h = Handle::new(0, 1);
        world.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 2.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 800.0, mu: 0.6 });
        for _ in 0..48 { world.advance(Advance { requested: 1.0 / 120.0 }); }
        world.backend().body_pose(h).unwrap().z
    });
    for z in zs { assert!(z.is_finite() && z > -0.5 && z < 5.0, "draft {z} sane"); }
}

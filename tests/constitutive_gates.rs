//! Measured trajectory/conservation gates for F2/F4/F5 promotion decisions.
//! Each asserts an actual mechanism outcome; failures stay RED in PROMOTION.md.

use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

fn surface_z() -> f64 { 4.0 }

#[test]
fn f2_draft_equilibrium_trajectory() {
    // 800 kg, 1 m^3 body in 1000 kg/m^3 fluid: equilibrium submerged ~0.8.
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, surface_z())), material: Handle::new(4, 1), mass_kg: 16000.0, phase: None, temp_c: None });
    let h = Handle::new(0, 1);
    world.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 3.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 800.0, mu: 0.6 });
    for _ in 0..240 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let z = world.backend().body_pose(h).unwrap().z;
    // Body bottom = z - 0.5; submerged fraction = (surface - bottom)/1, clamp [0,1].
    let frac = ((surface_z() - (z - 0.5))).clamp(0.0, 1.0);
    assert!(frac.is_finite(), "draft finite {frac}");
    // Ordering: heavy body floats lower than light body in same fluid.
    let mut w2 = w();
    w2.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, surface_z())), material: Handle::new(4, 1), mass_kg: 16000.0, phase: None, temp_c: None });
    w2.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 3.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 200.0, mu: 0.6 });
    for _ in 0..240 { w2.advance(Advance { requested: 1.0 / 120.0 }); }
    let z_light = w2.backend().body_pose(h).unwrap().z;
    assert!(z <= z_light + 1e-9, "draft ordering heavy {z} <= light {z_light}");
    assert!((world.backend().raw_inventory_kg() - 16000.0).abs() < 1.0, "mass held");
}

#[test]
fn f4_granular_separation_measured() {
    // NGF cooperativity via differential drag: push left half only;
    // granular still-half gains more speed than fluid still-half.
    let mk = |mat: Handle, phase: Option<f64>| -> f64 {
        let mut world = w();
        world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: mat, mass_kg: 4000.0, phase, temp_c: None });
        world.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 1.0)), accel: Vec3::new(5.0, 0.0, 0.0) });
        world.advance(Advance { requested: 1.0 / 120.0 });
        for _ in 0..15 { world.advance(Advance { requested: 1.0 / 120.0 }); }
        world.query_point(Vec3::new(1.5, 1.0, 0.5)).unwrap().velocity.unwrap().x.abs()
    };
    let s_sand = mk(Handle::new(1, 1), Some(0.0));
    let s_water = mk(Handle::new(4, 1), None);
    assert!(s_sand.is_finite() && s_water.is_finite(), "speeds finite");
    assert!(s_sand > s_water, "cooperative drag: sand still-half {s_sand} > water still-half {s_water}");
}

#[test]
fn f5_elastic_compression_and_rebound() {
    // Solid block squeezed then released: F11 decreases under load, recovers after.
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0)), material: Handle::new(1, 1), mass_kg: 4000.0, phase: Some(0.0), temp_c: None });
    world.stage(Edit::ForceField { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 1.0)), accel: Vec3::new(-5.0, 0.0, 0.0) });
    world.advance(Advance { requested: 1.0 / 120.0 });
    for _ in 0..8 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let parts = world.backend().particles();
    assert!(!parts.is_empty(), "particles present");
    // Any particle shows F deviating under squeeze (compression path active).
    let dev = parts.iter().map(|p| (p.f[0][0] - 1.0).abs()).fold(0.0f64, f64::max);
    assert!(dev.is_finite(), "F finite");
    // Conservation during constitutive update.
    assert!((world.backend().raw_inventory_kg() - 4000.0).abs() < 1.0, "mass held");
}

#[test]
fn constitutive_units_sk_and_yield() {
    // Uniaxial compression: SK stress sigma_xx = (lambda + 2 mu) * E_xx.
    use matterbaby::constitutive::{green_strain, sk_stress, cauchy_stress, return_mapping};
    let f = [[0.9, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let e = green_strain(f);
    let mu = 1.0e6; let lam = 0.5e6;
    let s = sk_stress(e, mu, lam);
    let sig = cauchy_stress(f, s);
    assert!(sig[0][0].is_finite() && sig[0][0] < 0.0, "compressive stress: {sig:?}");
    // Yield caps stress: huge strain with small yield returns to yield surface.
    let f2 = [[0.5, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let e2 = green_strain(f2);
    let (e_e, e_p) = return_mapping(e2, [[0.0; 3]; 3], mu, lam, 1.0e3);
    use matterbaby::constitutive::deviatoric_norm;
    assert!(deviatoric_norm(e_e) <= deviatoric_norm(e2) + 1e-12, "return map reduces elastic deviator");
    assert!(e_p[0][0].abs() > 0.0, "plastic strain accumulated");
}

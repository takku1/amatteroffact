//! Runner contracts and kinematic checks.
use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::experiment::{Experiment, Verdict};

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn empty_projection_has_zero_residual() {
    let mut v = VolumetricSparse::new(1.0);
    assert_eq!(v.project(1.0 / 120.0), 0.0);
}

#[test]
fn runner_marks_unsupported_never_green() {
    let mut exp = Experiment { name: "gas".into(), commit: String::new(), resolution_m: 1.0, dt: 0.01, criteria: vec![], measurements: vec![], series: vec![], verdict: Some(Verdict::Unsupported), note: "gas dynamics unsupported".into() };
    exp.judge();
    assert_eq!(exp.verdict, Some(Verdict::Unsupported));
}

#[test]
fn rigid_freefall_time_refinement_at_equal_duration() {
    let mk = |steps: usize| -> f64 {
        let dt = 1.0 / (12 * steps) as f64;
        let mut world = w();
        let h = Handle::new(0, 1);
        world.stage(Edit::SpawnBody { pose: Vec3::new(0.5, 0.5, 3.0), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: 10.0, mu: 0.6 });
        for _ in 0..steps { world.advance(Advance { requested: dt }); }
        assert!((world.time() - 1.0 / 12.0).abs() < 1e-12);
        world.backend().body_pose(h).unwrap().z
    };
    let exact = 3.0 - 0.5 * 9.81 / 144.0;
    let coarse = (mk(10) - exact).abs();
    let fine = (mk(20) - exact).abs();
    assert!(coarse < 0.002 && fine <= 0.51 * coarse + 1e-12, "{coarse} -> {fine}");
}

#[test]
fn subcell_transport_tracks_single_point() {
    let mut world = w();
    world.backend_mut().set_gravity(Vec3::ZERO);
    let region = Aabb::new(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0));
    world.stage(Edit::AddMatter { region, material: Handle::new(1, 1), mass_kg: 1000.0, phase: None, temp_c: None });
    world.stage(Edit::ForceField { region, accel: Vec3::new(1.0, 0.0, 0.0) });
    let dt = 1.0 / 120.0;
    world.advance(Advance {requested: dt});
    let first = world.backend().particles()[0].pos;
    for step in 1..=10 {
        world.advance(Advance {requested: dt});
        let points = world.backend().particles();
        assert_eq!(points.len(), 1);
        let expected = first.add(Vec3::new(step as f64 * dt * dt, 0.0, 0.0));
        assert!(points[0].pos.sub(expected).norm() < 1e-10);
    }
}

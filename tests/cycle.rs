//! Long free fall, transfer, and pose regressions.
use matterbaby::{Aabb, Handle, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

use matterbaby::particles::{evolve_f, p2g, total_momentum, Particle};

fn w() -> World<VolumetricSparse> { World::new(VolumetricSparse::new(1.0), WorldConfig::default()) }

#[test]
fn f_evolution_and_scattered_momentum() {
    let f0 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let grad = [[0.1, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
    let f1 = evolve_f(f0, grad, 0.1);
    assert!((f1[0][0] - 1.01).abs() < 1e-12);
    let mut p1 = Particle::new(1.0, Vec3::new(0.5, 0.5, 0.5), Vec3::new(1.0, 2.0, 3.0)); p1.f = f1;
    let ps = vec![p1];
    let grid = p2g(&ps, 1.0);
    let g = total_momentum(&grid);
    assert!((g.x - 1.0).abs() < 1e-9 && (g.y - 2.0).abs() < 1e-9 && (g.z - 3.0).abs() < 1e-9);
}

#[test]
fn unconfined_freefall_8000_steps() {
    // Actual long gate: 8000 steps at 1/120 = 66.7 s sim. Runs in test time (~10s at low res).
    let mut world = w();
    world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)), material: Handle::new(4, 1), mass_kg: 1000.0, phase: None, temp_c: None });
    for _ in 0..8000 { world.advance(Advance { requested: 1.0 / 120.0 }); }
    let elapsed = 8000.0 / 120.0;
    assert!((world.time() - elapsed).abs() < 1e-9);
    assert!((world.backend().raw_inventory_kg() - 1000.0).abs() < 1e-8);
    let g = world.backend().gravity();
    assert!(g.norm() > 0.0);
    let p = &world.backend().particles()[0];
    let v = g.scale(elapsed);
    let x = Vec3::new(0.5,0.5,0.5).add(v.scale(0.5 * elapsed));
    assert!(p.vel.sub(v).norm() < 1e-7, "v={:?}", p.vel);
    // First order symplectic Euler accumulates |g| T dt / 2 position error.
    assert!(p.pos.sub(x).norm() <= v.norm()/240.0 + 1e-6, "x={:?}", p.pos);
}

#[test]
fn heavier_body_no_higher_after_48_steps() {
    // REWRITTEN 2026-12-26 (buoyancy coupling): the original asserted an
    // instantaneous ordering after 48 steps in an UNCONTAINED pool. With
    // no body-fluid coupling both bodies free-fell identically and it
    // passed by equality. With real Archimedes coupling the transient
    // oscillates and an instantaneous ordering in a dispersing pool is
    // not a physical invariant (measured: heavy body momentarily higher
    // during buoyant overshoot). The invariant physics guarantees is
    // the EQUILIBRIUM ordering, so the apparatus gains the liquid_box
    // tank and the assertion samples the settled mean over the final
    // second. Name kept for regression continuity; the 48-step
    // transient claim is retired.
    let z = |kg: f64| -> f64 {
        let mut world = w();
        world.backend_mut().set_liquid_box(Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0))).unwrap();
        world.stage(Edit::AddMatter { region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)), material: Handle::new(4, 1), mass_kg: 8000.0, phase: None, temp_c: None });
        let h = Handle::new(0, 1);
        world.stage(Edit::SpawnBody { pose: Vec3::new(1.0, 1.0, 2.5), size: Vec3::new(1.0, 1.0, 1.0), mass_kg: kg, mu: 0.6 });
        let mut tail = vec![];
        for i in 0..480 {
            world.advance(Advance { requested: 1.0 / 120.0 });
            if i >= 360 { tail.push(world.backend().body_pose(h).unwrap().z); }
        }
        tail.iter().sum::<f64>() / tail.len() as f64
    };
    let zl = z(5.0); let zh = z(50.0);
    assert!(zh <= zl, "equilibrium ordering: heavy {zh} <= light {zl}");
}

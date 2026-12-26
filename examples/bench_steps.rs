//! Step-cost benchmark (N8): wall time per step vs particle
//! count for the two production paths - elastic MPM
//! (step_mpm) and the liquid projection (full step in a
//! liquid box). Run: cargo run --release --example bench_steps
//! Results are recorded in research/performance.md; this is a
//! measurement harness, not a test.

use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::{Aabb, Backend, Edit, Handle, Vec3};
use std::time::Instant;

fn fill(v: &mut VolumetricSparse, wire: u32, side_m: f64, rho: f64) {
    let region = Aabb::new(Vec3::ZERO, Vec3::new(side_m, side_m, side_m));
    let mass = rho * side_m * side_m * side_m;
    v.apply_edit(&Edit::AddMatter {
        region,
        material: Handle::new(wire, 1),
        mass_kg: mass,
        phase: None,
        temp_c: None,
    })
    .unwrap();
}

fn main() {
    println!("matterbaby step-cost benchmark (release)");
    for target in [1_000f64, 4_000.0, 16_000.0, 64_000.0] {
        let mut v = VolumetricSparse::new(0.3);
        v.set_gravity(Vec3::ZERO);
        fill(&mut v, 1, target.cbrt() * 0.3, 1600.0);
        let n = v.particle_count();
        for _ in 0..3 {
            v.step_mpm(1.0 / 240.0);
        }
        let t0 = Instant::now();
        let steps = 20;
        for _ in 0..steps {
            v.step_mpm(1.0 / 240.0);
        }
        let ms = t0.elapsed().as_secs_f64() * 1000.0 / steps as f64;
        println!("elastic MPM   n={n:6}  {ms:9.2} ms/step  {:7.2} us/particle/step", ms * 1000.0 / n as f64);
    }
    for target in [1_000f64, 4_000.0, 16_000.0, 64_000.0] {
        let mut v = VolumetricSparse::new(0.25);
        // liquid-box bounds must be grid-aligned: whole cells
        let side_m = target.cbrt().ceil() * 0.25;
        v.set_liquid_box(Aabb::new(
            Vec3::ZERO,
            Vec3::new(side_m * 2.0, side_m, side_m),
        ))
        .unwrap();
        fill(&mut v, 4, side_m, 1000.0);
        let n = v.particle_count();
        for _ in 0..3 {
            Backend::step(&mut v, 1.0 / 240.0).unwrap();
        }
        let t0 = Instant::now();
        let steps = 20;
        for _ in 0..steps {
            Backend::step(&mut v, 1.0 / 240.0).unwrap();
        }
        let ms = t0.elapsed().as_secs_f64() * 1000.0 / steps as f64;
        println!("liquid proj   n={n:6}  {ms:9.2} ms/step  {:7.2} us/particle/step", ms * 1000.0 / n as f64);
    }
}

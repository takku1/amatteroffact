//! A step taken apart: what each pass does.
use matter::*;

fn block(gpu: &Gpu, tonnes_per_m2: f32) -> World {
    let mut h = [0; LAYERS]; h[SAND] = units(1.0);
    let mut w = World::new(gpu, Params::new(64, 64, 0.1), &vec![Column { rock: units(0.5), h, kind: 0 }; 64 * 64]);
    w.place(gpu, &[Thing::new([3.2, 3.2], 1.5, [0.5, 0.5], tonnes_per_m2 * 250.0)]); w
}

/// The backend is part of the test set-up, so it is looked at and not taken on trust.
#[test]
fn it_runs_on_the_backend_it_should() {
    let name = Gpu::new().name; println!("{name}"); assert!(name.contains("Vulkan") || name.contains("Metal") || std::env::var("WGPU_BACKEND").is_ok(), "{name}");
}

#[test]
fn pass_by_pass_is_the_same_step() {
    let gpu = Gpu::new(); let (a, b) = (block(&gpu, 2.0), block(&gpu, 2.0)); let mut names = vec![];
    a.run(&gpu, &[], &[], 40); for _ in 0..40 { names.clear(); b.step_by_step(&gpu, |n| names.push(n.to_string())); }
    assert!(["press", "drive", "friction", "commit"].iter().all(|n| names.iter().any(|m| m == n)));
    let (on, bears) = (a.loads(&gpu).iter().sum::<f32>() * 0.01 * a.params.g, a.things(&gpu)[0].bears); assert!(bears > 0.0 && (on - bears).abs() < 0.01 * bears, "{on} N on the ground, {bears} N carried");
    assert_eq!(bytemuck::cast_slice::<_, u8>(&a.columns(&gpu)), bytemuck::cast_slice::<_, u8>(&b.columns(&gpu)));
}

/// Known fault, docs/current/12: a block on sand that holds it goes on falling out of sight. Its reported height is right,
/// but the spring under it carries a fraction of its weight, and the rest speeds it up. Do not loosen; it must pass.
#[ignore]
#[test]
fn a_block_at_rest_is_carried_whole() {
    let gpu = Gpu::new(); let w = block(&gpu, 4.0); w.run(&gpu, &[], &[], 120); let t = w.things(&gpu)[0]; let weight = t.mass * 9.81;
    println!("after 1 s: height {:.3} m, hidden fall {:.3} m at {:.2} m/s, carried {:.0} of {weight:.0} N", t.height(), t.give, t.speed[2], t.bears);
    assert!((t.bears - weight).abs() < 0.02 * weight && t.speed[2].abs() < 0.02 && t.give < 0.05);
}

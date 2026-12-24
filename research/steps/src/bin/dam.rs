//! The engine itself against Ritter's exact dam: a wall of water let go on dry, smooth ground, along x, at ever smaller steps.
//! Prints how far the water ran where it is 2 cm, 1% and 5% of the depth deep, over exact, and the share of water misplaced.
use matter::*;
fn main() {
    let gpu = Gpu::new();
    println!("{}\ndepth  step    cut off   2 cm    1%    5%   misplaced   mass", gpu.name);
    for deep in [1.0f64, 5.0, 20.0, 80.0] {
        for finer in [1u32, 2, 4, 8, 16] {
            let mut p = Params::new(1024, 16, 0.25);
            p.dt = 1.0 / 120.0 / finer as f32;
            p.mats[WATER].manning = 0.0;
            let cols: Vec<Column> = (0..1024 * 16)
                .map(|i| {
                    let mut h = [0; LAYERS];
                    if i % 1024 < 512 {
                        h[WATER] = units(deep);
                    }
                    Column { rock: 0, h, kind: 0 }
                })
                .collect();
            let w = World::new(&gpu, p, &cols);
            let before = w.mass(&gpu);
            let c = (9.81 * deep).sqrt();
            let steps = ((40.0 / c).min(4.0) * 120.0).round() as u32 * finer; // the wave back has run 40 m
            let t = steps as f64 * p.dt as f64;
            let cap = 0.5 * p.dx / p.dt;
            let mut cut = 0; // samples in which some speed stands at the limit
            for _ in 0..10 {
                w.run(&gpu, &[], &[], steps / 10);
                cut += w.speeds(&gpu).iter().any(|v| v[0][WATER].abs() > 0.99 * cap) as u32;
            }
            w.run(&gpu, &[], &[], steps - steps / 10 * 10);
            let h: Vec<f64> = w.columns(&gpu)[1024 * 8..1024 * 9].iter().map(|c| metres(c.h[WATER])).collect();
            let far = |d: f64| {
                ((0..1024).rev().find(|&i| h[i] > d).unwrap() as f64 - 511.0) * 0.25 / ((2.0 * c - 3.0 * (9.81 * d).sqrt()) * t)
            };
            let exact = |i: usize| {
                let s = (i as f64 - 511.5) * 0.25 / t;
                if s < -c {
                    deep
                } else if s > 2.0 * c {
                    0.0
                } else {
                    (2.0 * c - s).powi(2) / (9.0 * 9.81)
                }
            };
            let off = (0..1024).map(|i| (h[i] - exact(i)).abs()).sum::<f64>() * 0.125 / (8.0 / 27.0 * c * deep * t) * 100.0;
            println!(
                "{deep:4} m  1/{:<5} {cut:2}/10  {:6.2} {:6.2} {:6.2} {off:8.1}%   {}",
                120 * finer,
                far(0.02),
                far(0.01 * deep),
                far(0.05 * deep),
                w.mass(&gpu) - before
            );
        }
    }
}

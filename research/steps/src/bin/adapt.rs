//! One step for the whole world, sized from its fastest moving tile, against the usual step: time on the GPU,
//! and matter misplaced against a run at an eighth of the step. The engine is used as it is. The steps are chosen first and
//! then run again without a pause: choosing them here stops the GPU, which then lowers its clock and spoils the time.
use matter::*;
const N: usize = 512;
/// Largest stable step, s. Tiles that move and their neighbours count; if nothing moves, all of them do.
fn allowed(p: &Params, c: &[Column], v: &[[[f32; LAYERS]; 2]]) -> f64 {
    let t = N / 16;
    let (mut need, mut moves) = (vec![0f64; t * t], vec![false; t * t]);
    for (i, (c, v)) in c.iter().zip(v).enumerate() {
        let k = i / N / 16 * t + i % N / 16;
        let u = v.iter().flatten().fold(0f32, |a, b| a.max(b.abs())) as f64;
        let deep: f64 = c.h.iter().map(|&h| metres(h)).sum();
        need[k] = need[k].max(((u + 1.4142 * (p.g as f64 * deep).sqrt()) / 0.7).max(u / 0.5));
        moves[k] |= u > 1e-3;
    }
    let still = !moves.iter().any(|m| *m);
    let near = |k: usize| still || (0..t * t).any(|j| moves[j] && (j / t).abs_diff(k / t) <= 1 && (j % t).abs_diff(k % t) <= 1);
    p.dx as f64 / (0..t * t).filter(|&k| near(k)).map(|k| need[k]).fold(1e-9, f64::max)
}
struct Out {
    h: Vec<f64>,
    plan: Vec<(f32, u32)>,
}
fn go(gpu: &Gpu, p: Params, cols: &[Column], end: f64, most: Option<f64>, finer: u32) -> Out {
    let mut w = World::new(gpu, p, cols);
    let usual = p.dt as f64;
    let (mut left, mut plan) = (end, vec![]);
    while left > 1e-7 {
        let dt = match most {
            Some(m) => allowed(&p, &w.columns(gpu), &w.speeds(gpu)).min(m * usual),
            None => usual / finer as f64,
        };
        let n = ((left / dt - 1e-6).ceil() as u32).clamp(1, 4);
        let dt = dt.min(left / n as f64);
        w.set(gpu, Params { dt: dt as f32, ..p });
        w.run(gpu, &[], &[], n);
        plan.push((dt as f32, n));
        left -= n as f64 * dt;
    }
    gpu.wait();
    Out { h: w.columns(gpu).iter().map(|c| c.h.iter().map(|&h| metres(h)).sum()).collect(), plan }
}
/// The same steps again without a pause, ms: middle of five. The GPU is first kept busy for a while, so its clock is up.
fn time(gpu: &Gpu, p: Params, cols: &[Column], plan: &[(f32, u32)]) -> f64 {
    let hot = World::new(gpu, p, cols);
    let mut t: Vec<f64> = (0..5)
        .map(|_| {
            let mut all: Vec<World> = (0..4).map(|_| World::new(gpu, p, cols)).collect();
            hot.run(gpu, &[], &[], 1500);
            gpu.wait();
            let start = std::time::Instant::now();
            for w in &mut all {
                for &(dt, n) in plan {
                    w.set(gpu, Params { dt, ..p });
                    w.run(gpu, &[], &[], n);
                }
            }
            gpu.wait();
            start.elapsed().as_secs_f64() * 1e3 / 4.0
        })
        .collect();
    t.sort_by(f64::total_cmp);
    t[2]
}
fn main() {
    let gpu = Gpu::new();
    println!("{}\n{:44} {:26} {:>6} {:>8} {:>10} {:>9}", gpu.name, "case", "way", "steps", "ms", "misplaced", "worst m");
    let r = |x: f64, y: f64, a: f64, b: f64| (x - a).hypot(y - b);
    type F = Box<dyn Fn(f64, f64) -> (f64, usize, f64)>; // rock, layer, depth
    let cases: Vec<(&str, f32, f64, F)> = vec![
        (
            "shallow: 1 m let go on 0.2 m",
            0.25,
            6.0,
            Box::new(move |x, y| (0.0, WATER, if r(x, y, 61.3, 67.7) < 20.0 { 1.0 } else { 0.2 })),
        ),
        (
            "deep: 20 m let go on 0.5 m",
            0.25,
            2.0,
            Box::new(move |x, y| (0.0, WATER, if r(x, y, 61.3, 67.7) < 20.0 { 20.0 } else { 0.5 })),
        ),
        (
            "lake of 20 m with a shelf at 45 degrees",
            0.25,
            2.5,
            Box::new(move |x, y| {
                let z = if x + y < 128.0 { 0.0 } else { 19.5 };
                (z, WATER, 20.0 - z + 0.3 * (-(r(x, y, 45.0, 45.0) / 4.0).powi(2)).exp())
            }),
        ),
        (
            "a wave down a rough slope",
            0.25,
            6.0,
            Box::new(move |x, y| {
                (
                    14.0 - 0.1 * x + 0.3 * (x * 0.7).sin() * (y * 0.5).cos(),
                    WATER,
                    if r(x, y, 20.0, 64.0) < 14.0 { 3.0 } else { 0.0 },
                )
            }),
        ),
        ("dry sand, 6 m, falls", 0.25, 3.0, Box::new(move |x, y| (0.0, SAND, if r(x, y, 61.3, 67.7) < 8.0 { 6.0 } else { 0.0 }))),
        (
            "mud, 3 m, slides down a slope",
            0.25,
            4.0,
            Box::new(move |x, y| (26.0 - 0.2 * x, MUD, if r(x, y, 40.0, 64.0) < 12.0 { 3.0 } else { 0.0 })),
        ),
    ];
    for (name, dx, end, f) in cases {
        let p = Params::new(N as u32, N as u32, dx);
        let cols: Vec<Column> = (0..N * N)
            .map(|i| {
                let (z, k, d) = f(((i % N) as f64 + 0.5) * dx as f64, ((i / N) as f64 + 0.5) * dx as f64);
                let mut h = [0; LAYERS];
                h[k] = units(d);
                Column { rock: units(z), h, kind: 0 }
            })
            .collect();
        let best = go(&gpu, p, &cols, end, None, 8);
        let start: Vec<f64> = cols.iter().map(|c| c.h.iter().map(|&h| metres(h)).sum()).collect();
        let moved: f64 = best.h.iter().zip(&start).map(|(a, b)| (a - b).abs()).sum();
        for (way, most, finer) in [
            ("usual step", None, 1),
            ("half the usual step", None, 2),
            ("sized, up to 1x", Some(1.0), 1),
            ("sized, up to 2x", Some(2.0), 1),
            ("sized, up to 4x", Some(4.0), 1),
        ] {
            let o = go(&gpu, p, &cols, end, most, finer);
            let d: Vec<f64> = o.h.iter().zip(&best.h).map(|(a, b)| (a - b).abs()).collect();
            println!(
                "{name:44} {way:26} {:6} {:8.1} {:9.2}% {:9.3}",
                o.plan.iter().map(|x| x.1).sum::<u32>(),
                time(&gpu, p, &cols, &o.plan),
                d.iter().sum::<f64>() / moved * 100.0,
                d.iter().fold(0.0, |a: f64, b| a.max(*b))
            );
        }
    }
}

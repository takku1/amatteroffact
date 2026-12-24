//! `matter bench` times worlds of up to 16.8 million columns.
//! `matter profile` times every GPU pass of a step.
//! `matter island [folder]` runs every material in one scene and saves pictures.
//! `matter experiments [folder] [name] [finer]` runs the experiments and saves raw states and records, `finer` times finer in time than usual; `tools/experiments/atlas.py` draws them.

mod experiments;

use matter::*;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let gpu = Gpu::new();
    println!("{}", gpu.name);
    match args.first().map(String::as_str) {
        Some("bench") => bench(&gpu),
        Some("profile") => profile(&gpu),
        Some("island") => island(&gpu, args.get(1).map_or(".", |s| s)),
        Some("experiments") => experiments::run(&gpu, args.get(1).map_or("target/experiments", |s| s), args.get(2).map(String::as_str), args.get(3).map_or(1, |s| s.parse().expect("how many times finer"))),
        _ => println!("usage: matter bench | matter profile | matter island [folder] | matter experiments [folder] [name] [finer]"),
    }
}

/// Median milliseconds per step over nine batches.
fn time(gpu: &Gpu, w: &World, every: &[&Edits]) -> f64 {
    w.run(gpu, &[], every, 96);
    gpu.wait();
    let mut t: Vec<f64> = (0..9).map(|_| { let s = Instant::now(); w.run(gpu, &[], every, 32); gpu.wait(); s.elapsed().as_secs_f64() * 1e3 / 32.0 }).collect();
    t.sort_by(f64::total_cmp);
    t[4]
}

/// Two worlds: a million busy columns, and 1 km2 with 1.1 million awake, none awake, and with 64 things walking on it.
fn profile(gpu: &Gpu) {
    let busy = { let n = 1024u32; let mut p = Params::new(n, n, 0.1); p.rest[0] = u32::MAX;
        World::new(gpu, p, &(0..n * n).map(|i| { let (x, y) = ((i % n) as f64 * 0.1, (i / n) as f64 * 0.1); let b = 0.2 * (x * 0.9).sin() * (y * 0.7).cos();
            Column { rock: units(1.0 + b), h: [0.1, 0.3 + b, 0.2, 0.2, 0.5 - b, 0.2].map(units), kind: 0 } }).collect::<Vec<_>>()) };
    let n = 4096u32;
    let mut big = World::new(gpu, Params::new(n, n, 0.25), &vec![Column { rock: units(1.0), h: [0.1, 0.3, 0.2, 0.0, 0.5, 0.0].map(units), kind: 0 }; (n * n) as usize]);
    let poke = big.edits(gpu, &(0..4096).map(|i| Edit::new((i / 64 * SIDE + 8) * n + i % 64 * SIDE + 8)).collect::<Vec<_>>());
    for (name, every) in [("1.0 M columns, all six layers moving", vec![]), ("16.8 M columns, 1.1 M awake", vec![&poke]), ("16.8 M columns, asleep", vec![]), ("16.8 M columns, 64 things wading", vec![])] {
        if name.contains("things") { big.place(gpu, &(0..64).map(|i| Thing { push: [300.0, 0.0, 0.0], ..Thing::new([(i % 8) as f32 * 100.0 + 50.0, (i / 8) as f32 * 100.0 + 50.0], 2.1, [0.5, 0.5], 80.0) }).collect::<Vec<_>>()); }
        let w = if name.starts_with("1.0") { &busy } else { &big };
        w.run(gpu, &[], &every, 192);
        gpu.wait();
        let mut t = w.profile(gpu, &every, 640);
        t.push(("TOTAL", (0..640).map(|i| t.iter().map(|p| p.1[i]).sum()).collect()));
        println!("{name}: ms per step, fastest 5% / median / 95% / 99% / worst of 640");
        for (pass, mut v) in t { v.sort_by(f64::total_cmp); println!("  {pass:9} {:.4} / {:.4} / {:.4} / {:.4} / {:.4}", v[32], v[320], v[608], v[633], v[639]); }
    }
}

fn bench(gpu: &Gpu) {
    println!("all seven materials in every column, every tile awake and moving");
    for n in [512u32, 1024, 2048] {
        let mut p = Params::new(n, n, 0.1);
        p.rest[0] = u32::MAX;
        let start: Vec<Column> = (0..n * n).map(|i| { let (x, y) = ((i % n) as f64 * 0.1, (i / n) as f64 * 0.1);
            let b = 0.2 * (x * 0.9).sin() * (y * 0.7).cos();
            Column { rock: units(1.0 + b), h: [0.1, 0.3 + b, 0.2, 0.2, 0.5 - b, 0.2].map(units), kind: 0 } }).collect();
        println!("  {n} x {n}: {:.3} ms per step", time(gpu, &World::new(gpu, p, &start), &[]));
    }
    println!("same materials, one block of the world kept awake, the rest asleep");
    for n in [1024u32, 2048, 4096] {
        let p = Params::new(n, n, 0.25);
        let w = World::new(gpu, p, &vec![Column { rock: units(1.0), h: [0.1, 0.3, 0.2, 0.0, 0.5, 0.0].map(units), kind: 0 }; (n * n) as usize]);
        for side in [0u32, 8, 16, 32, 64] {
            let poke = w.edits(gpu, &(0..(side * side).max(1)).map(|i| Edit::new((i / side.max(1) * SIDE + 8) * n + i % side.max(1) * SIDE + 8)).collect::<Vec<_>>());
            let ms = if side == 0 { time(gpu, &w, &[]) } else { time(gpu, &w, &[&poke]) };
            let a = w.awake(gpu);
            println!("  {:.1} M columns ({:.2} km2): {ms:.3} ms per step, {a} of {} tiles awake", (n * n) as f64 / 1e6, (n as f64 * 0.25 / 1e3).powi(2), (n / SIDE).pow(2));
        }
    }
}

fn island(gpu: &Gpu, folder: &str) {
    let n = 256u32;
    let mut p = Params::new(n, n, 0.25);
    (p.sun_w, p.air_c) = (800.0, 5.0);
    let start: Vec<Column> = (0..n * n).map(|i| {
        let (x, y) = ((i % n) as f64 * 0.25 - 32.0, (i / n) as f64 * 0.25 - 32.0);
        let r = x.hypot(y);
        let cliff = x < -14.0 && x > -22.0 && y.abs() < 10.0;
        let rock = 2.0 + if cliff { 7.0 } else { 12.0 * (-(r / 13.0).powi(2)).exp() } + 0.3 * (x * 0.8).sin() * (y * 0.6).cos();
        let mut h = [0.0; LAYERS];
        if !cliff { h[SAND] = if r > 17.0 { 0.8 } else { 0.0 }; }
        if y > 14.0 && r < 24.0 && !cliff { h[MUD] = 0.3; }
        if r < 11.0 && r > 2.0 { h[SNOW] = 0.6; }
        let top = rock + h[SAND] + h[MUD];
        h[WATER] = (4.0f64 - top).max(0.0);
        Column { rock: units(rock), h: h.map(units), kind: if cliff { 3 } else { 0 } }
    }).collect();
    let w = World::new(gpu, p, &start);
    let (m, h) = (w.mass(gpu), w.heat_book(gpu));
    // 2 m3/s of lava from a 1 m vent at the top.
    let vent = w.edits(gpu, &(0..16).map(|i| Edit::new((126 + i / 4) * n + 126 + i % 4).with(LAVA, 2.0 / 120.0)).collect::<Vec<_>>());
    save(gpu, &w, &format!("{folder}/island-1-start.png"));
    for (name, seconds) in [("island-2-lava.png", 20), ("island-3-later.png", 100)] {
        let s = Instant::now();
        w.run(gpu, &[], &[&vent], seconds * 120);
        gpu.wait();
        let took = s.elapsed().as_secs_f64();
        save(gpu, &w, &format!("{folder}/{name}"));
        println!("{seconds} s simulated in {took:.1} s, {} of 256 tiles awake", w.awake(gpu));
    }
    let (l, c) = (w.ledger(gpu), w.columns(gpu));
    let vol = |k: usize| c.iter().map(|c| c.h[k] as i64).sum::<i64>() as f64 * 6.25e-8;
    println!("m3 on hand: rubble {:.1}, sand {:.1}, mud {:.1}, lava {:.1}, water {:.1}, snow {:.1}", vol(0), vol(1), vol(2), vol(3), vol(4), vol(5));
    println!("m3 changed: {:.1} lava to rock, {:.1} snow to water, {:.2} water to steam, {:.1} rock to rubble", l.frozen as f64 * 6.25e-7, l.melted as f64 * 6.25e-6, l.steam as f64 * 6.25e-6, l.cracked as f64 * 6.25e-8);
    println!("mass book off by {}, heat book off by {}", w.mass(gpu) - m, w.heat_book(gpu) - h);
}

/// Top-down picture, lit from the upper left; four pixels per column.
fn save(gpu: &Gpu, w: &World, path: &str) {
    let (c, q, n) = (w.columns(gpu), w.held(gpu), w.params.size[0]);
    let top = |x: u32, y: u32| { let c = &c[(y.min(n - 1) * n + x.min(n - 1)) as usize]; metres(c.rock + c.h.iter().sum::<i32>()) };
    let img = image::RgbImage::from_fn(n * 4, n * 4, |px, py| {
        let (x, y) = (px / 4, py / 4);
        let i = (y * n + x) as usize;
        let mut rgb = if c[i].kind == 3 { [150.0, 105.0, 85.0] } else { [95.0, 92.0, 95.0] };
        let hot = lava_c(&w.params, c[i].h[LAVA], q[i][HOT]);
        let glow = ((hot - 1000.0) / 150.0).clamp(0.0, 1.0);
        let paint = [([135.0, 120.0, 110.0], 0.05), ([222.0, 196.0, 135.0], 0.03), ([98.0, 70.0, 45.0], 0.03), ([200.0 + 55.0 * glow, 40.0 + 150.0 * glow, 20.0], 0.02), ([40.0, 105.0, 165.0], 0.5), ([245.0, 248.0, 255.0], 0.05)];
        for (k, (ink, full)) in paint.iter().enumerate() {
            let a = (metres(c[i].h[k]) / full).min(if k == WATER { 0.85 } else { 1.0 });
            for j in 0..3 { rgb[j] += (ink[j] - rgb[j]) * a; }
        }
        let (gx, gy) = ((top(x + 1, y) - top(x.saturating_sub(1), y)) / 0.5, (top(x, y + 1) - top(x, y.saturating_sub(1))) / 0.5);
        let light = ((0.5 * gx + 0.5 * gy + 0.7) / (1.0 + gx * gx + gy * gy).sqrt() / 0.7).clamp(0.35, 1.25);
        let light = if c[i].h[LAVA] > 20_000 { 1.0 } else { light };
        image::Rgb(rgb.map(|v| (v * light).min(255.0) as u8))
    });
    img.save(path).expect("save picture");
}

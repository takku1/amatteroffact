//! Experiments: set the ground, the weather and what flows in, let the engine do the rest, and write down what happened.
//! Nothing here changes a law of the engine. What was expected is written before the run; `assessments.json` holds the verdict.
//! Each run saves raw states and a record. `tools/experiments/atlas.py` turns them into pictures and the atlas.

mod first;
mod lab;
mod nature;

use matter::*;
use std::time::Instant;

/// A world read back at one moment.
pub struct Shot { pub t: f64, pub c: Vec<Column>, pub q: Vec<[i32; 9]>, pub v: Vec<[[f32; LAYERS]; 2]>, pub things: Vec<Thing>, pub awake: u32 }
impl Shot {
    fn of(gpu: &Gpu, w: &World, t: f64) -> Self { Shot { t, c: w.columns(gpu), q: w.held(gpu), v: w.speeds(gpu), things: w.things(gpu), awake: w.awake(gpu) } }
    /// Everything a step starts from: columns, what they hold, face speeds, and the solid things.
    fn whole(&self) -> u64 {
        let mut d = 0xcbf29ce484222325u64;
        for part in [bytemuck::cast_slice::<_, u8>(&self.c), bytemuck::cast_slice(&self.q), bytemuck::cast_slice(&self.v), bytemuck::cast_slice(&self.things)] { for b in part { d = (d ^ *b as u64).wrapping_mul(0x100000001b3); } }
        d
    }
    /// Fastest face speed where there is matter to move, m/s.
    fn fastest(&self, wide: usize) -> f64 {
        let mut most = 0.0f64;
        for (i, v) in self.v.iter().enumerate() { for d in 0..2 { for k in 0..LAYERS { let j = i + if d == 0 { 1 } else { wide };
            if self.c[i].h[k].max(self.c.get(j).map_or(0, |c| c.h[k])) > 1000 { most = most.max(v[d][k].abs() as f64); } } } }
        most
    }
    fn motion(&self, p: &Params) -> f64 {
        let a = (p.dx as f64).powi(2);
        self.c.iter().zip(&self.v).map(|(c, v)| (0..LAYERS).map(|k| 0.5 * p.mats[k].rho as f64 * metres(c.h[k]) * a * (v[0][k].powi(2) + v[1][k].powi(2)) as f64).sum::<f64>()).sum()
    }
    fn print(&self) -> u64 { let mut h = 0xcbf29ce484222325u64; let mut eat = |b: &[u8]| for x in b { h = (h ^ *x as u64).wrapping_mul(0x100000001b3); }; eat(bytemuck::cast_slice(&self.c)); eat(bytemuck::cast_slice(&self.q)); h }
}

/// One sample of the time series: time, the experiment's own probe, motion energy (J), fastest speed (m/s), tiles awake.
pub struct Sample { pub t: f64, pub probe: f64, pub motion: f64, pub fastest: f64, pub awake: u32 }

/// How many times finer than usual the time step is, to see whether an answer depends on it.
static FINER: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
pub fn finer() -> u32 { *FINER.get_or_init(|| 1) }
pub fn params(w: u32, h: u32, dx: f32) -> Params { let mut p = Params::new(w, h, dx); p.dt /= finer() as f32; p }

/// What happens between one picture and the next. `feed` goes in once every usual step: a finer step splits the time
/// between two feeds and leaves what is fed, and when, as it was.
pub struct Stage { pub seconds: f64, pub feed: Vec<Vec<Edit>>, pub air: Option<f32>, pub push: Option<[f32; 3]>, pub set: Option<fn(&mut Params)>,
    /// Gravity swings by this share, this many times a second.
    pub shake: Option<(f32, f64)>,
    /// No picture at the end.
    pub quiet: bool }
pub fn wait(seconds: impl Into<f64>) -> Stage { Stage { seconds: seconds.into(), feed: vec![], air: None, push: None, set: None, shake: None, quiet: false } }
pub fn feed(seconds: impl Into<f64>, feed: Vec<Vec<Edit>>) -> Stage { Stage { feed, ..wait(seconds) } }

pub type Judge = Box<dyn Fn(&Params, &[Shot], &Ledger, &[Sample]) -> (String, bool)>;
pub struct Scene { pub name: &'static str, pub p: Params, pub cols: Vec<Column>, pub first: Vec<Edit>, pub things: Vec<Thing>, pub stages: Vec<Stage>, pub row: f64, pub judge: Judge }
pub fn scene(name: &'static str, p: Params, cols: Vec<Column>, stages: Vec<Stage>, row: f64, judge: Judge) -> Scene { Scene { name, p, cols, first: vec![], things: vec![], stages, row, judge } }

type Probe = Box<dyn Fn(&Params, &Shot) -> f64>;
/// A scene with its question: the field it belongs to, a title, what should happen and why, and what is measured over time.
pub struct Experiment { scene: Scene, field: &'static str, title: &'static str, expect: &'static str, probe: (&'static str, Probe) }
fn ask(scene: Scene, field: &'static str, title: &'static str, expect: &'static str, label: &'static str, probe: impl Fn(&Params, &Shot) -> f64 + 'static) -> Experiment { Experiment { scene, field, title, expect, probe: (label, Box::new(probe)) } }

fn quote(s: &str) -> String { format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', " ")) }

const SAMPLES: f64 = 60.0;
/// Steps timed one by one at the end of each sample.
const TIMED: u32 = 10;

pub fn run(gpu: &Gpu, folder: &str, only: Option<&str>, times: u32) {
    FINER.set(times.max(1)).expect("set once");
    let list: Vec<Experiment> = first::list().into_iter().chain(lab::list()).chain(nature::list()).collect();
    let (mut ran, mut surprises, mut broken) = (0, vec![], vec![]);
    for (n, e) in list.into_iter().enumerate() {
        let name = format!("{:02}-{}", n + 1, e.scene.name);
        if only.is_some_and(|o| !o.split(',').any(|o| name.contains(o))) { continue; }
        let (found, met, clean) = one(gpu, &format!("{folder}/{name}"), &name, e);
        println!("{} {name}: {found}{}", if met { "as expected" } else { "SURPRISE   " }, if clean.is_empty() { String::new() } else { format!(" [{clean}]") });
        ran += 1; if !met { surprises.push(name.clone()); } if clean.contains("BOOKS") { broken.push(name); }
    }
    println!("{ran} experiments; {} did not go as expected; {} with books that do not balance", surprises.len(), broken.len());
    if ran == 0 || !broken.is_empty() { std::process::exit(1); }
}

/// The commit this ran from, with `+` if files differ from it. A copy without git says so through `MATTER_REVISION`.
fn revision() -> String {
    let git = |a: &[&str]| std::process::Command::new("git").args(a).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    std::env::var("MATTER_REVISION").ok().or_else(|| Some(format!("{}{}", git(&["rev-parse", "HEAD"])?, if git(&["status", "--porcelain", "--", "."])?.is_empty() { "" } else { "+" }))).unwrap_or("unknown".into())
}

fn one(gpu: &Gpu, folder: &str, name: &str, e: Experiment) -> (String, bool, String) {
    std::fs::create_dir_all(folder).expect("make folder");
    for old in std::fs::read_dir(folder).unwrap().flatten() { if old.path().extension().is_some_and(|x| x == "bin") { std::fs::remove_file(old.path()).expect("clear old states"); } }
    let s = e.scene; let mut p = s.p; let g = p.g; let wide = p.size[0] as usize;
    let mut w = World::new(gpu, p, &s.cols);
    if !s.first.is_empty() { w.run(gpu, &[&w.edits(gpu, &s.first)], &[], 0); }
    if !s.things.is_empty() { w.place(gpu, &s.things); }
    let books = (w.mass(gpu), w.heat_book(gpu));
    let mut shots = vec![Shot::of(gpu, &w, 0.0)]; let mut series = vec![];
    let sample = |p: &Params, s: &Shot| Sample { t: s.t, probe: (e.probe.1)(p, s), motion: s.motion(p), fastest: s.fastest(wide), awake: s.awake };
    series.push(sample(&p, &shots[0]));
    let total: f64 = s.stages.iter().map(|s| s.seconds).sum(); let gap = total / SAMPLES;
    let (mut t, mut busy, mut steps) = (0.0, 0.0, 0u64); let mut each_step: Vec<f64> = vec![];
    let mut last = Shot::of(gpu, &w, 0.0);
    for stage in &s.stages {
        if stage.air.is_some() || stage.set.is_some() { if let Some(air) = stage.air { p.air_c = air; } if let Some(f) = stage.set { f(&mut p); } w.set(gpu, p); }
        if let Some(f) = stage.push { for i in 0..s.things.len() { w.push(gpu, i, f); } }
        let lists: Vec<Edits> = stage.feed.iter().map(|l| w.edits(gpu, l)).collect(); let every: Vec<&Edits> = lists.iter().collect();
        let parts = ((stage.seconds / gap).round() as u32).max(1); let each = finer(); let all = (stage.seconds / (p.dt * each as f32) as f64).round() as u32;
        for i in 0..parts {
            let count = (all * (i + 1) / parts - all * i / parts) * each;
            let start = Instant::now(); let mut apart = 0;
            if let Some((by, hz)) = stage.shake {
                let half = ((0.5 / hz / p.dt as f64).round() as u32).max(1); let mut done = 0;
                while done < count { let up = (done / half) % 2 == 0; w.set(gpu, Params { g: g * if up { 1.0 + by } else { 1.0 - by }, ..p }); let n = half.min(count - done); w.run(gpu, &[], &every, n); done += n; }
                w.set(gpu, p);
            } else if each > 1 && !every.is_empty() { for _ in 0..count / each { w.run(gpu, &every, &[], each); }
            } else if count > 0 {
                // A few of the steps are timed one by one. They are ordinary steps, so the outcome stays the same.
                apart = if gpu.device.features().contains(wgpu::Features::TIMESTAMP_QUERY) { count.min(TIMED) } else { 0 }; w.run(gpu, &[], &every, count - apart);
            }
            gpu.wait(); busy += start.elapsed().as_secs_f64(); steps += (count - apart) as u64;
            if apart > 0 { let passes = w.profile(gpu, &every, apart); each_step.extend((0..apart as usize).map(|i| passes.iter().map(|p| p.1[i]).sum::<f64>())); }
            t += count as f64 * p.dt as f64;
            last = Shot::of(gpu, &w, t); series.push(sample(&p, &last));
        }
        if !stage.quiet { shots.push(std::mem::replace(&mut last, Shot { t: 0.0, c: vec![], q: vec![], v: vec![], things: vec![], awake: 0 })); }
    }
    let ledger = w.ledger(gpu); let off = (w.mass(gpu) - books.0, w.heat_book(gpu) - books.1); let usage = w.usage(gpu);
    let (found, met) = (s.judge)(&p, &shots, &ledger, &series);

    // Things that should never happen, or that mean a limit of the method was reached.
    let mut odd = vec![]; let cap = 0.5 * p.dx as f64 / p.dt as f64; let peak = series.iter().map(|s| s.fastest).fold(0.0, f64::max);
    if off != (0, 0) { odd.push(format!("BOOKS off by {} and {}", off.0, off.1)); }
    if ledger.strained > 0 { odd.push(format!("{} column-steps near the largest number", ledger.strained)); }
    let limits: Vec<Limit> = w.limits(gpu).into_iter().filter(|l| l.times > 0).collect();
    if ledger.refused > 0 { odd.push(format!("{} edits refused", ledger.refused)); }
    if peak > 0.99 * cap { let n = series.iter().filter(|s| s.fastest > 0.99 * cap).count(); odd.push(format!("speed cap of {cap:.1} m/s reached in {n} of {} samples", series.len())); }
    if shots.iter().any(|s| s.c.iter().any(|c| c.rock < 0 || c.h.iter().any(|&h| h < 0))) { odd.push("negative depth".into()); }
    if shots.iter().any(|s| s.v.iter().flatten().flatten().any(|v| !v.is_finite())) { odd.push("speeds that are not numbers".into()); }

    for (i, s) in shots.iter().enumerate() {
        let mut b: Vec<u8> = vec![]; b.extend(bytemuck::cast_slice(&s.c)); b.extend(bytemuck::cast_slice(&s.q)); b.extend(bytemuck::cast_slice(&s.v));
        std::fs::write(format!("{folder}/state-{i}.bin"), b).expect("write state");
    }
    let rows: String = series.iter().map(|s| format!("{:.3},{:.6e},{:.4e},{:.4e},{}\n", s.t, s.probe, s.motion, s.fastest, s.awake)).collect();
    std::fs::write(format!("{folder}/series.csv"), format!("seconds,{},motion_J,fastest_m_s,tiles_awake\n{rows}", e.probe.0.replace(',', ";"))).expect("write series");
    let stages: Vec<String> = s.stages.iter().map(|s| format!("{{\"seconds\": {}, \"feeds\": {}, \"picture\": {}, \"air_c\": {}, \"push_N\": {}, \"shake\": {}, \"changes_material\": {}}}", s.seconds, s.feed.len(), !s.quiet,
        s.air.map_or("null".into(), |a| a.to_string()), s.push.map_or("null".into(), |a| format!("{a:?}")), s.shake.map_or("null".into(), |a| format!("[{}, {}]", a.0, a.1)), s.set.is_some())).collect();
    let things = |s: &Shot| format!("[{}]", s.things.iter().map(|t| format!("[{}, {}, {}, {}, {}, {}]", t.at[0], t.at[1], t.height(), t.half[0], t.half[1], t.mass)).collect::<Vec<_>>().join(", "));
    let record = [
        ("name", quote(name)), ("field", quote(e.field)), ("title", quote(e.title)), ("expect", quote(e.expect)), ("found", quote(&found)), ("as_expected", met.to_string()),
        ("size", format!("{:?}", p.size)), ("dx", p.dx.to_string()), ("dt", p.dt.to_string()), ("row_m", s.row.to_string()), ("probe", quote(e.probe.0)),
        ("times", format!("{:?}", shots.iter().map(|s| s.t).collect::<Vec<_>>())), ("awake", format!("{:?}", shots.iter().map(|s| s.awake).collect::<Vec<_>>())), ("things", format!("[{}]", shots.iter().map(things).collect::<Vec<_>>().join(", "))),
        ("mass_off", off.0.to_string()), ("heat_off", off.1.to_string()), ("anomalies", format!("[{}]", odd.iter().map(|o| quote(o)).collect::<Vec<_>>().join(", "))), ("ledger", quote(&format!("{ledger:?}"))),
        ("limits", format!("[{}]", limits.iter().map(|l| format!("{{\"name\": {}, \"why\": \"{:?}\", \"times\": {}, \"amount\": {:.6}, \"unit\": {}}}", quote(l.name), l.why, l.times, l.amount, quote(l.unit))).collect::<Vec<_>>().join(", "))),
        ("fastest", format!("{peak:.4}")), ("speed_cap", format!("{cap:.3}")), ("steps", steps.to_string()), ("ms_per_step", format!("{:.4}", busy * 1e3 / steps.max(1) as f64)), ("times_real", format!("{:.1}", t / busy * steps as f64 / (steps as f64 + each_step.len() as f64))),
        ("step_ms", { each_step.sort_by(f64::total_cmp); let n = each_step.len(); let at = |q: f64| each_step.get(((n as f64 * q).ceil() as usize).clamp(1, n.max(1)) - 1).map_or("null".into(), |v| format!("{v:.4}"));
            format!("{{\"timed\": {n}, \"median\": {}, \"p95\": {}, \"p99\": {}, \"worst\": {}}}", at(0.5), at(0.95), at(0.99), at(1.0)) }),
        ("bytes", w.bytes().to_string()), ("pages_used", quote(&format!("{:?}", usage.used))), ("gpu", quote(&gpu.name)), ("revision", quote(&revision())), ("shader_hash", quote(&format!("{:016x}", p.shader().bytes().fold(0xcbf29ce484222325u64, |d, b| (d ^ b as u64).wrapping_mul(0x100000001b3))))),
        ("state_hash", quote(&format!("{:016x}", shots[shots.len() - 1].print()))), ("whole_hash", quote(&format!("{:016x}", shots[shots.len() - 1].whole()))), ("start_hash", quote(&format!("{:016x}", shots[0].print()))), ("stages", format!("[{}]", stages.join(", "))),
        ("rho", format!("{:?}", p.mats.map(|m| m.rho))), ("g", g.to_string()), ("params", quote(&format!("{:?}", s.p))), ("command", quote(&format!("cargo run --release -- experiments target/experiments {name} {}", finer()))),
    ].iter().map(|(k, v)| format!("  \"{k}\": {v}")).collect::<Vec<_>>().join(",\n");
    std::fs::write(format!("{folder}/record.json"), format!("{{\n{record}\n}}\n")).expect("write record");
    (found, met, odd.join("; "))
}

// ---- building blocks; places are in metres ----

pub fn spot(p: &Params, i: u32) -> (f64, f64) { (((i % p.size[0]) as f64 + 0.5) * p.dx as f64, ((i / p.size[0]) as f64 + 0.5) * p.dx as f64) }
pub fn build(p: &Params, f: impl Fn(f64, f64) -> (f64, [f64; LAYERS], u32)) -> Vec<Column> {
    (0..p.size[0] * p.size[1]).map(|i| { let (x, y) = spot(p, i); let (rock, h, kind) = f(x, y); Column { rock: units(rock), h: h.map(|a| units(a.max(0.0))), kind } }).collect()
}
pub fn edit(p: &Params, where_: impl Fn(f64, f64) -> bool, e: Edit) -> Vec<Edit> { (0..p.size[0] * p.size[1]).filter(|&i| { let (x, y) = spot(p, i); where_(x, y) }).map(|cell| Edit { cell, ..e }).collect() }
pub fn put(layer: usize, m: f64) -> Edit { Edit::new(0).with(layer, m) }
/// `rate` m3/s of one material, spread over the columns named.
pub fn source(p: &Params, where_: impl Fn(f64, f64) -> bool, layer: usize, rate: f64) -> Vec<Edit> {
    let l = edit(p, where_, Edit::new(0)); let each = rate * (p.dt * finer() as f32) as f64 / (l.len() as f64 * (p.dx as f64).powi(2));
    assert!(units(each.abs()) > 0, "too thin a source: it rounds to nothing"); l.into_iter().map(|e| e.with(layer, each)).collect()
}
/// The right edge, where water leaves the world with the sand it has dropped there.
pub fn outlet(p: &Params) -> Vec<Edit> { let end = (p.size[0] - 1) as f64 * p.dx as f64; edit(p, |x, _| x > end, Edit::new(0).with(WATER, -2.0).with(SAND, -2.0)) }
pub fn only(k: usize, m: f64) -> [f64; LAYERS] { let mut h = [0.0; LAYERS]; h[k] = m; h }
pub fn bumps(x: f64, y: f64) -> f64 { 0.5 * (x * 0.31 + 1.0).sin() * (y * 0.27).cos() + 0.3 * (x * 0.62 + y * 0.45).sin() + 0.2 * (x * 0.9 - y * 1.1 + 2.0).cos() }
/// Fixed grain-by-grain roughness, -1 to 1, the same for the same seed and place.
pub fn grit(seed: u32, x: f64, y: f64) -> f64 { let mut h = ((x * 1000.0) as i64 as u32).wrapping_mul(0x9E3779B1) ^ ((y * 1000.0) as i64 as u32).wrapping_mul(0x85EBCA77) ^ seed; for _ in 0..3 { h = (h ^ h >> 15).wrapping_mul(0x2C1B3C6D); } (h >> 8) as f64 / 8388608.0 - 1.0 }
pub fn ramp(x: f64, a: f64, b: f64) -> f64 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn full_ice(m: f64) -> i32 { -(units(m) as f64 * 3.34) as i32 }
pub fn iced(c: &Column, q: &[i32; 9]) -> f64 { if c.h[WATER] < 100 { 0.0 } else { (-q[WARM] as f64 / (3.34 * c.h[WATER] as f64)).clamp(0.0, 1.0) } }

/// m3 of one layer over the columns named.
pub fn volume(p: &Params, s: &Shot, k: usize, where_: impl Fn(f64, f64) -> bool) -> f64 {
    (0..s.c.len()).filter(|&i| { let (x, y) = spot(p, i as u32); where_(x, y) }).map(|i| metres(s.c[i].h[k])).sum::<f64>() * (p.dx as f64).powi(2)
}
pub fn everywhere(_: f64, _: f64) -> bool { true }
pub fn at(p: &Params, x: f64, y: f64) -> usize { (y / p.dx as f64) as usize * p.size[0] as usize + (x / p.dx as f64) as usize }
pub fn column<'a>(p: &Params, s: &'a Shot, x: f64, y: f64) -> &'a Column { &s.c[at(p, x, y)] }
pub fn top(c: &Column) -> f64 { metres(c.rock) + c.h.iter().map(|&h| metres(h)).sum::<f64>() }
/// Farthest place from (x, y) with more than 2 cm of a layer, among columns named.
pub fn reach(p: &Params, s: &Shot, k: usize, x: f64, y: f64, where_: impl Fn(f64, f64) -> bool) -> f64 {
    (0..s.c.len()).filter(|&i| s.c[i].h[k] > 20_000).map(|i| spot(p, i as u32)).filter(|&(a, b)| where_(a, b)).map(|(a, b)| (a - x).hypot(b - y)).fold(0.0, f64::max)
}
/// Radius of the circle with the same area as what a layer covers, 2 cm deep or more, among columns named. And how square that
/// is: reach along the diagonal over reach along the grid, less 1.
pub fn spread_of(p: &Params, s: &Shot, k: usize, x: f64, y: f64, where_: impl Fn(f64, f64) -> bool) -> (f64, f64) {
    let on: Vec<(f64, f64)> = (0..s.c.len()).filter(|&i| s.c[i].h[k] > 20_000).map(|i| spot(p, i as u32)).filter(|&(a, b)| where_(a, b)).map(|(a, b)| (a - x, b - y)).collect();
    let far = |near: &dyn Fn(f64) -> bool| on.iter().filter(|(a, b)| near(b.atan2(*a).to_degrees().rem_euclid(90.0))).map(|(a, b)| a.hypot(*b)).fold(0.0, f64::max);
    ((on.len() as f64 * (p.dx as f64).powi(2) / std::f64::consts::PI).sqrt(), far(&|d| (d - 45.0).abs() < 4.0) / far(&|d| !(4.0..=86.0).contains(&d)).max(1e-9) - 1.0)
}
pub fn show(v: &[f64], digits: usize) -> String { v.iter().map(|x| format!("{x:.digits$}")).collect::<Vec<_>>().join(", ") }

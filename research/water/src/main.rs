//! Ways to step water through time, on one line of cells. The scheme is the engine's: speeds on faces, depth in whole
//! units, upwind transport. Friction is off, so every loss or gain of energy is the method's own.
use std::f64::consts::PI;
const G: f64 = 9.81; const UNIT: f64 = 1e-6; const USUAL: f64 = 1.0 / 120.0; const SIDE: usize = 16;

#[derive(Clone)]
struct Line { dx: f64, bed: Vec<f64>, h: Vec<i64>, u: Vec<f64>, work: f64, cut: u64, solves: u64, late: Vec<f64>, passed: Vec<i64>, known: Vec<[i64; 3]> }
impl Line {
    fn new(n: usize, dx: f64, bed: impl Fn(f64) -> f64, depth: impl Fn(f64) -> f64) -> Line {
        let x = |i: usize| (i as f64 + 0.5) * dx; Line { dx, bed: (0..n).map(|i| (bed(x(i)) / UNIT).round() * UNIT).collect(), h: (0..n).map(|i| (depth(x(i)).max(0.0) / UNIT).round() as i64).collect(), u: vec![0.0; n + 1], work: 0.0, cut: 0, solves: 0, late: vec![0.0; n], passed: vec![0; n + 1], known: vec![[0; 3]; n + 1] }
    }
    fn n(&self) -> usize { self.h.len() }
    fn m(&self, i: usize) -> f64 { self.h[i] as f64 * UNIT }
    fn meet(&self, f: usize) -> (f64, f64) { let s = self.bed[f - 1].max(self.bed[f]); ((self.bed[f - 1] + self.m(f - 1) - s).max(0.0), (self.bed[f] + self.m(f) - s).max(0.0)) }
    /// Depths for pressure. A slow tile has already made its whole step; `late` takes back the part that has not come yet.
    fn sees(&self, f: usize) -> f64 { let s = self.bed[f - 1].max(self.bed[f]); let d = |i: usize| (self.bed[i] + self.m(i) - self.late[i] - s).max(0.0); d(f) - d(f - 1) }
    fn energy(&self) -> f64 { (0..self.n()).map(|i| G * self.m(i) * (self.bed[i] + self.m(i) / 2.0)).sum::<f64>() * self.dx + (1..self.n()).map(|f| 0.25 * (self.m(f - 1) + self.m(f)) * self.u[f].powi(2)).sum::<f64>() * self.dx }
    /// Speed carried along from upstream, as `carry` in the shader: by the matter that has really crossed the neighbouring faces since
    /// this face last ran. `passed` counts all that ever crossed a face, `known` what this face has already taken in.
    fn carry(&self, f: usize) -> f64 {
        let flux = |s: usize| 0.5 * ((self.passed[f + s - 1] - self.known[f][s]) + (self.passed[f + s] - self.known[f][s + 1])) as f64 * UNIT; let d = (0.5 * (self.m(f - 1) + self.m(f))).max(5e-5);
        let (w, e) = (flux(0).max(0.0) / d, (-flux(1)).max(0.0) / d); (w * (self.u[f - 1] - self.u[f]) + e * (self.u[f + 1] - self.u[f])) / (w + e).max(1.0)
    }
    fn learn(&mut self, which: &[(usize, f64)]) { for &(f, _) in which { self.known[f] = [self.passed[f - 1], self.passed[f], self.passed[f + 1]]; } }
    /// Moves whole units through the faces in `which`, each over its own time. What a column has not got it does not give.
    fn transport(&mut self, which: &[(usize, f64)]) {
        let mut out = vec![0.0; self.n()]; let want: Vec<f64> = which.iter().map(|&(f, dt)| { let (a, b) = self.meet(f); let q = self.u[f] * if self.u[f] > 0.0 { a } else { b } * dt / self.dx / UNIT; out[if q > 0.0 { f - 1 } else { f }] += q.abs(); q }).collect();
        let part: Vec<f64> = (0..self.n()).map(|i| (self.h[i] as f64 * 0.999999 / out[i].max(1e-6)).min(1.0)).collect(); self.cut += (0..self.n()).filter(|&i| part[i] < 1.0 && self.h[i] > 20_000).count() as u64;
        for (&(f, _), q) in which.iter().zip(want) { let q = (q * part[if q > 0.0 { f - 1 } else { f }]) as i64; self.h[f - 1] -= q; self.h[f] += q; self.passed[f] += q; }
    }
    /// One explicit step of the faces in `which`. `cap`: stop speeds at half a cell per step, as the engine does.
    fn explicit(&mut self, which: &[(usize, f64)], cap: bool) {
        let new: Vec<f64> = which.iter().map(|&(f, dt)| { let (a, b) = self.meet(f); if a + b == 0.0 { return 0.0; } let v = self.u[f] - G * dt / self.dx * self.sees(f) + self.carry(f); let most = 0.5 * self.dx / dt; if cap && v.abs() > most { self.cut += 1; v.signum() * most } else { v } }).collect();
        self.learn(which); for (&(f, _), v) in which.iter().zip(new) { self.u[f] = v; } self.transport(which); self.work += which.len() as f64;
    }
    /// Speed plus wave speed, for the largest step a face allows.
    fn pace(&self, i: usize) -> f64 { self.u[i].abs().max(self.u[i + 1].abs()) + (G * self.m(i)).sqrt() }
    /// Casulli: the surface is solved for at the end of the step, what the flow carries is explicit. `t` = 1 is fully implicit.
    fn implicit(&mut self, dt: f64, t: f64) {
        let n = self.n(); let r = dt / self.dx; let eta: Vec<f64> = (0..n).map(|i| self.bed[i] + self.m(i)).collect(); let (mut k, mut q) = (vec![0.0; n + 1], vec![0.0; n + 1]); let mut free = vec![0.0; n + 1];
        for f in 1..n { let (a, b) = self.meet(f); if a + b == 0.0 { continue; } free[f] = self.u[f] + self.carry(f); let d = if free[f] - G * r * (b - a) > 0.0 { a } else { b }; k[f] = d; q[f] = free[f] - G * r * (1.0 - t) * (b - a); }
        // Tridiagonal: eta - r2 d(k d eta) = rhs, with u_face = q - g r t (level right - level left), levels taken from the sill.
        let c = G * r * r * t;
        let (mut a, mut b, mut cc, mut d) = (vec![0.0; n], vec![1.0; n], vec![0.0; n], eta.clone());
        for f in 1..n { if k[f] == 0.0 { continue; } let w = c * k[f]; let (l, rr) = (f - 1, f); let sill = self.bed[l].max(self.bed[rr]);
            // A dry side counts as standing at the sill until water covers it. Flow from left to right is k (q - w/k (right - left)).
            d[l] -= r * k[f] * q[f]; d[rr] += r * k[f] * q[f];
            if eta[l] > sill { b[l] += w; a[rr] -= w; } else { d[l] -= w * sill; d[rr] += w * sill; }
            if eta[rr] > sill { b[rr] += w; cc[l] -= w; } else { d[rr] -= w * sill; d[l] += w * sill; } }
        for i in 1..n { let m = a[i] / b[i - 1]; b[i] -= m * cc[i - 1]; d[i] -= m * d[i - 1]; } let mut e = vec![0.0; n]; e[n - 1] = d[n - 1] / b[n - 1]; for i in (0..n - 1).rev() { e[i] = (d[i] - cc[i] * e[i + 1]) / b[i]; }
        for f in 1..n { self.u[f] = if k[f] == 0.0 { 0.0 } else { let s = self.bed[f - 1].max(self.bed[f]); let lv = |i: usize| if eta[i] > s { e[i] } else { s }; q[f] - G * r * t * (lv(f) - lv(f - 1)) }; }
        let all: Vec<_> = (1..n).map(|f| (f, dt)).collect(); self.learn(&all); self.transport(&all); self.work += n as f64; self.solves += 1;
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Way { Fixed(f64, bool), Whole(f64), Tiles(f64), Smooth(f64), Implicit(f64, f64), ImplicitFlow(f64, f64) }
/// Runs to `end`. Steps are given as times the usual one. Whole: one step for all, as large as the fastest place allows. Tiles: each
/// tile its own, by halves of the largest; a face belongs to its faster side, and what crosses it is taken and given at once.
fn run(l: &mut Line, way: Way, end: f64, force: Option<fn(usize, usize) -> u32>) {
    let n = l.n(); const SAFE: f64 = 0.7; let mut time = 0.0; let mut round = 0;
    while time < end - 1e-9 {
        let all = |dt: f64| (1..n).map(|f| (f, dt)).collect::<Vec<_>>(); let fastest = (0..n).filter(|&i| l.h[i] > 0).map(|i| l.pace(i)).fold(1e-9, f64::max); round += 1;
        match way {
            Way::Fixed(s, cap) => { l.explicit(&all(s * USUAL), cap); time += s * USUAL; }
            Way::Whole(max) => { let dt = (max * USUAL).min(SAFE * l.dx / fastest).min(end - time); l.explicit(&all(dt), false); time += dt; }
            Way::Implicit(s, t) => { let dt = (s * USUAL).min(end - time); l.implicit(dt, t); time += dt; }
            Way::ImplicitFlow(s, t) => { let u = l.u.iter().fold(1e-9, |a: f64, b| a.max(b.abs())); let c = (0..n).filter(|&i| l.h[i] > 0).map(|i| l.m(i)).fold(0.0, f64::max); let u = if u < 1e-6 { (G * c).sqrt() } else { u }; let dt = (s * USUAL).min(0.5 * l.dx / u).min(end - time); l.implicit(dt, t); time += dt; }
            Way::Tiles(max) | Way::Smooth(max) => {
                let smooth = matches!(way, Way::Smooth(_));
                let big = (max * USUAL).min(end - time); let tiles = n.div_ceil(SIDE);
                let need: Vec<u32> = (0..tiles).map(|t| if let Some(f) = force { f(t, round) } else { let p = (t * SIDE..((t + 1) * SIDE).min(n)).filter(|&i| l.h[i] > 0).map(|i| l.pace(i)).fold(1e-9, f64::max); (big * p / (SAFE * l.dx)).log2().ceil().max(0.0) as u32 }).collect();
                let mut level: Vec<u32> = (0..tiles).map(|t| (t.saturating_sub(1)..(t + 2).min(tiles)).map(|s| need[s]).max().unwrap()).collect();
                // Neighbours differ by one halving at most.
                if smooth { for t in 1..tiles { level[t] = level[t].max(level[t - 1].saturating_sub(1)); } for t in (1..tiles).rev() { level[t - 1] = level[t - 1].max(level[t].saturating_sub(1)); } }
                let top = *level.iter().max().unwrap(); let parts = 1u32 << top;
                let mut change = vec![0i64; n];
                for s in 0..parts {
                    let turn = |v: u32| s % (1 << (top - v)) == 0;
                    if smooth { for i in 0..n { let v = level[i / SIDE]; let long = 1u32 << (top - v); if turn(v) { l.late[i] = 0.0; } else { l.late[i] = change[i] as f64 * UNIT * (1.0 - (s % long) as f64 / long as f64); } } }
                    // Slow tiles first, so that what they did is known when a fast neighbour looks.
                    for v in 0..=top { if !turn(v) { continue; } let before = l.h.clone(); let now: Vec<_> = (1..n).filter(|&f| level[(f - 1) / SIDE].max(level[f / SIDE]) == v).map(|f| (f, big / (1u32 << v) as f64)).collect(); if now.is_empty() { continue; }
                        l.explicit(&now, false); if smooth { for i in 0..n { if level[i / SIDE] == v { change[i] = l.h[i] - before[i]; if v < top { l.late[i] = change[i] as f64 * UNIT; } } } } }
                }
                l.late.fill(0.0);
                time += big;
            }
        }
        if !l.u.iter().all(|u| u.is_finite() && u.abs() < 1e6) { return; }
    }
}
const WAYS: [(&str, Way); 14] = [("as the engine: usual step, speed cut off", Way::Fixed(1.0, true)), ("usual step, no cut", Way::Fixed(1.0, false)), ("one step for all, at most 1x", Way::Whole(1.0)), ("one step for all, at most 4x", Way::Whole(4.0)),
    ("tile by tile, at most 1x", Way::Tiles(1.0)), ("tile by tile, at most 4x", Way::Tiles(4.0)), ("tile by tile 4x, smooth borders", Way::Smooth(4.0)), ("implicit 1x, t = 0.5", Way::Implicit(1.0, 0.5)), ("implicit 4x, t = 0.5", Way::Implicit(4.0, 0.5)), ("implicit 1x, t = 0.55", Way::Implicit(1.0, 0.55)), ("implicit 1x, t = 1", Way::Implicit(1.0, 1.0)), ("implicit 4x, t = 0.55", Way::Implicit(4.0, 0.55)), ("implicit, step from flow, t = 0.55", Way::ImplicitFlow(4.0, 0.55)), ("implicit, step from flow, t = 1", Way::ImplicitFlow(4.0, 1.0))];
fn cost(l: &Line, end: f64) -> f64 { l.work / (l.n() as f64 * end / USUAL) }

fn dam() {
    println!("\nDAM: a reservoir let go over dry ground, 0.25 m cells, 1.5 s. Exact: Ritter. Front: where water is 2 cm deep.");
    for deep in [5.0, 20.0, 80.0f64] { let c = (G * deep).sqrt(); let end = 1.5; let n = 2048; let dx = 0.25; let mid = 256.0;
        let exact = |x: f64| { let s = (x - mid) / end; if s < -c { deep } else if s > 2.0 * c { 0.0 } else { (2.0 * c - s).powi(2) / (9.0 * G) } }; let far = (2.0 * c - 3.0 * (G * 0.02f64).sqrt()) * end;
        println!(" {deep} m deep, exact front {far:.1} m"); println!("  {:44} {:>7} {:>12} {:>8} {:>11} {:>6} {:>8}", "way", "front", "misplaced %", "work", "energy %", "cuts", "units");
        for (name, way) in WAYS { let mut l = Line::new(n, dx, |_| 0.0, |x| if x < mid { deep } else { 0.0 }); let (e, m) = (l.energy(), l.h.iter().sum::<i64>()); run(&mut l, way, end, None);
            let front = (0..n).filter(|&i| l.h[i] > 20_000).max().unwrap_or(0) as f64 * dx - mid; let off: f64 = (0..n).map(|i| (l.m(i) - exact((i as f64 + 0.5) * dx)).abs()).sum::<f64>() * dx / (deep * c * end) * 100.0; let ok = l.u.iter().all(|u| u.is_finite() && u.abs() < 1e6);
            println!("  {name:44} {front:7.1} {off:12.1} {:8.2} {:+11.3} {:6} {:>8}{}", cost(&l, end), (l.energy() / e - 1.0) * 100.0, l.cut, l.h.iter().sum::<i64>() - m, if ok { "" } else { "  BROKE" }); } }
}
fn slosh() {
    println!("\nWAVE: standing wave of 1% of the depth in a closed 128 m basin, 0.25 m cells, three periods. Exact: full height, no lag.");
    for deep in [0.5, 10.0, 60.0f64] { let (n, dx, len) = (512, 0.25, 128.0); let c = (G * deep).sqrt(); let end = 3.0 * 2.0 * len / c; let a0 = 0.01 * deep;
        println!(" {deep} m deep, usual step is {:.2} of the wave limit", c * USUAL / dx); println!("  {:44} {:>8} {:>8} {:>8} {:>12} {:>6}", "way", "height", "lag", "work", "max energy", "units");
        for (name, way) in WAYS { let mut l = Line::new(n, dx, |_| 0.0, |x| deep + a0 * (PI * x / len).cos()); let m = l.h.iter().sum::<i64>(); let rest = G * deep * deep / 2.0 * len; let e0 = l.energy() - rest; let mut most = 1.0f64; let bits = 24; let mut last = (0.0, 0.0);
            for b in 0..bits { let mode = |l: &Line| (0..n).map(|i| (l.m(i) - deep) * (PI * (i as f64 + 0.5) * dx / len).cos()).sum::<f64>() * 2.0 / n as f64 / a0; if b == bits - 1 { last.0 = mode(&l); } run(&mut l, way, end / bits as f64, None); most = most.max((l.energy() - rest) / e0); if b == bits - 1 { last.1 = mode(&l); } }
            // One period is eight parts, so the part before the end stands at cos(-pi/4).
            let (p, q) = last; let s = (p - q * (PI / 4.0).cos()) / (PI / 4.0).sin(); let ok = l.u.iter().all(|u| u.is_finite() && u.abs() < 1e6) && most < 1e3;
            if ok { println!("  {name:44} {:8.3} {:7.1}° {:8.2} {most:12.4} {:6}", q.hypot(s), s.atan2(q).to_degrees() * -1.0, cost(&l, end), l.h.iter().sum::<i64>() - m); } else { println!("  {name:44}    BROKE"); } } }
}
fn mixed() {
    println!("\nLAKE AND SHELF: 40 m deep lake beside a 0.5 m shelf, a 0.2 m hump of water on each, 6 s. Against the same at 1/32 of the usual step.");
    let (n, dx) = (2048, 0.25); let make = || Line::new(n, dx, |x| if x < 128.0 { 0.0 } else { 39.5 }, |x| if x < 128.0 { 40.0 + 0.2 * (-((x - 60.0) / 5.0f64).powi(2)).exp() } else { 0.5 + 0.1 * (-((x - 300.0) / 5.0f64).powi(2)).exp() });
    let mut best = make(); run(&mut best, Way::Fixed(1.0 / 32.0, false), 6.0, None); let size: f64 = best.h.iter().zip(&make().h).map(|(a, b)| (a - b).abs() as f64).sum();
    println!("  {:44} {:>10} {:>14} {:>8}", "way", "off by %", "on shelf %", "work"); for (name, way) in WAYS { let mut l = make(); run(&mut l, way, 6.0, None); let off = |r: std::ops::Range<usize>| r.map(|i| (l.h[i] - best.h[i]).abs() as f64).sum::<f64>() / size * 100.0; let o = off(0..n); println!("  {name:44} {o:10.1} {:14.2} {:8.2}{}", off(512..n), cost(&l, 6.0), if o < 1e4 && o.is_finite() { "" } else { "  BROKE" }); }
}
fn border() {
    println!("\nBORDER: a pulse crosses from tiles with a fine step into tiles with a coarse one, 2 m of water. Reflected: largest leftover behind it.");
    let (n, dx) = (2048, 0.25); let make = || { let mut l = Line::new(n, dx, |_| 0.0, |x| 2.0 + 0.002 * (-((x - 150.0) / 3.0f64).powi(2)).exp()); let c = (G * 2.0f64).sqrt(); for f in 1..n { let x = f as f64 * dx; l.u[f] = 0.002 * (-((x - 150.0) / 3.0f64).powi(2)).exp() * c / 2.0; } l };
    for (how, way) in [("as they come", Way::Tiles(4.0)), ("smooth", Way::Smooth(4.0))] { println!(" borders {how}"); for (name, f) in [("all fine", (|_, _| 3) as fn(usize, usize) -> u32), ("all coarse", |_, _| 0), ("fine to coarse, 2x", |t, _| if t < 64 { 3 } else { 2 }), ("fine to coarse, 8x", |t, _| if t < 64 { 3 } else { 0 }), ("coarse to fine, 8x", |t, _| if t < 64 { 0 } else { 3 })] {
        let mut l = make(); run(&mut l, way, 48.0, Some(f)); let behind = (200..1100).map(|i| (l.m(i) - 2.0).abs()).fold(0.0, f64::max); let peak = (1100..n).map(|i| l.m(i) - 2.0).fold(0.0, f64::max); println!("  {name:24} reflected {:.3}% of the pulse, passed on {:.1}%", behind / 0.002 * 100.0, peak / 0.002 * 100.0); } }
}
fn rest() {
    println!("\nREST: a lake with an island over a rough bed, tiles jump between steps at random. Nothing may move.");
    let make = || Line::new(1024, 0.25, |x| 3.0 * (x * 0.05).sin().abs() + 0.4 * (x * 1.7).sin().abs(), |x| 2.5 - (3.0 * (x * 0.05).sin().abs() + 0.4 * (x * 1.7).sin().abs()));
    // Beds are rounded to whole units, so depths are set again from them.
    let level = |l: &mut Line| for i in 0..l.n() { l.h[i] = ((2.5 - l.bed[i]).max(0.0) / UNIT).round() as i64; };
    for (name, way, f) in [("tiles, random steps", Way::Tiles(4.0), Some((|t, r| ((t * 7919 + r * 104729) % 97 % 5) as u32) as fn(usize, usize) -> u32)), ("smooth, random steps", Way::Smooth(4.0), Some(|t, r| ((t * 7919 + r * 104729) % 97 % 5) as u32)), ("implicit 4x", Way::Implicit(4.0, 0.55), None), ("usual", Way::Fixed(1.0, true), None)] { let mut l = make(); level(&mut l); let h = l.h.clone(); run(&mut l, way, 60.0, f); println!("  {name:24} fastest {:.1e} m/s, largest change {} units", l.u.iter().fold(0.0f64, |a, b| a.max(b.abs())), l.h.iter().zip(&h).map(|(a, b)| (a - b).abs()).max().unwrap()); }
}
fn main() { rest(); border(); mixed(); slosh(); dam(); }

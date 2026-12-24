//! Steps by tile in two directions, with the engine's scheme for one layer: water, water that rubs, or dry grains.
//! GPU time is reckoned, not run: rounds and tiles times what the engine's own passes cost, for a world of 4096 such tiles.
//! Speeds sit on faces, depth is in whole units, speed is carried by what really crossed. A face belongs to its faster side.
const G: f64 = 9.81;
const UNIT: f64 = 1e-6;
const USUAL: f64 = 1.0 / 120.0;
const SIDE: usize = 16;
#[derive(Clone, Copy, PartialEq)]
enum Way {
    Fixed(f64),
    Whole(f64),
    Plain(f64),
    Smooth(f64),
    Fitted(f64),
}
#[derive(Clone)]
struct Field {
    n: usize,
    dx: f64,
    manning: f64,
    mu: f64,
    bed: Vec<f64>,
    h: Vec<i64>,
    u: [Vec<f64>; 2],
    passed: [Vec<i64>; 2],
    known: [Vec<[i64; 4]>; 2],
    late: Vec<f64>,
    work: f64,
    rounds: u64,
    levels: [f64; 8],
}
impl Field {
    fn new(n: usize, dx: f64, manning: f64, mu: f64, bed: impl Fn(f64, f64) -> f64, depth: impl Fn(f64, f64) -> f64) -> Field {
        let c = n * n;
        let x = |i: usize| (i as f64 + 0.5) * dx;
        let bed: Vec<f64> = (0..c).map(|i| (bed(x(i % n), x(i / n)) / UNIT).round() * UNIT).collect();
        let h = (0..c).map(|i| (depth(x(i % n), x(i / n)).max(0.0) / UNIT).round() as i64).collect();
        Field {
            n,
            dx,
            manning,
            mu,
            bed,
            h,
            u: [vec![0.0; c], vec![0.0; c]],
            passed: [vec![0; c], vec![0; c]],
            known: [vec![[0; 4]; c], vec![[0; 4]; c]],
            late: vec![0.0; c],
            work: 0.0,
            rounds: 0,
            levels: [0.0; 8],
        }
    }
    fn m(&self, i: usize) -> f64 {
        self.h[i] as f64 * UNIT
    }
    /// Face i of direction d lies between cell i and the one before it. The outermost faces are walls.
    fn back(&self, d: usize) -> usize {
        if d == 0 {
            1
        } else {
            self.n
        }
    }
    fn open(&self, d: usize, i: usize) -> bool {
        if d == 0 {
            i % self.n > 0
        } else {
            i >= self.n
        }
    }
    fn meet(&self, a: usize, b: usize, late: bool) -> (f64, f64) {
        let s = self.bed[a].max(self.bed[b]);
        let v = |i: usize| (self.bed[i] + self.m(i) - if late { self.late[i] } else { 0.0 } - s).max(0.0);
        (v(a), v(b))
    }
    fn at(v: &[f64], i: isize) -> f64 {
        if i >= 0 && (i as usize) < v.len() {
            v[i as usize]
        } else {
            0.0
        }
    }
    /// Speed across the face: the mean of the four faces around it that point the other way.
    fn cross(v: &[Vec<f64>; 2], n: usize, d: usize, i: usize) -> f64 {
        let b = if d == 0 { 1 } else { n } as isize;
        let o = if d == 0 { n } else { 1 } as isize;
        let (e, i) = (1 - d, i as isize);
        let last = if d == 0 { i / n as isize == n as isize - 1 } else { i % n as isize == n as isize - 1 };
        let far = |j: isize| if last { 0.0 } else { Self::at(&v[e], j) };
        0.25 * (Self::at(&v[e], i) + Self::at(&v[e], i - b) + far(i + o) + far(i - b + o))
    }
    fn step(&mut self, which: &[(usize, usize, f64)]) {
        let n = self.n;
        let past = |d: usize, i: isize| if i >= 0 && (i as usize) < n * n { self.passed[d][i as usize] } else { 0 };
        let mut star: Vec<(f64, [i64; 4])> = Vec::with_capacity(which.len());
        for &(d, i, dt) in which {
            let b = self.back(d);
            let o = self.back(1 - d);
            let a = i - b;
            let j = i as isize;
            let (bi, oi) = (b as isize, o as isize);
            let on = |e: usize, i: usize| if e == 0 { i % n + 1 < n } else { i + n < n * n };
            let now = [
                past(d, a as isize) + past(d, j),
                past(d, j) + if on(d, i) { past(d, j + bi) } else { 0 },
                past(1 - d, j) + past(1 - d, a as isize),
                if on(1 - d, i) { past(1 - d, j + oi) + past(1 - d, a as isize + oi) } else { 0 },
            ];
            let (l, r) = self.meet(a, i, true);
            let was = self.u[d][i];
            if self.h[a] + self.h[i] == 0 {
                star.push((0.0, now));
                continue;
            }
            let q = |s: usize| 0.5 * (now[s] - self.known[d][i][s]) as f64 * UNIT;
            let depth = (0.5 * (self.m(a) + self.m(i))).max(5e-5);
            let w = [q(0).max(0.0) / depth, (-q(1)).max(0.0) / depth, q(2).max(0.0) / depth, (-q(3)).max(0.0) / depth];
            let u = &self.u[d];
            let from = [
                Self::at(u, j - bi),
                if on(d, i) { u[i + b] } else { 0.0 },
                if self.open(1 - d, i) { u[i - o] } else { was },
                if on(1 - d, i) { u[i + o] } else { was },
            ];
            star.push((
                was - G * dt / self.dx * (r - l)
                    + (0..4).map(|s| w[s] * (from[s] - was)).sum::<f64>() / w.iter().sum::<f64>().max(1.0),
                now,
            ));
        }
        for (&(d, i, _), s) in which.iter().zip(&star) {
            self.u[d][i] = s.0;
            self.known[d][i] = s.1;
        }
        if self.mu > 0.0 || self.manning > 0.0 {
            let free = self.u.clone();
            for &(d, i, dt) in which {
                let v = free[d][i];
                if v == 0.0 {
                    continue;
                }
                let size = v.hypot(Self::cross(&free, n, d, i));
                let h = (0.5 * (self.m(i) + self.m(i - self.back(d)))).max(5e-5);
                self.u[d][i] = v * (1.0 - self.mu * G * dt / size).max(0.0)
                    / (1.0 + G * self.manning.powi(2) * size * dt / h.powf(4.0 / 3.0));
            }
        }
        let mut out = vec![0.0f64; 0];
        out.resize(n * n, 0.0);
        let want: Vec<f64> = which
            .iter()
            .map(|&(d, i, dt)| {
                let a = i - self.back(d);
                let v = self.u[d][i];
                let (l, r) = self.meet(a, i, false);
                let q = v * if v > 0.0 { l } else { r } * dt / self.dx / UNIT;
                out[if q > 0.0 { a } else { i }] += q.abs();
                q
            })
            .collect();
        let part: Vec<f64> = out.iter().zip(&self.h).map(|(o, h)| (*h as f64 * 0.999999 / o.max(1e-6)).min(1.0)).collect();
        for (&(d, i, _), q) in which.iter().zip(want) {
            let a = i - self.back(d);
            let q = (q * part[if q > 0.0 { a } else { i }]) as i64;
            self.h[a] -= q;
            self.h[i] += q;
            self.passed[d][i] += q;
        }
        self.work += which.len() as f64 / 2.0;
        self.rounds += 1;
    }
    /// Largest step cell i allows, s.
    fn allows(&self, i: usize) -> f64 {
        let n = self.n;
        if self.h[i] == 0 {
            return 1e9;
        }
        let v = (0..2)
            .map(|d| {
                self.u[d][i].abs().max(if d == 0 {
                    if i % n + 1 < n {
                        self.u[0][i + 1].abs()
                    } else {
                        0.0
                    }
                } else if i + n < n * n {
                    self.u[1][i + n].abs()
                } else {
                    0.0
                })
            })
            .fold(0.0, f64::max);
        (0.7 * self.dx / (v + 1.4142 * (G * self.m(i)).sqrt()).max(1e-9)).min(0.5 * self.dx / v.max(1e-9))
    }
    fn run(&mut self, way: Way, end: f64) {
        let n = self.n;
        let t = n / SIDE;
        let tile = |i: usize| i / n / SIDE * t + i % n / SIDE;
        let faces: Vec<(usize, usize)> =
            (0..2).flat_map(|d| (0..n * n).map(move |i| (d, i))).filter(|&(d, i)| self.open(d, i)).collect();
        let mut time = 0.0;
        while time < end - 1e-9 {
            match way {
                Way::Fixed(s) => {
                    let dt = (s * USUAL).min(end - time);
                    let w: Vec<_> = faces.iter().map(|&(d, i)| (d, i, dt)).collect();
                    self.step(&w);
                    time += dt;
                }
                Way::Whole(s) => {
                    let dt = (0..n * n).map(|i| self.allows(i)).fold(s * USUAL, f64::min).min(end - time);
                    let w: Vec<_> = faces.iter().map(|&(d, i)| (d, i, dt)).collect();
                    self.step(&w);
                    time += dt;
                }
                Way::Plain(s) | Way::Smooth(s) | Way::Fitted(s) => {
                    let smooth = way != Way::Plain(s);
                    let mut need = vec![1e9f64; t * t];
                    for i in 0..n * n {
                        let k = tile(i);
                        need[k] = need[k].min(self.allows(i));
                    }
                    // Fitted: the levels are halvings that end exactly at the step of the fastest tile, so that one loses nothing.
                    let big = if way == Way::Fitted(s) {
                        let least = need.iter().fold(1e9f64, |a, b| a.min(*b)).min(s * USUAL);
                        least * 2f64.powf((s * USUAL / least).log2().floor())
                    } else {
                        s * USUAL
                    }
                    .min(end - time);
                    let near = |k: usize| {
                        let (x, y) = ((k % t) as isize, (k / t) as isize);
                        (-1..2)
                            .flat_map(move |a| (-1..2).map(move |b| (x + a, y + b)))
                            .filter(move |&(x, y)| x >= 0 && y >= 0 && x < t as isize && y < t as isize)
                            .map(move |(x, y)| (y * t as isize + x) as usize)
                    };
                    let first: Vec<u32> = need.iter().map(|d| ((big / d).log2() - 1e-9).ceil().max(0.0) as u32).collect();
                    let mut lv: Vec<u32> = (0..t * t).map(|k| near(k).map(|j| first[j]).max().unwrap()).collect();
                    if smooth {
                        for _ in 0..8 {
                            lv = (0..t * t)
                                .map(|k| near(k).map(|j| lv[j].saturating_sub(u32::from(j != k))).max().unwrap())
                                .collect();
                        }
                    }
                    for &v in &lv {
                        self.levels[v.min(7) as usize] += 1.0;
                    }
                    let top = *lv.iter().max().unwrap();
                    let mut of: Vec<Vec<(usize, usize, f64)>> = vec![vec![]; top as usize + 1];
                    for &(d, i) in &faces {
                        let v = lv[tile(i)].max(lv[tile(i - self.back(d))]);
                        of[v as usize].push((d, i, big / (1u64 << v) as f64));
                    }
                    let mut change = vec![0i64; n * n];
                    for s in 0..1u32 << top {
                        let turn = |v: u32| s % (1 << (top - v)) == 0;
                        if smooth {
                            for i in 0..n * n {
                                let v = lv[tile(i)];
                                let long = 1u32 << (top - v);
                                self.late[i] =
                                    if turn(v) { 0.0 } else { change[i] as f64 * UNIT * (1.0 - (s % long) as f64 / long as f64) };
                            }
                        }
                        for v in 0..=top {
                            if !turn(v) || of[v as usize].is_empty() {
                                continue;
                            }
                            let before = if smooth { self.h.clone() } else { vec![] };
                            self.step(&of[v as usize]);
                            if smooth {
                                for i in 0..n * n {
                                    if lv[tile(i)] == v {
                                        change[i] = self.h[i] - before[i];
                                        if v < top {
                                            self.late[i] = change[i] as f64 * UNIT;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    self.late.fill(0.0);
                    time += big;
                }
            }
            if self.u.iter().flatten().any(|v| !v.is_finite() || v.abs() > 1e4) {
                return;
            }
        }
    }
    fn energy(&self) -> f64 {
        let a = self.dx * self.dx;
        ((0..self.n * self.n).map(|i| G * self.m(i) * (self.bed[i] + self.m(i) / 2.0)).sum::<f64>()
            + (0..2)
                .map(|d| {
                    (0..self.n * self.n)
                        .filter(|&i| self.open(d, i))
                        .map(|i| 0.25 * (self.m(i) + self.m(i - self.back(d))) * self.u[d][i].powi(2))
                        .sum::<f64>()
                })
                .sum::<f64>())
            * a
    }
}
fn cases() -> Vec<(&'static str, Field, f64, Option<Box<dyn Fn(f64, f64) -> f64 + Send + Sync>>)> {
    let n = 192;
    let bowl = |x: f64, y: f64| 2.0 * ((x - 12.0).powi(2) + (y - 12.0).powi(2)) / 81.0;
    let w = (2.0 * G * 2.0f64).sqrt() / 9.0;
    let end = 2.0 * std::f64::consts::PI / w;
    let level = move |t: f64| {
        move |x: f64, y: f64| {
            let (a, b) = (x - 12.0 - 2.0 * (w * t).cos(), y - 12.0 - 2.0 * (w * t).sin());
            2.0 * (1.0 - (a * a + b * b) / 81.0)
        }
    };
    let mut thacker = Field::new(n, 0.125, 0.0, 0.0, bowl, level(0.0));
    for i in 0..n * n {
        if i >= n && thacker.h[i] + thacker.h[i - n] > 0 {
            thacker.u[1][i] = 2.0 * w;
        }
    }
    let r = |x: f64, y: f64, a: f64, b: f64| (x - a).hypot(y - b);
    vec![("BOWL: water circling in a bowl, shore moving all the time, one turn. Exact: Thacker", thacker, end, Some(Box::new(level(end)))),
        ("RING: 8 m of water let go on 0.5 m, off the middle of a tile", Field::new(n, 0.25, 0.0, 0.0, |_, _| 0.0, move |x, y| if r(x, y, 21.3, 25.7) < 8.0 { 8.0 } else { 0.5 }), 1.6, None),
        ("LAKE AND SHELF: a 45 degree edge from 20 m to 0.5 m, humps on both", Field::new(n, 0.25, 0.0, 0.0, |x, y| if x + y < 48.0 { 0.0 } else { 19.5 }, move |x, y| if x + y < 48.0 { 20.0 } else { 0.5 } + 0.2 * (-(r(x, y, 14.0, 14.0) / 3.0).powi(2)).exp() + 0.1 * (-(r(x, y, 36.0, 34.0) / 3.0).powi(2)).exp()), 2.5, None),
        ("RIVER: a wave runs down a rough slope that rubs (Manning 0.03)", Field::new(n, 0.25, 0.03, 0.0, |x, y| 6.0 - 0.1 * x + 0.3 * (x * 0.7).sin() * (y * 0.5).cos(), move |x, y| if r(x, y, 10.0, 24.0) < 7.0 { 3.0 } else { 0.0 }), 5.0, None),
        ("GRAINS: a 6 m column of dry sand falls (friction 0.6)", Field::new(n, 0.1, 0.0, 0.6, |_, _| 0.0, move |x, y| if r(x, y, 9.37, 9.81) < 3.0 { 6.0 } else { 0.0 }), 3.0, None)]
}
fn main() {
    // A lake at rest, with tiles that change their step at random, is in `main.rs`; here it is checked with the rule itself.
    let bed = |x: f64, y: f64| 2.0 * (x * 0.3).sin().abs() + 1.5 * (y * 0.23).sin().abs() + 0.3 * (x * 1.7 + y).sin();
    let mut l = Field::new(192, 0.25, 0.0, 0.0, bed, |_, _| 0.0);
    for i in 0..192 * 192 {
        l.h[i] = ((2.5 - l.bed[i]).max(0.0) / UNIT).round() as i64;
    }
    let h = l.h.clone();
    l.run(Way::Smooth(4.0), 10.0);
    println!(
        "REST: a lake with islands, steps by the rule, 10 s: largest change {} units; tiles by level {:?}",
        l.h.iter().zip(&h).map(|(a, b)| (a - b).abs()).max().unwrap(),
        l.levels.map(|v| v as u64)
    );
    let out: Vec<String> = std::thread::scope(|s| {
        cases()
            .into_iter()
            .map(|(name, f, end, exact)| {
                s.spawn(move || {
                    let mut text = format!(
                        "\n{name}\n  {:32} {:>9} {:>9} {:>9} {:>9} {:>8} {:>7} {:>6} {:>17}  tiles by level, coarse to fine\n",
                        "way", "off %", "worst cm", "uneven %", "energy %", "work", "rounds", "units", "GPU ms/s, big wrld"
                    );
                    let n = f.n;
                    let start = f.clone();
                    let mut best = f.clone();
                    if exact.is_none() {
                        best.run(Way::Whole(0.125), end);
                    }
                    let truth: Vec<f64> = (0..n * n)
                        .map(|i| match &exact {
                            Some(e) => (e((i % n) as f64 * f.dx + f.dx / 2.0, (i / n) as f64 * f.dx + f.dx / 2.0)).max(0.0),
                            None => best.m(i),
                        })
                        .collect();
                    let moved: f64 = truth.iter().enumerate().map(|(i, t)| (t - start.m(i)).abs()).sum::<f64>();
                    let moved = if exact.is_some() { truth.iter().sum() } else { moved };
                    for (label, way) in [
                        ("usual step", Way::Fixed(1.0)),
                        ("one step for all, up to 1x", Way::Whole(1.0)),
                        ("one step for all, up to 4x", Way::Whole(4.0)),
                        ("by tile, up to 4x, plain", Way::Plain(4.0)),
                        ("by tile, up to 4x, smooth", Way::Smooth(4.0)),
                        ("by tile, fitted, up to 4x", Way::Fitted(4.0)),
                        ("by tile, fitted, up to 16x", Way::Fitted(16.0)),
                        ("one step for all, up to 16x", Way::Whole(16.0)),
                    ] {
                        let mut l = f.clone();
                        l.run(way, end);
                        let e: Vec<f64> = (0..n * n).map(|i| l.m(i) - truth[i]).collect();
                        let off = e.iter().map(|v| v.abs()).sum::<f64>() / moved * 100.0;
                        // Uneven: how much the error differs between the two diagonal mirror images, where the scene is the same in both.
                        let un = e.iter().zip(0..).map(|(v, i): (&f64, usize)| (v - e[i % n * n + i / n]).abs()).sum::<f64>()
                            / 2.0
                            / moved
                            * 100.0;
                        let max = e.iter().fold(0.0f64, |a, b| a.max(b.abs())) * 100.0;
                        let lv = l.levels;
                        let sum: f64 = lv.iter().sum();
                        text += &if off.is_finite() && off < 1e3 {
                            format!(
                                "  {label:32} {off:9.2} {max:9.1} {un:9.2} {:+9.2} {:8.2} {:7} {:6} {:17.1}  {}\n",
                                (l.energy() / f.energy() - 1.0) * 100.0,
                                l.work / (n * n) as f64 / (end / USUAL),
                                l.rounds,
                                l.h.iter().sum::<i64>() - f.h.iter().sum::<i64>(),
                                (l.rounds as f64 * 0.075 + l.work / (n * n) as f64 * 4096.0 * 0.98e-4) / end,
                                if sum > 0.0 {
                                    lv.iter().map(|v| format!("{:.0}%", v / sum * 100.0)).collect::<Vec<_>>().join(" ")
                                } else {
                                    String::new()
                                }
                            )
                        } else {
                            format!("  {label:32} BROKE\n")
                        };
                    }
                    text
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|t| t.join().unwrap())
            .collect()
    });
    for o in out {
        print!("{o}");
    }
}

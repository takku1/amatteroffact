// One body of soil, two ways to write it down: vertical intervals and material points (APIC transfers, MLS-MPM forces).
use std::time::Instant;
type V = [f64; 3];
type M = [[f64; 3]; 3];
const G: f64 = 9.81;
const RHO: f64 = 1600.0;
const EY: f64 = 1.0e6;
const NU: f64 = 0.3;
const PHI: f64 = 0.6109;
const C0: f64 = 5000.0;
const SOFT: f64 = 0.05;
const LX: f64 = 5.2;
const LY: f64 = 1.6;
const LZ: f64 = 1.8;
const BX: f64 = 3.2;
const H: f64 = 1.0;
const QMAX: f64 = 20000.0;
const SPEC: usize = 3; // species: quartz, clay, water, in whole micrograms
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn mul(a: &M, b: &M) -> M {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                r[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    r
}
fn tr_(a: &M) -> M {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = a[j][i];
        }
    }
    r
}
fn det(a: &M) -> f64 {
    a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
}
fn eig(mut a: M) -> (V, M) {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..12 {
        let off = a[0][1].abs() + a[0][2].abs() + a[1][2].abs();
        if off < 1e-14 {
            break;
        }
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if a[p][q].abs() < 1e-300 {
                continue;
            }
            let th = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = th.signum() / (th.abs() + (th * th + 1.0).sqrt());
            let t = if th == 0.0 { 1.0 } else { t };
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for k in 0..3 {
                let (x, y) = (a[k][p], a[k][q]);
                a[k][p] = c * x - s * y;
                a[k][q] = s * x + c * y;
            }
            for k in 0..3 {
                let (x, y) = (a[p][k], a[q][k]);
                a[p][k] = c * x - s * y;
                a[q][k] = s * x + c * y;
            }
            for k in 0..3 {
                let (x, y) = (v[k][p], v[k][q]);
                v[k][p] = c * x - s * y;
                v[k][q] = s * x + c * y;
            }
        }
    }
    ([a[0][0], a[1][1], a[2][2]], v)
}
fn solve3(i: M, b: V) -> V {
    let d = det(&i);
    if d.abs() < 1e-30 {
        return [0.0; 3];
    }
    let mut r = [0.0; 3];
    for k in 0..3 {
        let mut m = i;
        for j in 0..3 {
            m[j][k] = b[j];
        }
        r[k] = det(&m) / d;
    }
    r
}
fn moduli() -> (f64, f64) {
    (EY / (2.0 * (1.0 + NU)), EY / (3.0 * (1.0 - 2.0 * NU)))
}
#[derive(Clone)]
struct P {
    x: V,
    v: V,
    c: M,
    b: M,
    vol0: f64,
    m: f64,
    spec: [i64; SPEC],
    ep: f64,
    vc: f64,
    jt: f64,
    load: f64,
    el: f64,
}
/// A piece of a column: what it is made of in whole units, where it lies, its history, and how it moves.
#[derive(Clone, Debug)]
struct Iv {
    z: f64,
    h: f64,
    spec: [i64; SPEC],
    ep: f64,
    p: V,
    s: V,
    k: f64,
    load: f64,
}
fn mass(s: &[i64; SPEC]) -> f64 {
    s.iter().sum::<i64>() as f64 * 1e-9
}
/// Splits whole units in given shares; the parts always add up.
fn split(n: i64, w: &[f64]) -> Vec<i64> {
    let t: f64 = w.iter().sum();
    let mut out = vec![];
    let (mut acc, mut done) = (0.0, 0i64);
    for (i, x) in w.iter().enumerate() {
        acc += x / t;
        let to = if i + 1 == w.len() { n } else { (n as f64 * acc).round() as i64 };
        out.push(to - done);
        done = to;
    }
    out
}
#[derive(Clone, Copy)]
struct Knobs {
    border: f64,
    ring: i32,
    coarse: bool,
}
fn knobs() -> Knobs {
    let e = |n: &str, d: f64| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    Knobs { border: e("BORDER", 0.002), ring: e("RING", 0.0) as i32, coarse: e("COARSE", 1.0) > 0.0 }
}
struct Sim {
    seen: Vec<f64>,
    dx: f64,
    n: [usize; 3],
    pts: Vec<P>,
    iv: Vec<Vec<Iv>>,
    nc: [usize; 2],
    held: Vec<bool>,
    hit: Vec<V>,
    t: f64,
    dt: f64,
    plastic: f64,
    work: f64,
    ground: V,
    booked: f64,
    threads: usize,
    conv_t: f64,
    psteps: u64,
    log: Vec<String>,
}
impl Sim {
    fn new(dx: f64, threads: usize) -> Self {
        let nc = [(LX / dx).round() as usize, (LY / dx).round() as usize];
        let n = [nc[0] + 5, nc[1] + 5, (LZ / dx).round() as usize + 5];
        let c = (EY * (1.0 - NU) / ((1.0 + NU) * (1.0 - 2.0 * NU)) / RHO).sqrt();
        let unit = RHO * dx * dx * H * 1e9;
        let mut iv = vec![vec![]; nc[0] * nc[1]];
        for j in 0..nc[1] {
            for i in 0..nc[0] {
                if (i as f64 + 0.5) * dx < BX {
                    let load = if Self::loaded(i, j, dx) { dx * dx } else { 0.0 };
                    iv[j * nc[0] + i].push(Iv {
                        z: 0.0,
                        h: H,
                        spec: [
                            (unit * 0.7) as i64 + (i * j % 7) as i64,
                            (unit * 0.2) as i64,
                            (unit * 0.1) as i64 + (i % 5) as i64,
                        ],
                        ep: 0.0,
                        p: [0.0; 3],
                        s: [0.0; 3],
                        k: 0.0,
                        load,
                    });
                }
            }
        }
        let mut s = Sim {
            seen: vec![0.0; 2000],
            dx,
            n,
            pts: vec![],
            iv,
            nc,
            held: vec![],
            hit: vec![],
            t: 0.0,
            dt: 0.25 * dx / c * std::env::var("DT").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1.0),
            plastic: 0.0,
            work: 0.0,
            ground: [0.0; 3],
            booked: 0.0,
            threads,
            conv_t: 0.0,
            psteps: 0,
            log: vec![],
        };
        s.mark();
        s
    }
    fn loaded(i: usize, j: usize, dx: f64) -> bool {
        let (x, y) = ((i as f64 + 0.5) * dx, (j as f64 + 0.5) * dx);
        x > BX - 0.4 && x < BX && (y - LY / 2.0).abs() < 0.4
    }
    fn q(&self) -> f64 {
        let t = self.t;
        if t < 0.3 {
            QMAX * t / 0.3
        } else if t < 0.6 {
            QMAX
        } else {
            0.0
        }
    }
    fn id(&self, i: usize, j: usize, k: usize) -> usize {
        (k * self.n[1] + j) * self.n[0] + i
    }
    fn mark(&mut self) {
        let [a, b] = self.nc;
        self.held = vec![false; self.n[0] * self.n[1] * self.n[2]];
        self.hit = vec![[0.0; 3]; self.held.len()];
        for j in 0..b {
            for i in 0..a {
                for p in self.iv[j * a + i].clone() {
                    let k0 = (p.z / self.dx - 1e-6).ceil().max(0.0) as usize;
                    let k1 = ((p.z + p.h) / self.dx + 1e-6).floor() as usize;
                    for k in k0..=k1 {
                        for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            let q = self.id(i + di + 2, j + dj + 2, k + 2);
                            self.held[q] = true;
                        }
                    }
                }
            }
        }
    }
    /// Pressure at rest: the weight above, and what stands on top.
    fn to_points(&mut self, cols: &[usize], prestress: bool) {
        let t0 = Instant::now();
        let dx = self.dx;
        let (g, k) = moduli();
        let qn = self.q();
        for &c in cols {
            let (i, j) = (c % self.nc[0], c / self.nc[0]);
            let list = std::mem::take(&mut self.iv[c]);
            for (n, p) in list.iter().enumerate() {
                let above: f64 = list[n + 1..]
                    .iter()
                    .filter(|q| (q.z - (p.z + p.h)).abs() < 0.01 * dx || true)
                    .map(|q| mass(&q.spec))
                    .sum::<f64>()
                    * G
                    / (dx * dx)
                    + list[n..].iter().map(|q| q.load).sum::<f64>() * qn / (dx * dx);
                let nz = ((p.h / (dx / 2.0)).round() as usize).max(1);
                let np = nz * 4;
                let m = mass(&p.spec);
                let parts: Vec<Vec<i64>> = p.spec.iter().map(|&s| split(s, &vec![1.0; np])).collect();
                let mid = [(i as f64 + 0.5) * dx, (j as f64 + 0.5) * dx, p.z + p.h / 2.0];
                let from = self.pts.len();
                for q in 0..np {
                    let kz = q / 4;
                    let x = [
                        (i as f64 + 0.25 + 0.5 * (q % 2) as f64) * dx,
                        (j as f64 + 0.25 + 0.5 * (q / 2 % 2) as f64) * dx,
                        p.z + (kz as f64 + 0.5) * p.h / nz as f64,
                    ];
                    let spec = [parts[0][q], parts[1][q], parts[2][q]];
                    let sz = -(above + RHO * G * (p.z + p.h - x[2]));
                    let k0 = 1.0 - PHI.sin();
                    let s = [k0 * sz, k0 * sz, sz];
                    let mean = (s[0] + s[1] + s[2]) / 3.0;
                    let mut b = [[0.0; 3]; 3];
                    for a in 0..3 {
                        let e = if prestress { (s[a] - mean) / (2.0 * g) + mean / (3.0 * k) } else { 0.0 };
                        b[a][a] = (2.0 * e).exp();
                    }
                    let jj = (b[0][0] * b[1][1] * b[2][2]).sqrt();
                    let vol = dx * dx * p.h / np as f64;
                    let top = kz + 1 == nz && p.load > 0.0;
                    self.pts.push(P {
                        x,
                        v: [0.0; 3],
                        c: [[0.0; 3]; 3],
                        b,
                        vol0: vol / jj,
                        m: mass(&spec),
                        spec,
                        ep: p.ep,
                        vc: 0.0,
                        jt: jj,
                        load: if top { p.load / 4.0 } else { 0.0 },
                        el: 0.0,
                    });
                }
                // Motion: the same momentum and spin; what could not be resolved stays a number.
                let new = &mut self.pts[from..];
                let com = (0..3).map(|a| new.iter().map(|q| q.m * q.x[a]).sum::<f64>() / m).collect::<Vec<_>>();
                let mut inertia = [[0.0; 3]; 3];
                for q in new.iter() {
                    let r = [q.x[0] - com[0], q.x[1] - com[1], q.x[2] - com[2]];
                    let rr = r[0] * r[0] + r[1] * r[1] + r[2] * r[2];
                    for a in 0..3 {
                        for b in 0..3 {
                            inertia[a][b] += q.m * (if a == b { rr } else { 0.0 } - r[a] * r[b]);
                        }
                    }
                }
                let moved = [(com[0] - mid[0]), (com[1] - mid[1]), (com[2] - mid[2])];
                let sp = cross(moved, p.p);
                for a in 0..3 {
                    inertia[a][a] += 0.5 * m * dx * dx;
                }
                let w = solve3(inertia, [p.s[0] - sp[0], p.s[1] - sp[1], p.s[2] - sp[2]]);
                for q in new.iter_mut() {
                    let r = [q.x[0] - com[0], q.x[1] - com[1], q.x[2] - com[2]];
                    let wr = cross(w, r);
                    for a in 0..3 {
                        q.v[a] = p.p[a] / m + wr[a];
                    }
                    q.c = [[0.0, -w[2], w[1]], [w[2], 0.0, -w[0]], [-w[1], w[0], 0.0]];
                }
                let ke: f64 = new
                    .iter()
                    .map(|q| {
                        0.5 * q.m
                            * (q.v[0] * q.v[0]
                                + q.v[1] * q.v[1]
                                + q.v[2] * q.v[2]
                                + dx * dx / 4.0 * q.c.iter().flatten().map(|x| x * x).sum::<f64>())
                    })
                    .sum();
                let had = p.k + 0.5 * (p.p[0] * p.p[0] + p.p[1] * p.p[1] + p.p[2] * p.p[2]) / m;
                self.booked += had - ke;
            }
        }
        self.mark();
        self.conv_t += t0.elapsed().as_secs_f64();
    }
    /// Each point is a box half a cell wide; its whole units are shared between the columns it covers.
    fn to_intervals(&mut self, cols: &[bool]) {
        let t0 = Instant::now();
        let dx = self.dx;
        let a = self.nc[0];
        let bins = (2.0 * LZ / dx) as usize + 2;
        let mut bin: std::collections::BTreeMap<(usize, usize), ([i64; SPEC], f64, f64, V, V, f64, f64, f64)> =
            Default::default();
        let g = moduli();
        let _ = g;
        let mut keep = vec![];
        let old = std::mem::take(&mut self.pts);
        for q in old {
            let ci = ((q.x[0] / dx) as usize).min(a - 1);
            let cj = ((q.x[1] / dx) as usize).min(self.nc[1] - 1);
            if !cols[cj * a + ci] {
                keep.push(q);
                continue;
            }
            let mut tgt = vec![];
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let (x, y) = (q.x[0] + sx * dx * 0.125, q.x[1] + sy * dx * 0.125);
                let (i, j) = ((x / dx).floor(), (y / dx).floor());
                let c = if i < 0.0 || j < 0.0 || i as usize >= a || j as usize >= self.nc[1] || !cols[j as usize * a + i as usize]
                {
                    cj * a + ci
                } else {
                    j as usize * a + i as usize
                };
                tgt.push(c);
            }
            tgt.sort();
            let mut u: Vec<(usize, f64)> = vec![];
            for c in tgt {
                if let Some(l) = u.last_mut() {
                    if l.0 == c {
                        l.1 += 0.25;
                        continue;
                    }
                }
                u.push((c, 0.25));
            }
            let w: Vec<f64> = u.iter().map(|x| x.1).collect();
            let parts: Vec<Vec<i64>> = q.spec.iter().map(|&s| split(s, &w)).collect();
            let kb = ((2.0 * q.x[2] / dx).max(0.0) as usize).min(bins - 1);
            let d = dx * dx / 4.0;
            let ax = [q.c[2][1] - q.c[1][2], q.c[0][2] - q.c[2][0], q.c[1][0] - q.c[0][1]];
            self.booked += q.el;
            for (n, (c, f)) in u.iter().enumerate() {
                let sp = [parts[0][n], parts[1][n], parts[2][n]];
                let m = mass(&sp);
                let e = bin.entry((*c, kb)).or_insert(([0; SPEC], 0.0, 0.0, [0.0; 3], [0.0; 3], 0.0, 0.0, 0.0));
                for s in 0..SPEC {
                    e.0[s] += sp[s];
                }
                e.1 += q.vol0 * q.jt.clamp(0.8, 1.5) * f;
                e.2 += m * q.ep;
                for k in 0..3 {
                    e.3[k] += m * q.v[k];
                }
                let l = cross(q.x, q.v);
                for k in 0..3 {
                    e.4[k] += m * (l[k] + d * ax[k]);
                }
                let cc: f64 = q.c.iter().flatten().map(|x| x * x).sum();
                e.5 += 0.5 * m * (q.v[0] * q.v[0] + q.v[1] * q.v[1] + q.v[2] * q.v[2] + d * cc);
                e.6 += q.load * f;
                e.7 += m * q.x[2];
            }
        }
        self.pts = keep;
        let list: Vec<_> = bin.into_iter().collect();
        let mut i = 0;
        while i < list.len() {
            let c = list[i].0 .0;
            let mut j = i;
            while j < list.len() && list[j].0 .0 == c {
                j += 1;
            }
            let mut pieces: Vec<(usize, usize, ([i64; SPEC], f64, f64, V, V, f64, f64, f64))> = vec![];
            for l in &list[i..j] {
                let kb = l.0 .1;
                let ep = l.1 .2 / mass(&l.1 .0).max(1e-30);
                if let Some(p) = pieces.last_mut() {
                    let pe = p.2 .2 / mass(&p.2 .0).max(1e-30);
                    let bond = |e: f64| (1.0 - e / SOFT).max(0.0);
                    if kb <= p.1 + 2 && (bond(ep) - bond(pe)).abs() < 0.34 {
                        p.1 = kb;
                        for s in 0..SPEC {
                            p.2 .0[s] += l.1 .0[s];
                        }
                        p.2 .1 += l.1 .1;
                        p.2 .2 += l.1 .2;
                        for k in 0..3 {
                            p.2 .3[k] += l.1 .3[k];
                            p.2 .4[k] += l.1 .4[k];
                        }
                        p.2 .5 += l.1 .5;
                        p.2 .6 += l.1 .6;
                        p.2 .7 += l.1 .7;
                        continue;
                    }
                }
                pieces.push((kb, kb, l.1.clone()));
            }
            let mut top = 0.0;
            let mut last = 0usize;
            for (n, (k0, k1, e)) in pieces.into_iter().enumerate() {
                let m = mass(&e.0);
                let gap = if n == 0 { k0 > 1 } else { k0 > last + 2 };
                let h = e.1 / (dx * dx);
                let cm = e.7 / m - h / 2.0;
                let z = if gap || cm - top > dx { cm.max(top) } else { top };
                let mid = [(c % a) as f64 * dx + dx / 2.0, (c / a) as f64 * dx + dx / 2.0, z + h / 2.0];
                let lp = cross(mid, e.3);
                let s = [e.4[0] - lp[0], e.4[1] - lp[1], e.4[2] - lp[2]];
                let k = e.5 - 0.5 * (e.3[0].powi(2) + e.3[1].powi(2) + e.3[2].powi(2)) / m;
                self.booked += G * (e.7 - m * mid[2]);
                self.iv[c].push(Iv { z, h, spec: e.0, ep: e.2 / m, p: e.3, s, k, load: e.6 });
                top = z + h;
                last = k1;
            }
            i = j;
        }
        self.mark();
        self.conv_t += t0.elapsed().as_secs_f64();
    }
    /// Matter at rest hands its last motion to the ground, and the energy of it to heat.
    fn rest(&mut self) {
        for c in &mut self.iv {
            for p in c.iter_mut() {
                let m = mass(&p.spec);
                for a in 0..3 {
                    self.ground[a] += p.p[a];
                }
                self.booked += p.k + 0.5 * (p.p[0].powi(2) + p.p[1].powi(2) + p.p[2].powi(2)) / m;
                p.p = [0.0; 3];
                p.s = [0.0; 3];
                p.k = 0.0;
            }
        }
    }
    fn step(&mut self, free: bool) {
        let (dx, dt, n) = (self.dx, self.dt, self.n);
        let len = n[0] * n[1] * n[2];
        let (gm, km) = moduli();
        let q = if free { 0.0 } else { self.q() };
        let th = self.threads;
        let np = self.pts.len();
        if np == 0 {
            self.t += dt;
            return;
        }
        let size = np.div_ceil(th);
        let ker = |x: &V| {
            let mut b = [0usize; 3];
            let mut w = [[0.0; 3]; 3];
            let mut f = [0.0; 3];
            for a in 0..3 {
                let s = x[a] / dx + 2.0;
                let i = (s - 0.5).floor();
                b[a] = i as usize;
                f[a] = s - i;
                let z = f[a];
                w[0][a] = 0.5 * (1.5 - z) * (1.5 - z);
                w[1][a] = 0.75 - (z - 1.0) * (z - 1.0);
                w[2][a] = 0.5 * (z - 0.5) * (z - 0.5);
            }
            (b, w, f)
        };
        let grids: Vec<Vec<[f64; 4]>> = std::thread::scope(|s| {
            let hs: Vec<_> = self
                .pts
                .chunks(size)
                .map(|ch| {
                    s.spawn(move || {
                        let mut g = vec![[0.0; 4]; len];
                        for p in ch {
                            let (b, w, f) = ker(&p.x);
                            let (l, vv) = eig(p.b);
                            let e = [0.5 * l[0].ln(), 0.5 * l[1].ln(), 0.5 * l[2].ln()];
                            let t = e[0] + e[1] + e[2];
                            let mut tau = [[0.0; 3]; 3];
                            for a in 0..3 {
                                let s = 2.0 * gm * (e[a] - t / 3.0) + km * t;
                                for i in 0..3 {
                                    for j in 0..3 {
                                        tau[i][j] += s * vv[i][a] * vv[j][a];
                                    }
                                }
                            }
                            let k = -dt * p.vol0 * 4.0 / (dx * dx);
                            for i in 0..3 {
                                for j in 0..3 {
                                    for kk in 0..3 {
                                        let wt = w[i][0] * w[j][1] * w[kk][2];
                                        let d = [(i as f64 - f[0]) * dx, (j as f64 - f[1]) * dx, (kk as f64 - f[2]) * dx];
                                        let o = &mut g[((b[2] + kk) * n[1] + b[1] + j) * n[0] + b[0] + i];
                                        o[3] += wt * p.m;
                                        for a in 0..3 {
                                            let mut m = p.m * p.v[a];
                                            for c in 0..3 {
                                                m += (k * tau[a][c] + p.m * p.c[a][c]) * d[c];
                                            }
                                            o[a] += wt * m;
                                        }
                                        o[2] += -wt * dt * (if free { 0.0 } else { p.m * G } + p.load * q);
                                    }
                                }
                            }
                        }
                        g
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let mut g = vec![[0.0; 4]; len];
        for x in &grids {
            for (a, b) in g.iter_mut().zip(x) {
                for k in 0..4 {
                    a[k] += b[k];
                }
            }
        }
        for k in 0..n[2] {
            for j in 0..n[1] {
                for i in 0..n[0] {
                    let id = (k * n[1] + j) * n[0] + i;
                    let m = g[id][3];
                    if m <= 0.0 {
                        continue;
                    }
                    let p = [g[id][0], g[id][1], g[id][2]];
                    let mut v = [p[0] / m, p[1] / m, p[2] / m];
                    if !free {
                        if k <= 2 || i <= 2 || self.held[id] {
                            v = [0.0; 3];
                            if self.held[id] && k > 2 {
                                for a in 0..3 {
                                    self.hit[id][a] += p[a];
                                }
                            }
                        }
                        if j <= 2 || j >= n[1] - 3 {
                            v[1] = 0.0;
                        }
                    }
                    for a in 0..3 {
                        self.ground[a] += p[a] - m * v[a];
                        g[id][a] = v[a];
                    }
                }
            }
        }
        let gr = &g;
        let al = PHI.tan() / (9.0 + 12.0 * PHI.tan().powi(2)).sqrt();
        let kc = 3.0 * C0 / (9.0 + 12.0 * PHI.tan().powi(2)).sqrt();
        let r: Vec<(f64, f64)> = std::thread::scope(|s| {
            let hs: Vec<_> = self
                .pts
                .chunks_mut(size)
                .map(|ch| {
                    s.spawn(move || {
                        let mut dis = 0.0;
                        let mut wk = 0.0;
                        for p in ch {
                            let (b, w, f) = ker(&p.x);
                            let mut v = [0.0; 3];
                            let mut c = [[0.0; 3]; 3];
                            for i in 0..3 {
                                for j in 0..3 {
                                    for kk in 0..3 {
                                        let wt = w[i][0] * w[j][1] * w[kk][2];
                                        let o = &gr[((b[2] + kk) * n[1] + b[1] + j) * n[0] + b[0] + i];
                                        let d = [i as f64 - f[0], j as f64 - f[1], kk as f64 - f[2]];
                                        for a in 0..3 {
                                            v[a] += wt * o[a];
                                            for e in 0..3 {
                                                c[a][e] += 4.0 / dx * wt * o[a] * d[e];
                                            }
                                        }
                                    }
                                }
                            }
                            p.v = v;
                            p.c = c;
                            for a in 0..3 {
                                p.x[a] += dt * v[a];
                            }
                            wk -= dt * v[2] * p.load * q;
                            let mut f = [[0.0; 3]; 3];
                            for i in 0..3 {
                                for j in 0..3 {
                                    f[i][j] = dt * c[i][j] + if i == j { 1.0 } else { 0.0 };
                                }
                            }
                            p.jt *= det(&f);
                            p.b = mul(&mul(&f, &p.b), &tr_(&f));
                            let (l, vv) = eig(p.b);
                            let mut e = [0.5 * l[0].ln(), 0.5 * l[1].ln(), 0.5 * l[2].ln()];
                            let e0 = e;
                            for a in 0..3 {
                                e[a] += p.vc / 3.0;
                            }
                            let t = e[0] + e[1] + e[2];
                            let coh = kc * (1.0 - p.ep / SOFT).max(0.0);
                            let pr = -km * t;
                            let apex = -coh / (3.0 * al);
                            let dev = [e[0] - t / 3.0, e[1] - t / 3.0, e[2] - t / 3.0];
                            let nd = (dev[0] * dev[0] + dev[1] * dev[1] + dev[2] * dev[2]).sqrt();
                            let en = |e: &V| {
                                let t = e[0] + e[1] + e[2];
                                let d2 = e.iter().map(|x| (x - t / 3.0) * (x - t / 3.0)).sum::<f64>();
                                gm * d2 + 0.5 * km * t * t
                            };
                            let before = if pr <= apex { en(&e0) } else { en(&e) };
                            if pr <= apex {
                                let ta = -apex / km;
                                p.vc = t - ta;
                                e = [ta / 3.0; 3];
                                p.ep += nd * 0.8165;
                            } else {
                                p.vc = 0.0;
                                let j2 = nd * gm * std::f64::consts::SQRT_2;
                                let max = coh + 3.0 * al * pr;
                                if j2 > max {
                                    let r = max / j2;
                                    for a in 0..3 {
                                        e[a] = t / 3.0 + dev[a] * r;
                                    }
                                    p.ep += nd * (1.0 - r) * 0.8165;
                                }
                            }
                            p.el = p.vol0 * en(&e);
                            dis += p.vol0 * before - p.el;
                            let mut bb = [[0.0; 3]; 3];
                            for a in 0..3 {
                                let s = (2.0 * e[a]).exp();
                                for i in 0..3 {
                                    for j in 0..3 {
                                        bb[i][j] += s * vv[i][a] * vv[j][a];
                                    }
                                }
                            }
                            p.b = bb;
                        }
                        (dis, wk)
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for (a, b) in r {
            self.plastic += a;
            self.work += b;
        }
        self.t += dt;
        self.psteps += np as u64;
    }
    fn species(&self) -> [i64; SPEC] {
        let mut t = [0; SPEC];
        for s in self.pts.iter().map(|p| p.spec).chain(self.iv.iter().flatten().map(|p| p.spec)) {
            for k in 0..SPEC {
                t[k] += s[k];
            }
        }
        t
    }
    /// kinetic, potential, elastic
    fn energy(&self) -> V {
        let d = self.dx * self.dx / 4.0;
        let mut e = [0.0; 3];
        for p in &self.pts {
            e[0] += 0.5 * p.m * (p.v.iter().map(|x| x * x).sum::<f64>() + d * p.c.iter().flatten().map(|x| x * x).sum::<f64>());
            e[1] += p.m * G * p.x[2];
            e[2] += p.el;
        }
        for p in self.iv.iter().flatten() {
            let m = mass(&p.spec);
            e[1] += m * G * (p.z + p.h / 2.0);
            e[0] += p.k + 0.5 * p.p.iter().map(|x| x * x).sum::<f64>() / m;
        }
        e
    }
    fn momentum(&self) -> (V, V) {
        let d = self.dx * self.dx / 4.0;
        let (mut a, mut l) = ([0.0; 3], [0.0; 3]);
        for p in &self.pts {
            let c = cross(p.x, p.v);
            let ax = [p.c[2][1] - p.c[1][2], p.c[0][2] - p.c[2][0], p.c[1][0] - p.c[0][1]];
            for k in 0..3 {
                a[k] += p.m * p.v[k];
                l[k] += p.m * (c[k] + d * ax[k]);
            }
        }
        for (c, v) in self.iv.iter().enumerate() {
            for p in v {
                let mid = [((c % self.nc[0]) as f64 + 0.5) * self.dx, ((c / self.nc[0]) as f64 + 0.5) * self.dx, p.z + p.h / 2.0];
                let q = cross(mid, p.p);
                for k in 0..3 {
                    a[k] += p.p[k];
                    l[k] += q[k] + p.s[k];
                }
            }
        }
        (a, l)
    }
    /// Volume of matter over a map of cells `w` wide, as mean height.
    fn map(&self, w: f64) -> Vec<f64> {
        let (a, b) = ((LX / w).round() as usize, (LY / w).round() as usize);
        let mut m = vec![0.0; a * b];
        for p in &self.pts {
            let (i, j) = (((p.x[0] / w) as usize).min(a - 1), ((p.x[1] / w) as usize).min(b - 1));
            m[j * a + i] += p.m / RHO / (w * w);
        }
        for (c, v) in self.iv.iter().enumerate() {
            let (i, j) = (
                (((c % self.nc[0]) as f64 + 0.5) * self.dx / w) as usize,
                (((c / self.nc[0]) as f64 + 0.5) * self.dx / w) as usize,
            );
            for p in v {
                m[j * a + i] += mass(&p.spec) / RHO / (w * w);
            }
        }
        m
    }
    fn tiles(&self) -> ([usize; 2], usize) {
        let s = (0.2 / self.dx).round() as usize;
        ([self.nc[0] / s, self.nc[1] / s], s)
    }
    fn cols_of(&self, t: usize) -> Vec<usize> {
        let (tn, s) = self.tiles();
        let (x, y) = (t % tn[0], t / tn[0]);
        (0..s * s).map(|q| (y * s + q / s) * self.nc[0] + x * s + q % s).collect()
    }
    /// Which tiles of intervals can no longer be trusted to stand still, from strength alone.
    fn fails(&mut self, span: f64) -> Vec<usize> {
        let (tn, s) = self.tiles();
        let w = 0.2;
        let hm = self.map(w);
        let ka = (std::f64::consts::FRAC_PI_4 - PHI / 2.0).tan();
        let mut out = vec![false; tn[0] * tn[1]];
        let q = self.q();
        for t in 0..out.len() {
            let cols = self.cols_of(t);
            let list: Vec<&Iv> = cols.iter().flat_map(|&c| &self.iv[c]).collect();
            if list.is_empty() {
                continue;
            }
            let m: f64 = list.iter().map(|p| mass(&p.spec)).sum();
            let top = cols.iter().flat_map(|&c| &self.iv[c]).map(|p| p.z + p.h).fold(0.0, f64::max);
            let coh = C0 * list.iter().map(|p| mass(&p.spec) * (1.0 - p.ep / SOFT).max(0.0)).sum::<f64>() / m;
            let load = list.iter().map(|p| p.load).sum::<f64>() * q / (w * w);
            let (x, y) = (t % tn[0], t / tn[0]);
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (a, b) = (x as i32 + dx, y as i32 + dy);
                if a < 0 || b < 0 || a >= tn[0] as i32 || b >= tn[1] as i32 {
                    continue;
                }
                let drop = top - hm[b as usize * tn[0] + a as usize];
                // Active earth pressure on the bare part of the face, against its bonds. A little early is safe.
                let bare = drop - w * PHI.tan();
                if bare > 0.0 && (RHO * G * bare + load) * ka * ka * 1.2 > 2.0 * coh * ka {
                    let reach = ((bare * ka + 0.2) / w).ceil() as i32;
                    for r in 0..=reach {
                        for side in -1..=1 {
                            let (a, b) = (x as i32 - dx * r + dy * side, y as i32 - dy * r + dx * side);
                            if a >= 0 && b >= 0 && a < tn[0] as i32 && b < tn[1] as i32 {
                                out[b as usize * tn[0] + a as usize] = true;
                            }
                        }
                    }
                }
            }
        }
        // Pushed or dragged by resolved matter harder than its own strength allows.
        for t in 0..out.len() {
            let cols = self.cols_of(t);
            if cols.iter().all(|&c| self.iv[c].is_empty()) {
                continue;
            }
            let mut f = [0.0; 3];
            let mut area = 0.0;
            let (x0, y0) = ((t % tn[0]) * s, (t / tn[0]) * s);
            for k in 3..self.n[2] {
                for j in y0..y0 + s {
                    for i in x0..x0 + s + 1 {
                        let h = self.hit[self.id(i + 2, j + 2, k)];
                        if h != [0.0; 3] {
                            area += self.dx * self.dx;
                            for a in 0..3 {
                                f[a] += h[a] / span;
                            }
                        }
                    }
                }
            }
            if area > 0.02 {
                let (nn, sh) = (f[0].abs(), (f[1] * f[1] + f[2] * f[2]).sqrt());
                let coh = C0;
                if sh > 0.9 * (coh * area + nn * PHI.tan()) {
                    out[t] = true;
                }
            }
        }
        // Yielding that touches the border: what lies behind it cannot be trusted to stay as it is.
        let kn = knobs();
        let mut peak = vec![(0.0, 0.0); out.len()];
        for p in &self.pts {
            let t = ((p.x[1] / w) as usize).min(tn[1] - 1) * tn[0] + ((p.x[0] / w) as usize).min(tn[0] - 1);
            peak[t].0 += p.m * p.ep.min(2.0);
            peak[t].1 += p.m;
        }
        for t in 0..out.len() {
            let e = if peak[t].1 > 0.0 { peak[t].0 / peak[t].1 } else { 0.0 };
            let grown = e - self.seen[t];
            self.seen[t] = e;
            if peak[t].1 > 0.0 && grown > kn.border {
                let (x, y) = ((t % tn[0]) as i32, (t / tn[0]) as i32);
                for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (a, b) = (x + a, y + b);
                    if a >= 0 && b >= 0 && a < tn[0] as i32 && b < tn[1] as i32 {
                        out[b as usize * tn[0] + a as usize] = true;
                    }
                }
            }
        }
        for _ in 0..kn.ring {
            let was = out.clone();
            if !(0..out.len()).any(|t| was[t] && self.cols_of(t).iter().any(|&c| !self.iv[c].is_empty())) {
                break;
            }
            for t in 0..out.len() {
                if was[t] {
                    let (x, y) = ((t % tn[0]) as i32, (t / tn[0]) as i32);
                    for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (a, b) = (x + a, y + b);
                        if a >= 0 && b >= 0 && a < tn[0] as i32 && b < tn[1] as i32 {
                            out[b as usize * tn[0] + a as usize] = true;
                        }
                    }
                }
            }
        }
        for h in &mut self.hit {
            *h = [0.0; 3];
        }
        (0..out.len()).filter(|&t| out[t] && self.cols_of(t).iter().any(|&c| !self.iv[c].is_empty())).collect()
    }
}
fn dist(a: &[f64], b: &[f64]) -> (f64, f64) {
    let s: f64 = a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f64>() * 0.04;
    (s, (a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>() / a.len() as f64).sqrt())
}
fn report(name: &str, s: &Sim, sp0: [i64; SPEC], e0: V, wall: f64) {
    let e = s.energy();
    let sp = s.species();
    let m = s.map(0.2);
    let toe = (0..m.len()).filter(|&i| m[i] > 0.02).map(|i| (i % 26) as f64 * 0.2 + 0.2).fold(0.0, f64::max);
    let moved: f64 = (0..m.len()).filter(|i| i % 26 >= 16).map(|i| m[i] * 0.04).sum();
    let lost = e0[0] + e0[1] + e0[2] + s.work - e.iter().sum::<f64>();
    println!("{name}: species off by {:?}; fallen {moved:.3} m3, toe {toe:.1} m; energy given up {lost:.0} J = plastic {:.0} + at transitions {:.1} + numerical {:.0}; kinetic {:.2} J; {:.1} M point-steps, conversion {:.1} ms, wall {wall:.1} s",[0,1,2].map(|k|sp[k]-sp0[k]),s.plastic,s.booked,lost-s.plastic-s.booked,e[0],s.psteps as f64/1e6,s.conv_t*1e3);
}
fn run(name: &str, dx: f64, adaptive: bool, prestress: bool, th: usize, end: f64) -> Vec<f64> {
    let t0 = Instant::now();
    let mut s = Sim::new(dx, th);
    let sp0 = s.species();
    let e0 = s.energy();
    let all: Vec<usize> = (0..s.iv.len()).collect();
    if !adaptive {
        s.to_points(&all, prestress);
    }
    let every = (0.01 / s.dt).round() as usize;
    let mut n = 0;
    let mut quiet: Vec<u32> = vec![0; 1000];
    let mut epw: Vec<f64> = vec![0.0; 1000];
    let mut most = 0;
    let mut worst: f64 = 0.0;
    let mut snaps = vec![];
    while s.t < end {
        let a = Instant::now();
        s.step(false);
        worst = worst.max(a.elapsed().as_secs_f64());
        n += 1;
        most = most.max(s.pts.len());
        if n % every == 0 && adaptive {
            let bad = s.fails(every as f64 * s.dt);
            let (tn, _) = s.tiles();
            if !bad.is_empty() {
                let cols: Vec<usize> = bad.iter().flat_map(|&t| s.cols_of(t)).filter(|&c| !s.iv[c].is_empty()).collect();
                let before = s.momentum();
                s.to_points(&cols, prestress);
                let _ = before;
                s.log.push(format!("t {:.2}: {} tiles to points, {} points", s.t, bad.len(), s.pts.len()));
                for t in &bad {
                    quiet[*t] = 0;
                }
            }
            // Rest: slow, no longer yielding, and would stand by its own strength.
            let mut ke = vec![(0.0, 0.0, 0.0); tn[0] * tn[1]];
            for p in &s.pts {
                let t = ((p.x[1] / 0.2) as usize).min(tn[1] - 1) * tn[0] + ((p.x[0] / 0.2) as usize).min(tn[0] - 1);
                ke[t].0 += p.m;
                ke[t].1 += p.m * p.v.iter().map(|x| x * x).sum::<f64>();
                ke[t].2 += p.m * p.ep.min(1.0);
            }
            for t in 0..ke.len() {
                let ep = if ke[t].0 > 0.0 { ke[t].2 / ke[t].0 } else { 0.0 };
                let ok = ke[t].0 > 0.0 && (ke[t].1 / ke[t].0).sqrt() < 0.01 && (ep - epw[t]).abs() < 2e-4;
                epw[t] = ep;
                quiet[t] = if ok { quiet[t] + 1 } else { 0 };
            }
            if s.t > 0.65 && knobs().coarse {
                let done: Vec<usize> = (0..ke.len()).filter(|&t| quiet[t] >= 10).collect();
                if !done.is_empty() {
                    let hm = s.map(0.2);
                    let ka = (std::f64::consts::FRAC_PI_4 - PHI / 2.0).tan();
                    let mut cols = vec![false; s.iv.len()];
                    let mut k = 0;
                    for &t in &done {
                        let ep = ke[t].2 / ke[t].0;
                        let coh = C0 * (1.0 - ep / SOFT).max(0.0);
                        let (x, y) = (t % tn[0], t / tn[0]);
                        let stands = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().all(|&(a, b)| {
                            let (a, b) = (x as i32 + a, y as i32 + b);
                            if a < 0 || b < 0 || a >= tn[0] as i32 || b >= tn[1] as i32 {
                                return true;
                            }
                            let bare = hm[t] - hm[b as usize * tn[0] + a as usize] - 0.2 * PHI.tan();
                            bare <= 0.0 || RHO * G * bare * ka * ka * 1.5 < 2.0 * coh * ka
                        });
                        if stands {
                            k += 1;
                            for c in s.cols_of(t) {
                                cols[c] = true;
                            }
                        }
                    }
                    if k > 0 {
                        s.to_intervals(&cols);
                        s.rest();
                        if s.log.len() < 60 {
                            let l = format!("t {:.2}: {k} tiles to intervals, {} points left", s.t, s.pts.len());
                            s.log.push(l);
                        }
                    }
                }
            }
        }
        if (n % (every * 50)) == 0 {
            snaps.push(s.pts.len());
        }
    }
    report(name, &s, sp0, e0, t0.elapsed().as_secs_f64());
    println!("   most points {most}, points every 0.5 s {snaps:?}, slowest step {:.1} ms, mean {:.2} ms, {} pieces, {} columns with a gap",worst*1e3,t0.elapsed().as_secs_f64()*1e3/n as f64,s.iv.iter().map(|c|c.len()).sum::<usize>(),s.iv.iter().filter(|c|c.windows(2).any(|w|w[1].z>w[0].z+w[0].h+1e-6)).count());
    for l in s.log.iter().take(12) {
        println!("   {l}");
    }
    s.map(0.2)
}
/// A clod in free flight, turning, with random motion inside. To intervals and back.
fn flight() {
    let dx = 0.1;
    let mut s = Sim::new(dx, 4);
    for c in &mut s.iv {
        c.clear();
    }
    let mut r = 12345u64;
    let mut rnd = || {
        r ^= r << 13;
        r ^= r >> 7;
        r ^= r << 17;
        (r % 1000001) as f64 / 1e6 - 0.5
    };
    for i in 0..8 {
        for j in 0..8 {
            for k in 0..12 {
                let x = [
                    2.0 + (i as f64 + 0.5) * 0.05 + 0.013,
                    0.6 + (j as f64 + 0.5) * 0.05 + 0.007,
                    0.5 + (k as f64 + 0.5) * 0.05 + 0.011,
                ];
                let w = [1.0, -2.0, 3.0];
                let q = cross(w, [x[0] - 2.2, x[1] - 0.8, x[2] - 0.8]);
                let v = [1.5 + q[0] + 0.2 * rnd(), 0.3 + q[1] + 0.2 * rnd(), -0.7 + q[2] + 0.2 * rnd()];
                let spec = [140_000_000 + (i * 7 + j) as i64, 40_000_001, 20_000_000 + k as i64];
                s.pts.push(P {
                    x,
                    v,
                    c: [[0.0; 3]; 3],
                    b: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    vol0: 0.05f64.powi(3),
                    m: mass(&spec),
                    spec,
                    ep: 0.01 * k as f64,
                    vc: 0.0,
                    jt: 1.0,
                    load: 0.0,
                    el: 0.0,
                });
            }
        }
    }
    s.mark();
    for _ in 0..50 {
        s.step(true);
    }
    let show = |n: &str, s: &Sim, b0: f64| {
        let (a, l) = s.momentum();
        let e = s.energy();
        let hist: f64 = s.pts.iter().map(|p| p.m * p.ep).chain(s.iv.iter().flatten().map(|p| mass(&p.spec) * p.ep)).sum();
        let vol: f64 = s.pts.iter().map(|p| p.vol0 * p.jt).chain(s.iv.iter().flatten().map(|p| p.h * dx * dx)).sum();
        println!("{n}: species {:?} momentum [{:.12} {:.12} {:.12}] spin [{:.12} {:.12} {:.12}] kinetic {:.6} J + unresolved {:.6} = {:.9}; potential {:.6}; damage {:.9}; volume {:.9}",s.species(),a[0],a[1],a[2],l[0],l[1],l[2],e[0]-s.iv.iter().flatten().map(|p|p.k).sum::<f64>(),s.iv.iter().flatten().map(|p|p.k).sum::<f64>()+b0,e[0]+b0,e[1],hist,vol);
    };
    show("points", &s, 0.0);
    let all = vec![true; s.iv.len()];
    let cols: Vec<usize> = (0..s.iv.len()).collect();
    let e0: f64 = s.energy()[0];
    let mut first = 0.0;
    for n in 1..=100 {
        s.booked = 0.0;
        let ke = s.energy()[0];
        s.to_intervals(&all);
        let pe = s.booked;
        if n == 1 {
            first = pe;
            show("intervals", &s, 0.0);
        }
        s.booked = 0.0;
        s.to_points(&cols, false);
        let left = s.booked;
        if n == 1 || n == 10 || n == 100 {
            show(&format!("points, change {n}"), &s, 0.0);
            println!("   this change: potential booked {pe:.4} J (first {first:.4}), kinetic {ke:.4} became {:.4} J resolved and {left:.4} J unresolved; resolved share of the start {:.1}%",s.energy()[0],100.0*s.energy()[0]/e0);
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "flight" => flight(),
        "one" => {
            let n = a[2].clone();
            let ad = n != "ref";
            let m = run(&n, 0.1, ad, true, a[3].parse().unwrap(), 2.0);
            std::fs::write(format!("{n}.txt"), m.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(" ")).unwrap();
        }
        "cmp" => {
            let rd = |n: &str| {
                std::fs::read_to_string(format!("{n}.txt")).unwrap().split(" ").map(|x| x.parse().unwrap()).collect::<Vec<f64>>()
            };
            let r = rd(&a[2]);
            for n in &a[3..] {
                let d = dist(&r, &rd(n));
                println!("{n} against {}: {:.4} m3 in the wrong place, rms {:.4} m", a[2], d.0, d.1);
            }
        }
        "fine" => {
            let dx: f64 = a[2].parse().unwrap();
            let ad = a[3] == "a";
            let m = run(&format!("{} {dx} m", a[3]), dx, ad, true, a[4].parse().unwrap(), 2.0);
            std::fs::write(format!("{}{}.txt", a[3], a[2]), m.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(" "))
                .unwrap();
        }
        _ => {}
    }
}

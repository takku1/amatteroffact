//! Research only: the engine does not use this. See ../README.md.
// A resolved reference: material points on a grid, with every path energy can take measured on its own.
#![allow(dead_code)]
mod bank;
mod math;
mod pieces;
mod simple;
use bank::*;
use math::*;
use pieces::*;
use simple::*;
use std::time::Instant;
const G: f64 = 9.81;
const RHO: f64 = 1600.0;
const NU: f64 = 0.3;
const SOFT: f64 = 0.05;
#[derive(Clone)]
struct P {
    x: V,
    v: V,
    c: M,
    b: M,
    vol0: f64,
    m: f64,
    ep: f64,
    vc: f64,
    load: f64,
    el: f64,
    units: i64,
    live: bool,
}
#[derive(Clone, Copy)]
struct Law {
    e: f64,
    phi: f64,
    coh: f64,
    plastic: bool,
}
impl Law {
    fn gk(&self) -> (f64, f64) {
        (self.e / (2.0 * (1.0 + NU)), self.e / (3.0 * (1.0 - 2.0 * NU)))
    }
    fn speed(&self) -> f64 {
        (self.e * (1.0 - NU) / ((1.0 + NU) * (1.0 - 2.0 * NU)) / RHO).sqrt()
    }
}
/// Energy, J. Creation is positive for `time`; all others are losses.
#[derive(Clone, Copy, Default, Debug)]
struct Book {
    to_grid: f64,
    to_points: f64,
    time: f64,
    walls: f64,
    plastic: f64,
    relax: f64,
    work: f64,
    rest: f64,
    changed: f64,
}
#[derive(Clone, Copy)]
struct Walls {
    floor: bool,
    back: bool,
    sides: bool,
    grav: bool,
}
struct Sim {
    dx: f64,
    dt: f64,
    n: [usize; 3],
    pts: Vec<P>,
    law: Law,
    w: Walls,
    rate: f64,
    th: usize,
    t: f64,
    book: Book,
    load: fn(f64) -> f64,
    asleep: std::collections::BTreeMap<(i64, i64, i64), Piece>,
    held: Vec<bool>,
    steps: u64,
    own: bool,
    turn: u8,
}
/// What happens to the part of a point's motion that the grid cannot show.
const REPAID: u8 = 0;
const CARRIED: u8 = 1;
const TURNED: u8 = 2;
const LIMITED: u8 = 3;
const OWN: u8 = 9;
fn strain(b: &M) -> (V, M) {
    let (l, v) = eig(*b);
    ([0.5 * l[0].ln(), 0.5 * l[1].ln(), 0.5 * l[2].ln()], v)
}
fn en(e: &V, g: f64, k: f64) -> f64 {
    let t = e[0] + e[1] + e[2];
    g * e.iter().map(|x| (x - t / 3.0).powi(2)).sum::<f64>() + 0.5 * k * t * t
}
fn build(d: &V, v: &M) -> M {
    let mut r = [[0.0; 3]; 3];
    for a in 0..3 {
        for i in 0..3 {
            for j in 0..3 {
                r[i][j] += d[a] * v[i][a] * v[j][a];
            }
        }
    }
    r
}
impl Sim {
    fn new(size: V, dx: f64, cfl: f64, law: Law, w: Walls, rate: f64, th: usize) -> Self {
        Sim {
            dx,
            dt: cfl * dx / law.speed(),
            n: size.map(|s| (s / dx).round() as usize + 5),
            pts: vec![],
            law,
            w,
            rate,
            th,
            t: 0.0,
            book: Book::default(),
            load: |_| 0.0,
            asleep: Default::default(),
            held: vec![],
            steps: 0,
            own: false,
            turn: TURNED,
        }
    }
    fn fill(&mut self, lo: V, hi: V, v: impl Fn(V) -> V) {
        let h = self.dx / 2.0;
        let k = [0, 1, 2].map(|a| ((hi[a] - lo[a]) / h).round() as usize);
        for z in 0..k[2] {
            for y in 0..k[1] {
                for x in 0..k[0] {
                    let p = [lo[0] + (x as f64 + 0.5) * h, lo[1] + (y as f64 + 0.5) * h, lo[2] + (z as f64 + 0.5) * h];
                    self.pts.push(P {
                        x: p,
                        v: v(p),
                        c: [[0.0; 3]; 3],
                        b: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        vol0: h * h * h,
                        m: RHO * h * h * h,
                        ep: 0.0,
                        vc: 0.0,
                        load: 0.0,
                        el: 0.0,
                        units: (RHO * h * h * h * 1e9) as i64 + (x * 7 + y) as i64 % 5,
                        live: true,
                    });
                }
            }
        }
    }
    fn energy(&self) -> V {
        let d = self.dx * self.dx / 4.0;
        let mut e = [0.0; 3];
        for p in &self.pts {
            e[0] += 0.5 * p.m * (p.v.iter().map(|x| x * x).sum::<f64>() + d * p.c.iter().flatten().map(|x| x * x).sum::<f64>());
            if self.w.grav {
                e[1] += p.m * G * p.x[2];
            }
            e[2] += p.el;
        }
        for p in self.asleep.values() {
            if self.w.grav {
                e[1] += G * p.at[2];
            }
            e[2] += p.el;
        }
        e
    }
    fn moments(&self) -> (V, V) {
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
        (a, l)
    }
    fn step(&mut self) {
        self.steps += self.pts.len() as u64;
        if self.pts.is_empty() {
            self.t += self.dt;
            return;
        }
        let (dx, dt, n) = (self.dx, self.dt, self.n);
        let len = n[0] * n[1] * n[2];
        let (gm, km) = self.law.gk();
        let q = (self.load)(self.t);
        let gz = if self.w.grav { G } else { 0.0 };
        let size = self.pts.len().div_ceil(self.th);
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
        let ke0 = self.energy()[0];
        // Points to grid: momentum and force kept apart.
        let grids: Vec<Vec<[f64; 7]>> = std::thread::scope(|s| {
            let hs: Vec<_> = self
                .pts
                .chunks(size)
                .map(|ch| {
                    s.spawn(move || {
                        let mut g = vec![[0.0; 7]; len];
                        for p in ch {
                            let (b, w, f) = ker(&p.x);
                            let (e, vv) = strain(&p.b);
                            let t = e[0] + e[1] + e[2];
                            let tau = build(&[0, 1, 2].map(|a| 2.0 * gm * (e[a] - t / 3.0) + km * t), &vv);
                            let k = -p.vol0 * 4.0 / (dx * dx);
                            for i in 0..3 {
                                for j in 0..3 {
                                    for kk in 0..3 {
                                        let wt = w[i][0] * w[j][1] * w[kk][2];
                                        let d = [(i as f64 - f[0]) * dx, (j as f64 - f[1]) * dx, (kk as f64 - f[2]) * dx];
                                        let o = &mut g[((b[2] + kk) * n[1] + b[1] + j) * n[0] + b[0] + i];
                                        o[3] += wt * p.m;
                                        for a in 0..3 {
                                            let mut m = p.v[a];
                                            let mut fo = 0.0;
                                            for c in 0..3 {
                                                m += p.c[a][c] * d[c];
                                                fo += k * tau[a][c] * d[c];
                                            }
                                            o[a] += wt * p.m * m;
                                            o[4 + a] += wt * fo;
                                        }
                                        o[6] -= wt * (p.m * gz + p.load * q);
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
        let mut g = vec![[0.0; 7]; len];
        for x in &grids {
            for (a, b) in g.iter_mut().zip(x) {
                for k in 0..7 {
                    a[k] += b[k];
                }
            }
        }
        let mut kg0 = 0.0;
        let mut kg2 = 0.0;
        let mut half = 0.0;
        let mut wall = 0.0;
        let mut old = vec![[0.0; 3]; len];
        for k in 0..n[2] {
            for j in 0..n[1] {
                for i in 0..n[0] {
                    let id = (k * n[1] + j) * n[0] + i;
                    let c = g[id];
                    let m = c[3];
                    if m <= 0.0 {
                        continue;
                    }
                    let v0 = [c[0] / m, c[1] / m, c[2] / m];
                    let v1 = [0, 1, 2].map(|a| v0[a] + dt * c[4 + a] / m);
                    let mut v2 = v1;
                    if (self.w.floor && k <= 2) || (self.w.back && i <= 2) {
                        v2 = [0.0; 3];
                    }
                    if !self.held.is_empty() && self.held[id] {
                        v2 = [0.0; 3];
                    }
                    if self.w.sides && (j <= 2 || j >= n[1] - 3) {
                        v2[1] = 0.0;
                    }
                    if self.w.sides && self.w.floor && !self.w.back && (i <= 2 || i >= n[0] - 3) {
                        v2[0] = 0.0;
                    }
                    for a in 0..3 {
                        kg0 += 0.5 * m * v0[a] * v0[a];
                        kg2 += 0.5 * m * v2[a] * v2[a];
                        half += dt * c[4 + a] * (v0[a] - v2[a]) * 0.5;
                        wall -= m * (v2[a] - v1[a]) * (v0[a] + v2[a]) * 0.5;
                        g[id][a] = v2[a];
                        old[id][a] = v0[a];
                    }
                }
            }
        }
        let (gr, ol) = (&g, &old);
        let law = self.law;
        let ta2 = law.phi.tan();
        let al = ta2 / (9.0 + 12.0 * ta2 * ta2).sqrt();
        let kc = 3.0 * law.coh / (9.0 + 12.0 * ta2 * ta2).sqrt();
        let keep = (-self.rate * dt).exp();
        let own = self.own;
        let turn = self.turn;
        let r: Vec<[f64; 4]> = std::thread::scope(|s| {
            let hs: Vec<_> = self
                .pts
                .chunks_mut(size)
                .map(|ch| {
                    s.spawn(move || {
                        let mut o = [0.0; 4];
                        for p in ch {
                            let (b, w, f) = ker(&p.x);
                            let mut v = [0.0; 3];
                            let mut u = [0.0; 3];
                            let mut c = [[0.0; 3]; 3];
                            let mut cu = [[0.0; 3]; 3];
                            for i in 0..3 {
                                for j in 0..3 {
                                    for kk in 0..3 {
                                        let wt = w[i][0] * w[j][1] * w[kk][2];
                                        let id = ((b[2] + kk) * n[1] + b[1] + j) * n[0] + b[0] + i;
                                        let d = [i as f64 - f[0], j as f64 - f[1], kk as f64 - f[2]];
                                        for a in 0..3 {
                                            v[a] += wt * gr[id][a];
                                            u[a] += wt * ol[id][a];
                                            for e in 0..3 {
                                                c[a][e] += 4.0 / dx * wt * gr[id][a] * d[e];
                                                cu[a][e] += 4.0 / dx * wt * ol[id][a] * d[e];
                                            }
                                        }
                                    }
                                }
                            }
                            let (e0, vv0) = strain(&p.b);
                            let t0 = e0[0] + e0[1] + e0[2];
                            let tau = build(&[0, 1, 2].map(|a| 2.0 * gm * (e0[a] - t0 / 3.0) + km * t0), &vv0);
                            let mut pw = 0.0;
                            for a in 0..3 {
                                for d in 0..3 {
                                    pw += tau[a][d] * c[a][d];
                                }
                            }
                            let dv = [0, 1, 2].map(|a| keep * (p.v[a] - u[a]));
                            for a in 0..3 {
                                p.v[a] = v[a] + dv[a];
                                p.x[a] += dt * if own { p.v[a] } else { v[a] };
                            }
                            for a in 0..3 {
                                for e in 0..3 {
                                    p.c[a][e] = c[a][e] + keep * (p.c[a][e] - cu[a][e]);
                                }
                            }
                            if turn != REPAID {
                                let mut k = [[0.0; 3]; 3];
                                for a in 0..3 {
                                    for e in 0..3 {
                                        k[a][e] = p.c[a][e] - c[a][e];
                                    }
                                }
                                // The kept gradient turns with the matter: k (I + dt G)^T, or the pure rotation in it (Cayley, so its size never changes).
                                let mut q = [[0.0; 3]; 3];
                                if turn == CARRIED {
                                    for i in 0..3 {
                                        for j in 0..3 {
                                            q[i][j] = dt * c[i][j] + if i == j { 1.0 } else { 0.0 };
                                        }
                                    }
                                } else {
                                    let h = [
                                        0.25 * dt * (c[2][1] - c[1][2]),
                                        0.25 * dt * (c[0][2] - c[2][0]),
                                        0.25 * dt * (c[1][0] - c[0][1]),
                                    ];
                                    let f = 2.0 / (1.0 + h.iter().map(|x| x * x).sum::<f64>());
                                    for j in 0..3 {
                                        let mut e = [0.0; 3];
                                        e[j] = 1.0;
                                        let t = cross(h, e);
                                        let t = [e[0] + t[0], e[1] + t[1], e[2] + t[2]];
                                        let u = cross(h, t);
                                        for i in 0..3 {
                                            q[i][j] = e[i] + f * u[i];
                                        }
                                    }
                                }
                                let k0 = k;
                                let mut k = mul(&k, &tr_(&q));
                                if turn == LIMITED {
                                    let dot = |x: &M, y: &M| {
                                        (0..3).map(|a| (0..3).map(|e| x[a][e] * y[a][e]).sum::<f64>()).sum::<f64>()
                                    };
                                    let (kk, ck, room) = (dot(&k, &k), dot(&c, &k), 2.0 * dot(&c, &k0) + dot(&k0, &k0));
                                    // largest z in 0..1 with 2 z c:k + z z k:k <= room
                                    if 2.0 * ck + kk > room && kk > 0.0 {
                                        let z = ((ck * ck + kk * room).max(0.0).sqrt() - ck) / kk;
                                        let z = z.clamp(0.0, 1.0);
                                        for a in 0..3 {
                                            for e in 0..3 {
                                                k[a][e] *= z;
                                            }
                                        }
                                    }
                                }
                                for a in 0..3 {
                                    for e in 0..3 {
                                        p.c[a][e] = c[a][e] + k[a][e];
                                    }
                                }
                            }
                            if keep > 0.0 && !own && turn == REPAID {
                                let w = cross(v, dv).map(|x| -x * dt * 2.0 / (dx * dx));
                                p.c[2][1] += w[0];
                                p.c[1][2] -= w[0];
                                p.c[0][2] += w[1];
                                p.c[2][0] -= w[1];
                                p.c[1][0] += w[2];
                                p.c[0][1] -= w[2];
                            }
                            o[3] -= dt * v[2] * p.load * q;
                            if own && gz > 0.0 {
                                o[3] -= dt * dv[2] * p.m * gz;
                            }
                            let mut fd = [[0.0; 3]; 3];
                            for i in 0..3 {
                                for j in 0..3 {
                                    fd[i][j] = dt * c[i][j] + if i == j { 1.0 } else { 0.0 };
                                }
                            }
                            p.b = mul(&mul(&fd, &p.b), &tr_(&fd));
                            let (et, vv) = strain(&p.b);
                            let trial = p.vol0 * en(&et, gm, km);
                            o[0] += trial - p.el - dt * p.vol0 * pw;
                            p.el = trial;
                            if law.plastic && p.live {
                                let mut e = et;
                                for a in 0..3 {
                                    e[a] += p.vc / 3.0;
                                }
                                let t = e[0] + e[1] + e[2];
                                let coh = kc * (1.0 - p.ep / SOFT).max(0.0);
                                let pr = -km * t;
                                let apex = -coh / (3.0 * al);
                                let dev = [0, 1, 2].map(|a| e[a] - t / 3.0);
                                let nd = dev.iter().map(|x| x * x).sum::<f64>().sqrt();
                                let mut hit = p.vc != 0.0;
                                if pr <= apex {
                                    let ta = -apex / km;
                                    p.vc = t - ta;
                                    e = [ta / 3.0; 3];
                                    p.ep += nd * 0.8165;
                                    hit = true;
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
                                        hit = true;
                                    }
                                }
                                if hit {
                                    let te = e[0] + e[1] + e[2];
                                    let dp = [0, 1, 2].map(|a| et[a] - e[a]);
                                    let phys =
                                        p.vol0 * (0..3).map(|a| (2.0 * gm * (e[a] - te / 3.0) + km * te) * dp[a]).sum::<f64>();
                                    let after = p.vol0 * en(&e, gm, km);
                                    o[1] += phys;
                                    o[2] += trial - after - phys;
                                    p.el = after;
                                    p.b = build(&e.map(|x| (2.0 * x).exp()), &vv);
                                }
                            }
                        }
                        o
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let mut s = [0.0; 4];
        for x in r {
            for k in 0..4 {
                s[k] += x[k];
            }
        }
        let ke1 = self.energy()[0];
        let b = &mut self.book;
        b.to_grid += ke0 - kg0;
        b.to_points += kg2 - ke1;
        b.walls += wall;
        b.time += s[0] + half;
        b.plastic += s[1];
        b.relax += s[2];
        b.work += s[3];
        self.t += dt;
    }
    /// How far the account is from closing: 0 but for rounding.
    fn gap(&self, e0: V) -> f64 {
        let e = self.energy();
        let b = self.book;
        (e.iter().sum::<f64>() - e0.iter().sum::<f64>())
            - (b.work + b.time - b.to_grid - b.to_points - b.walls - b.plastic - b.relax - b.rest - b.changed)
    }
}
const FREE: Walls = Walls { floor: false, back: false, sides: false, grav: false };

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let t = Instant::now();
    match a.first().map(|x| x.as_str()) {
        Some("simple") => {
            let list = [(1e9, 0.25, false), (5.0, 0.25, true), (5.0, 0.0625, true)];
            let out: Vec<Vec<String>> = std::thread::scope(|s| {
                let h: Vec<_> = list.iter().map(|&(r, c, o)| s.spawn(move || basics(r, c, o))).collect();
                h.into_iter().map(|h| h.join().unwrap()).collect()
            });
            for k in 0..out[0].len() {
                for o in &out {
                    println!("{}", o[k]);
                }
            }
        }
        Some("frames") => frames(),
        Some("changes") => changes(),
        Some("levels") => levels(),
        Some("converge") => banks(),
        Some("adaptive") => compare(),
        Some("scales") => scales(),
        Some("border") => borders(a.get(1).and_then(|x| x.parse().ok()).unwrap_or(0)),
        _ => println!("points simple | frames | changes | levels | converge | adaptive | scales | border 0..2"),
    }
    eprintln!("{:.0} s", t.elapsed().as_secs_f64());
}

#[cfg(test)]
mod tests {
    use super::*;
    const EL: Law = Law { e: 1e6, phi: 0.6109, coh: 5000.0, plastic: false };
    /// A small spinning, ringing body that travels at `go`. Returns its own energy (without the travel), its spin, and the open part of the account.
    fn spin(go: V, kind: u8, steps: usize) -> (f64, f64, f64) {
        let c = [1.0; 3];
        let mut s = Sim::new([3.0; 3], 0.1, 0.25, EL, FREE, 5.0, 1);
        s.turn = kind;
        s.fill([0.8; 3], [1.2; 3], |x| {
            let r = cross([0.0, 0.0, 6.0], [x[0] - c[0], x[1] - c[1], x[2] - c[2]]);
            [r[0] + go[0], r[1] + go[1], r[2] + go[2]]
        });
        let e0 = s.energy();
        for _ in 0..steps {
            s.step();
        }
        let (p, l) = s.moments();
        let m: f64 = s.pts.iter().map(|p| p.m).sum();
        let x = [0, 1, 2].map(|a| s.pts.iter().map(|p| p.m * p.x[a]).sum::<f64>() / m);
        let e = s.energy();
        (e[0] + e[2] - 0.5 * m * go.iter().map(|x| x * x).sum::<f64>(), l[2] - cross(x, p)[2], s.gap(e0).abs() / e0[0])
    }
    #[test]
    fn travelling_does_not_change_a_spinning_body() {
        let (a, b) = (spin([0.0; 3], TURNED, 300), spin([2.0, 1.3, 0.7], TURNED, 300));
        println!("{a:?} {b:?}");
        assert!((a.0 / b.0 - 1.0).abs() < 2e-3);
        assert!((a.1 / b.1 - 1.0).abs() < 1e-3);
    }
    /// Kept as evidence: the first repair looked at absolute speed, so it did depend on travel.
    #[test]
    fn the_old_spin_repair_depended_on_travel() {
        let (a, b) = (spin([0.0; 3], REPAID, 300), spin([2.0, 1.3, 0.7], REPAID, 300));
        assert!(b.0 / a.0 > 1.01, "{a:?} {b:?}");
    }
    #[test]
    fn the_energy_account_closes() {
        for k in [REPAID, TURNED] {
            let g = spin([2.0, 0.0, 0.0], k, 300).2;
            assert!(g < 1e-11, "{g}");
        }
    }
    fn clod() -> Sim {
        let mut s = Sim::new([2.4; 3], 0.1, 0.25, EL, FREE, 5.0, 1);
        s.fill([0.8; 3], [1.4; 3], |x| [1.5 + (9.0 * x[1]).sin(), 0.3 - 2.0 * x[0] + (7.0 * x[2]).cos(), -0.7 + 3.0 * x[1]]);
        for _ in 0..30 {
            s.step();
        }
        s
    }
    #[test]
    fn changing_form_keeps_what_must_be_kept_and_adds_no_energy() {
        let mut s = clod();
        let (u, m, e) = (s.units(), s.moments(), s.energy());
        for _ in 0..20 {
            let (_, _, low) = there_and_back(&mut s, 0.2);
            assert!(low > -1e-10);
        }
        let (n, f) = (s.moments(), s.energy());
        assert_eq!(u, s.units());
        for a in 0..3 {
            let size: f64 = (0..3).map(|a| m.0[a].abs() + m.1[a].abs()).sum();
            assert!((m.0[a] - n.0[a]).abs() < 1e-10 * size && (m.1[a] - n.1[a]).abs() < 1e-10 * size, "{m:?} {n:?}");
        }
        assert!(f[0] <= e[0] + 1e-9 && f[2] <= e[2] + 1e-9);
    }
    #[test]
    fn a_piece_of_pieces_is_a_piece() {
        let s = clod();
        let all = Piece::of(&s.pts, 0.1);
        let mut n: Vec<Piece> = s.pts.chunks(5).map(|c| Piece::of(c, 0.1)).collect();
        while n.len() > 1 {
            n = n.chunks(2).map(|c| if c.len() == 2 { Piece::join(&c[0], &c[1]) } else { c[0].clone() }).collect();
        }
        let a = &n[0];
        assert_eq!(a.units, all.units);
        assert!((a.shown() / all.shown() - 1.0).abs() < 1e-9);
        for i in 0..3 {
            for j in 0..3 {
                assert!(
                    (a.mm[i][j] - all.mm[i][j]).abs() < 1e-9 * all.mm[0][0] && (a.bb[i][j] - all.bb[i][j]).abs() < 1e-8 * all.ke
                );
            }
        }
    }
}

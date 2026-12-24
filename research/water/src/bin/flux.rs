//! Why does the front of a dam lag, and which way of moving water does better? One line of cells, no friction, steps of
//! 0.4 cells of the fastest wave, so what is left is the error in space. Exact: Ritter (dry), Stoker (wet).
//! Staggered: speeds on faces, as in the engine. The others keep depth and flow in the cell and solve for the flux at each
//! face (HLL, with the bed cut in as Audusse and others do). Second order: slopes held back by minmod, and Heun's step.
const G: f64 = 9.81;
const DRY: f64 = 1e-6;
#[derive(Clone, Copy, PartialEq)]
enum Way {
    Engine,
    Mean,
    Sharp,
    Hll,
    Hll2,
    Hllp,
}
const WAYS: [(&str, Way); 6] = [
    ("as the engine", Way::Engine),
    ("same, carried by mean speed x depth", Way::Mean),
    ("as the engine, sharper transport", Way::Sharp),
    ("cell flux, first order", Way::Hll),
    ("cell flux, second order", Way::Hll2),
    ("same, plain slopes of depth", Way::Hllp),
];
fn minmod(a: f64, b: f64) -> f64 {
    if a * b <= 0.0 {
        0.0
    } else if a.abs() < b.abs() {
        a
    } else {
        b
    }
}
struct Line {
    dx: f64,
    z: Vec<f64>,
    h: Vec<f64>,
    q: Vec<f64>,
    moved: Vec<f64>,
} // q: speed on face i - 1/2 (staggered), or flow in cell i
impl Line {
    fn speed(&self, way: Way, i: usize) -> f64 {
        if matches!(way, Way::Engine | Way::Mean | Way::Sharp) {
            let (a, b) = (self.q[i], self.q[i + 1]);
            if a.abs() > b.abs() {
                a
            } else {
                b
            }
        } else if self.h[i] > DRY {
            self.q[i] / self.h[i]
        } else {
            0.0
        }
    }
    fn pace(&self, way: Way) -> f64 {
        (0..self.h.len())
            .filter(|&i| self.h[i] > DRY)
            .map(|i| self.speed(way, i).abs() + (G * self.h[i]).sqrt())
            .fold(1e-9, f64::max)
    }
    fn energy(&self, way: Way) -> f64 {
        let n = self.h.len();
        let up: f64 = (0..n).map(|i| G * self.h[i] * (self.z[i] + self.h[i] / 2.0)).sum();
        let go: f64 = if matches!(way, Way::Engine | Way::Mean | Way::Sharp) {
            (1..n).map(|f| 0.25 * (self.h[f - 1] + self.h[f]) * self.q[f].powi(2)).sum()
        } else {
            (0..n).filter(|&i| self.h[i] > DRY).map(|i| 0.5 * self.q[i].powi(2) / self.h[i]).sum()
        };
        (up + go) * self.dx
    }
    fn staggered(&mut self, dt: f64, way: Way) {
        let sharp = way == Way::Sharp;
        let n = self.h.len();
        let r = dt / self.dx;
        let old = self.q.clone();
        let h = &self.h;
        let meet = |f: usize| {
            let s = self.z[f - 1].max(self.z[f]);
            ((self.z[f - 1] + h[f - 1] - s).max(0.0), (self.z[f] + h[f] - s).max(0.0))
        };
        let slope = |i: usize| if sharp && i > 0 && i + 1 < n { minmod(h[i] - h[i - 1], h[i + 1] - h[i]) } else { 0.0 };
        let bend = |f: usize| if sharp && f > 0 && f < n { minmod(old[f] - old[f - 1], old[f + 1] - old[f]) } else { 0.0 };
        for f in 1..n {
            let (a, b) = meet(f);
            if a + b == 0.0 {
                self.q[f] = 0.0;
                continue;
            }
            let d = (0.5 * (h[f - 1] + h[f])).max(5e-5);
            // Momentum let in from the cells left and right, each carrying the speed of the face upstream of it.
            // The engine takes what really crossed the two sides of the cell in the last step.
            let flow = |i: usize| {
                if way == Way::Mean {
                    0.5 * (old[i] + old[i + 1]) * h[i] * r
                } else {
                    0.5 * (self.moved[i] + self.moved[i + 1])
                }
            };
            let (w, e) = (flow(f - 1).max(0.0) / d, (-flow(f)).max(0.0) / d);
            let (cw, ce) = (r * old[f - 1].abs().min(1.0 / r), r * old[f + 1].abs().min(1.0 / r));
            let from_w = old[f - 1] + 0.5 * (1.0 - cw) * bend(f - 1);
            let from_e = old[f + 1] - 0.5 * (1.0 - ce) * bend(f + 1);
            let (own_w, own_e) = (0.5 * (1.0 - cw) * bend(f), 0.5 * (1.0 - ce) * bend(f));
            let mut du = (w * (from_w - old[f]) + e * (from_e - old[f])) / (w + e).max(1.0);
            if sharp {
                let (ow, oe) = ((-flow(f - 1)).max(0.0) / d, flow(f).max(0.0) / d);
                du -= (oe * own_e + ow * -own_w) / (w + e + ow + oe).max(1.0);
            }
            self.q[f] = old[f] - G * r * (b - a) + du;
        }
        let mut out = vec![0.0; n];
        let want: Vec<f64> = (0..=n)
            .map(|f| {
                if f == 0 || f == n {
                    return 0.0;
                }
                let (a, b) = meet(f);
                let u = self.q[f];
                let c = (u.abs() * r).min(1.0);
                let hf = if u > 0.0 {
                    (a + 0.5 * (1.0 - c) * slope(f - 1)).max(0.0) * f64::from(a > 0.0)
                } else {
                    (b - 0.5 * (1.0 - c) * slope(f)).max(0.0) * f64::from(b > 0.0)
                };
                let m = u * hf * r;
                out[if m > 0.0 { f - 1 } else { f }] += m.abs();
                m
            })
            .collect();
        let part: Vec<f64> = (0..n).map(|i| (self.h[i] / out[i].max(1e-30)).min(1.0)).collect();
        for f in 1..n {
            let m = want[f] * part[if want[f] > 0.0 { f - 1 } else { f }];
            self.h[f - 1] -= m;
            self.h[f] += m;
            self.moved[f] = m;
        }
        for h in &mut self.h {
            *h = h.max(0.0);
        }
    }
    fn change(&self, way: Way) -> (Vec<f64>, Vec<f64>) {
        let n = self.h.len();
        let u = |i: usize| if self.h[i] > DRY { self.q[i] / self.h[i] } else { 0.0 };
        let two = way != Way::Hll;
        // Values at the left and right edge of each cell. Level and depth are both sloped, so a lake at rest stays at rest.
        let side = |i: usize, s: f64| {
            if !two || i == 0 || i + 1 == n {
                return (self.h[i], u(i), self.z[i]);
            }
            let near_dry = self.h[i - 1] <= DRY || self.h[i + 1] <= DRY || self.h[i] <= DRY;
            let sl = |f: &dyn Fn(usize) -> f64| 0.5 * minmod(f(i) - f(i - 1), f(i + 1) - f(i)) * s;
            let (dh, dw) = (sl(&|j| self.h[j]), sl(&|j| self.h[j] + self.z[j]));
            let du = if near_dry && way == Way::Hll2 { 0.0 } else { sl(&u) };
            let h = (self.h[i] + dh).max(0.0);
            let w = if near_dry { self.h[i] + self.z[i] + dh } else { self.h[i] + self.z[i] + dw };
            (h, u(i) + du, w - h)
        };
        let (mut dh, mut dq) = (vec![0.0; n], vec![0.0; n]);
        for f in 0..=n {
            let l = if f > 0 {
                side(f - 1, 1.0)
            } else {
                let r = side(0, -1.0);
                (r.0, -r.1, r.2)
            };
            let r = if f < n { side(f, -1.0) } else { (l.0, -l.1, l.2) };
            let z = l.2.max(r.2);
            let (hl, hr) = ((l.0 + l.2 - z).max(0.0), (r.0 + r.2 - z).max(0.0));
            let (cl, cr) = ((G * hl).sqrt(), (G * hr).sqrt());
            let (fl, fr) = ((hl * l.1, hl * l.1 * l.1 + G * hl * hl / 2.0), (hr * r.1, hr * r.1 * r.1 + G * hr * hr / 2.0));
            let (sl, sr) = if hl <= DRY && hr <= DRY {
                (0.0, 0.0)
            } else if hr <= DRY {
                (l.1 - cl, l.1 + 2.0 * cl)
            } else if hl <= DRY {
                (r.1 - 2.0 * cr, r.1 + cr)
            } else {
                ((l.1 - cl).min(r.1 - cr), (l.1 + cl).max(r.1 + cr))
            };
            let flux = if sl == sr {
                (0.0, 0.0)
            } else if sl >= 0.0 {
                fl
            } else if sr <= 0.0 {
                fr
            } else {
                let m = |a: f64, b: f64, ua: f64, ub: f64| (sr * a - sl * b + sl * sr * (ub - ua)) / (sr - sl);
                (m(fl.0, fr.0, hl, hr), m(fl.1, fr.1, hl * l.1, hr * r.1))
            };
            if f > 0 {
                dh[f - 1] -= flux.0;
                dq[f - 1] -= flux.1 + G / 2.0 * (l.0 * l.0 - hl * hl);
            }
            if f < n {
                dh[f] += flux.0;
                dq[f] += flux.1 + G / 2.0 * (r.0 * r.0 - hr * hr);
            }
        }
        if two {
            for i in 0..n {
                let (a, b) = (side(i, -1.0), side(i, 1.0));
                dq[i] += G * (a.0 + b.0) / 2.0 * (a.2 - b.2);
            }
        }
        (dh, dq)
    }
    fn step(&mut self, way: Way, dt: f64) {
        if matches!(way, Way::Engine | Way::Mean | Way::Sharp) {
            return self.staggered(dt, way);
        }
        let r = dt / self.dx;
        let n = self.h.len();
        let (h0, q0) = (self.h.clone(), self.q.clone());
        let go = |l: &mut Line| {
            let (a, b) = l.change(way);
            for i in 0..n {
                l.h[i] = (l.h[i] + r * a[i]).max(0.0);
                l.q[i] = if l.h[i] > DRY { l.q[i] + r * b[i] } else { 0.0 };
            }
        };
        go(self);
        if way != Way::Hll {
            go(self);
            for i in 0..n {
                self.h[i] = 0.5 * (h0[i] + self.h[i]);
                self.q[i] = if self.h[i] > DRY { 0.5 * (q0[i] + self.q[i]) } else { 0.0 };
            }
        }
    }
    fn run(&mut self, way: Way, end: f64) -> usize {
        let (mut t, mut k) = (0.0, 0);
        while t < end - 1e-12 {
            let dt = (0.4 * self.dx / self.pace(way)).min(end - t);
            self.step(way, dt);
            t += dt;
            k += 1;
        }
        k
    }
}
fn line(n: usize, dx: f64, z: impl Fn(f64) -> f64, h: impl Fn(f64) -> f64) -> Line {
    let x = |i: usize| (i as f64 + 0.5) * dx;
    Line {
        dx,
        z: (0..n).map(|i| z(x(i))).collect(),
        h: (0..n).map(|i| h(x(i)).max(0.0)).collect(),
        q: vec![0.0; n + 1],
        moved: vec![0.0; n + 1],
    }
}
/// Stoker: depth and speed behind the bore, for `a` on `b` metres of water, and the speed of the bore.
fn stoker(a: f64, b: f64) -> (f64, f64, f64) {
    let f = |m: f64| {
        let s = (G * m * (m + b) / (2.0 * b)).sqrt();
        2.0 * ((G * a).sqrt() - (G * m).sqrt()) - s * (m - b) / m
    };
    let (mut lo, mut hi) = (b, a);
    for _ in 0..80 {
        let m = 0.5 * (lo + hi);
        if f(m) > 0.0 {
            lo = m
        } else {
            hi = m
        }
    }
    let m = lo;
    let s = (G * m * (m + b) / (2.0 * b)).sqrt();
    (m, s * (m - b) / m, s)
}
fn main() {
    println!("DRY DAM: front as a share of the exact way travelled, where water is 2 cm, 1% and 5% of the depth deep; misplaced water, % of what moved");
    for deep in [1.0, 20.0, 80.0f64] {
        let c = (G * deep).sqrt();
        let t = 100.0 / c; // the wave back has run 100 m
        for (name, way) in WAYS {
            print!("  {deep:3} m {name:34}");
            for dx in [1.0, 0.5, 0.25, 0.125] {
                let n = (400.0 / dx) as usize;
                let mut l = line(n, dx, |_| 0.0, |x| if x < 150.0 { deep } else { 0.0 });
                let v: f64 = l.h.iter().sum();
                let e = l.energy(way);
                l.run(way, t);
                let far = |d: f64| {
                    let i = (0..n).rev().find(|&i| l.h[i] > d).unwrap_or(0);
                    (i as f64 + 1.0) * dx - 150.0
                };
                let want = |d: f64| (2.0 * c - 3.0 * (G * d).sqrt()) * t;
                let exact = |x: f64| {
                    let s = (x - 150.0) / t;
                    if s < -c {
                        deep
                    } else if s > 2.0 * c {
                        0.0
                    } else {
                        (2.0 * c - s).powi(2) / (9.0 * G)
                    }
                };
                let off: f64 = (0..n).map(|i| (l.h[i] - exact((i as f64 + 0.5) * dx)).abs()).sum::<f64>() * dx
                    / 2.0
                    / (8.0 / 27.0 * c * deep * t)
                    * 100.0;
                let lost = (l.h.iter().sum::<f64>() / v - 1.0).abs();
                print!(
                    " | {dx:5} m: {:.2} {:.2} {:.2}, {off:4.1}%, energy {:+.2}%{}",
                    far(0.02) / want(0.02),
                    far(0.01 * deep) / want(0.01 * deep),
                    far(0.05 * deep) / want(0.05 * deep),
                    (l.energy(way) / e - 1.0) * 100.0,
                    if lost < 1e-9 { "" } else { " MASS" }
                );
            }
            println!();
        }
    }
    println!("\nWET DAM, 20 m on 1 m: depth behind the bore, and how far the bore ran, over exact; misplaced water %");
    let (m, _, s) = stoker(20.0, 1.0);
    let c = (G * 20.0f64).sqrt();
    let t = 100.0 / c;
    for (name, way) in WAYS {
        print!("  {name:34}");
        for dx in [1.0, 0.5, 0.25, 0.125] {
            let n = (400.0 / dx) as usize;
            let mut l = line(n, dx, |_| 0.0, |x| if x < 150.0 { 20.0 } else { 1.0 });
            l.run(way, t);
            let bore = (0..n).rev().find(|&i| l.h[i] > (1.0 + m) / 2.0).unwrap() as f64 * dx + dx - 150.0;
            let mid = l.h[((150.0 + 0.85 * s * t) / dx) as usize];
            let um = 2.0 * (c - (G * m).sqrt());
            let exact = |x: f64| {
                let v = (x - 150.0) / t;
                if v < -c {
                    20.0
                } else if v < um - (G * m).sqrt() {
                    (2.0 * c - v).powi(2) / (9.0 * G)
                } else if v < s {
                    m
                } else {
                    1.0
                }
            };
            let off: f64 = (0..n).map(|i| (l.h[i] - exact((i as f64 + 0.5) * dx)).abs()).sum::<f64>() * dx / 2.0;
            let moved: f64 = (0..n)
                .map(|i| (exact((i as f64 + 0.5) * dx) - if (i as f64 + 0.5) * dx < 150.0 { 20.0 } else { 1.0 }).abs())
                .sum::<f64>()
                * dx
                / 2.0;
            print!(" | {dx:5} m: {:.3} {:.3} {:4.1}%", mid / m, bore / (s * t), off / moved * 100.0);
        }
        println!();
    }
    println!("\nLONG WAVE, 1% of 10 m deep, 128 m basin, 0.5 m cells, 3 periods: height left (exact 1). LAKE at rest over a rough bed with an island, 60 s: fastest water.  TIME for 1024 cells x 1000 steps");
    for (name, way) in WAYS {
        let end = 6.0 * 128.0 / (G * 10.0f64).sqrt();
        let mut l = line(256, 0.5, |_| 0.0, |x| 10.0 + 0.1 * (std::f64::consts::PI * x / 128.0).cos());
        l.run(way, end);
        let left = (0..256).map(|i| (l.h[i] - 10.0) * (std::f64::consts::PI * (i as f64 + 0.5) / 256.0).cos()).sum::<f64>()
            / 128.0
            / 0.1;
        let bed = |x: f64| 3.0 * (x * 0.05).sin().abs() + 0.4 * (x * 1.7).sin().abs();
        let mut r = line(512, 0.25, bed, |x| 2.5 - bed(x));
        r.run(way, 60.0);
        let v = (0..512).map(|i| r.speed(way, i).abs()).fold(0.0, f64::max);
        let mut b = line(1024, 0.25, |_| 0.0, |x| 2.0 + (x * 0.1).sin());
        let w = std::time::Instant::now();
        for _ in 0..1000 {
            b.step(way, 0.01);
        }
        println!("  {name:34} {left:.4} | {v:.1e} m/s | {:.1} ms", w.elapsed().as_secs_f64() * 1e3);
    }
}

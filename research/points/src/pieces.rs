//! Pieces of matter as plain sums: from points, back to points, and pieces made of pieces.
use super::*;
/// A piece: sums of what its matter has, and nothing about how it was sampled. Everything here may simply be added up.
#[derive(Clone, Default)]
pub struct Piece {
    pub m: f64,
    pub at: V,
    pub p: V,
    pub mm: M,
    pub bb: M,
    pub ke: f64,
    pub vol0: f64,
    pub strain: M,
    pub el: f64,
    pub bond: f64,
    pub ep: f64,
    pub vc: f64,
    pub load: f64,
    pub units: i64,
}
impl Piece {
    pub fn of(pts: &[P], dx: f64) -> Self {
        let d = dx * dx / 4.0;
        let mut o = Piece::default();
        for p in pts {
            o.m += p.m;
            for a in 0..3 {
                o.at[a] += p.m * p.x[a];
                o.p[a] += p.m * p.v[a];
            }
        }
        let c = o.at.map(|x| x / o.m);
        for p in pts {
            let r = [0, 1, 2].map(|a| p.x[a] - c[a]);
            for a in 0..3 {
                for b in 0..3 {
                    o.mm[a][b] += p.m * (r[a] * r[b] + if a == b { d } else { 0.0 });
                    o.bb[a][b] += p.m * (p.v[a] * r[b] + d * p.c[a][b]);
                }
            }
            o.ke += 0.5 * p.m * (p.v.iter().map(|x| x * x).sum::<f64>() + d * p.c.iter().flatten().map(|x| x * x).sum::<f64>());
            let (e, v) = strain(&p.b);
            let t = build(&e, &v);
            for a in 0..3 {
                for b in 0..3 {
                    o.strain[a][b] += p.vol0 * t[a][b];
                }
            }
            o.vol0 += p.vol0;
            o.el += p.el;
            o.bond += p.vol0 * (1.0 - p.ep / SOFT).max(0.0);
            o.ep += p.m * p.ep;
            o.vc += p.vol0 * p.vc;
            o.load += p.load;
            o.units += p.units;
        }
        o
    }
    /// `n` layers of four points with the same mass, middle, second moments, momentum and velocity gradient. The best straight
    /// line through the motion can never hold more energy than the motion did, so what is left over is never negative. The same
    /// holds for the mean strain. Returns the points, the unresolved kinetic energy and the lost elastic energy.
    pub fn points(&self, n: usize, dx: f64, g: f64, k: f64) -> (Vec<P>, f64, f64) {
        let d = dx * dx / 4.0;
        let c = self.at.map(|x| x / self.m);
        let np = 4 * n;
        let mut s = self.mm;
        for a in 0..3 {
            for b in 0..3 {
                s[a][b] /= self.m;
            }
            s[a][a] -= d;
        }
        let mut l = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..=i {
                let mut x = s[i][j];
                for q in 0..j {
                    x -= l[i][q] * l[j][q];
                }
                if i == j {
                    l[i][i] = x.max(0.0).sqrt();
                } else {
                    l[i][j] = if l[j][j] > 1e-9 { x / l[j][j] } else { 0.0 };
                }
            }
        }
        let zs: Vec<f64> = (0..n).map(|q| q as f64 - (n as f64 - 1.0) / 2.0).collect();
        let sd = (zs.iter().map(|z| z * z).sum::<f64>() / n as f64).sqrt().max(1e-12);
        let mut a = [[0.0; 3]; 3];
        for i in 0..3 {
            let row = solve3(tr_(&self.mm), self.bb[i]);
            a[i] = row;
        }
        let v = self.p.map(|x| x / self.m);
        let e = self.strain.map(|r| r.map(|x| x / self.vol0));
        let (el, ev) = eig(e);
        let en0 = en(&el, g, k);
        let b = build(&el.map(|x| (2.0 * x).exp()), &ev);
        let bond = self.bond / self.vol0;
        let ep = if bond > 1e-9 { (1.0 - bond) * SOFT } else { (self.ep / self.m).max(SOFT) };
        let pts: Vec<P> = (0..np)
            .map(|q| {
                let xi = [if q % 2 == 0 { -1.0 } else { 1.0 }, if q / 2 % 2 == 0 { -1.0 } else { 1.0 }, zs[q / 4] / sd];
                let r = [0, 1, 2].map(|i| (0..3).map(|j| l[i][j] * xi[j]).sum::<f64>());
                P {
                    x: [0, 1, 2].map(|i| c[i] + r[i]),
                    v: [0, 1, 2].map(|i| v[i] + (0..3).map(|j| a[i][j] * r[j]).sum::<f64>()),
                    c: a,
                    b,
                    vol0: self.vol0 / np as f64,
                    m: self.m / np as f64,
                    ep,
                    vc: self.vc / self.vol0,
                    load: self.load / np as f64,
                    el: self.vol0 / np as f64 * en0,
                    units: self.units * (q as i64 + 1) / np as i64 - self.units * q as i64 / np as i64,
                    live: true,
                }
            })
            .collect();
        let ke: f64 = pts
            .iter()
            .map(|p| 0.5 * p.m * (p.v.iter().map(|x| x * x).sum::<f64>() + d * p.c.iter().flatten().map(|x| x * x).sum::<f64>()))
            .sum();
        (pts, self.ke - ke, self.el - self.vol0 * en0)
    }
}
/// Turns points into pieces, by column and by height, and back.
pub fn there_and_back(s: &mut Sim, tall: f64) -> (f64, f64, f64) {
    let (g, k) = s.law.gk();
    let mut m: std::collections::BTreeMap<(i64, i64, i64), Vec<P>> = Default::default();
    for p in s.pts.drain(..) {
        m.entry(((p.x[0] / s.dx).floor() as i64, (p.x[1] / s.dx).floor() as i64, (p.x[2] / tall).floor() as i64))
            .or_default()
            .push(p);
    }
    let (mut un, mut lost, mut low) = (0.0, 0.0, 0.0f64);
    for v in m.values() {
        let (p, a, b) = Piece::of(v, s.dx).points((2.0 * tall / s.dx).round() as usize, s.dx, g, k);
        un += a;
        lost += b;
        low = low.min(a).min(b);
        s.pts.extend(p);
    }
    (un, lost, low)
}
pub fn changes() {
    let el = Law { e: 1e6, phi: 0.6109, coh: 5000.0, plastic: false };
    let dx = 0.1;
    println!("a tumbling, ringing clod with random motion inside, turned into pieces and back");
    for tall in [0.2, 0.6] {
        let mut s = Sim::new([2.4, 2.4, 2.4], dx, 0.25, el, FREE, 5.0, 4);
        s.fill([0.8, 0.8, 0.8], [1.4, 1.4, 1.4], |_| [0.0; 3]);
        let mut r = 88172645463325252u64;
        let mut rnd = || {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            (r % 1000001) as f64 / 1e6 - 0.5
        };
        for p in &mut s.pts {
            let q = [p.x[0] - 1.1, p.x[1] - 1.1, p.x[2] - 1.1];
            let w = cross([1.0, -2.0, 3.0], q);
            p.v = [1.5 + w[0] + 0.5 * q[0] + 0.2 * rnd(), 0.3 + w[1] + 0.2 * rnd(), -0.7 + w[2] - q[2] + 0.2 * rnd()];
            p.ep = 0.03 * (rnd() + 0.5);
        }
        for _ in 0..40 {
            s.step();
        }
        let show = |n: &str, s: &Sim| {
            let (a, l) = s.moments();
            let e = s.energy();
            println!("  {n}: momentum {:.10?} spin {:.10?} kinetic {:.5} elastic {:.5} J", a, l, e[0], e[2]);
        };
        println!(" pieces up to {tall} m tall");
        show("before        ", &s);
        let mut low = 0.0f64;
        for n in 1..=100 {
            let (a, b, c) = there_and_back(&mut s, tall);
            low = low.min(c);
            if n == 1 || n == 2 || n == 100 {
                show(&format!("after {n:3}      "), &s);
                println!("     this change: unresolved kinetic {a:.6} J, lost elastic {b:.6} J");
            }
        }
        println!("  most negative left-over of any piece in 100 changes: {low:.1e} J");
        // Changes in between ordinary steps.
        let e0 = s.energy();
        let b0 = s.book;
        let (mut u, mut l) = (0.0, 0.0);
        let m0 = s.moments();
        for _ in 0..50 {
            for _ in 0..4 {
                s.step();
            }
            let (a, b, _) = there_and_back(&mut s, tall);
            u += a;
            l += b;
        }
        let e = s.energy();
        let b = s.book;
        let m = s.moments();
        println!("  50 changes with 4 steps between: energy {:.4} to {:.4} J; unresolved {u:.4}, elastic lost {l:.4}, solver's own losses {:.4}; momentum off {:.0e}, spin off {:.0e}",e0[0]+e0[2],e[0]+e[2],(b.to_grid+b.to_points-b.time)-(b0.to_grid+b0.to_points-b0.time),(0..3).map(|a|(m.0[a]-m0.0[a]).abs()).fold(0.0,f64::max),(0..3).map(|a|(m.1[a]-m0.1[a]).abs()).fold(0.0,f64::max));
    }
}
/// Pieces of pieces: merging by levels must give the same sums as merging at once.
impl Piece {
    pub fn join(a: &Piece, b: &Piece) -> Piece {
        if a.m == 0.0 {
            return b.clone();
        }
        if b.m == 0.0 {
            return a.clone();
        }
        let mut o = a.clone();
        let (ca, cb) = (a.at.map(|x| x / a.m), b.at.map(|x| x / b.m));
        let c = [0, 1, 2].map(|k| (a.at[k] + b.at[k]) / (a.m + b.m));
        for i in 0..3 {
            o.at[i] += b.at[i];
            o.p[i] += b.p[i];
        }
        for i in 0..3 {
            for j in 0..3 {
                let (da, db) = ([0, 1, 2].map(|k| ca[k] - c[k]), [0, 1, 2].map(|k| cb[k] - c[k]));
                o.mm[i][j] = a.mm[i][j] + b.mm[i][j] + a.m * da[i] * da[j] + b.m * db[i] * db[j];
                o.bb[i][j] = a.bb[i][j] + b.bb[i][j] + a.p[i] * da[j] + b.p[i] * db[j];
                o.strain[i][j] += b.strain[i][j];
            }
        }
        o.m += b.m;
        o.ke += b.ke;
        o.vol0 += b.vol0;
        o.el += b.el;
        o.bond += b.bond;
        o.ep += b.ep;
        o.vc += b.vc;
        o.load += b.load;
        o.units += b.units;
        o
    }
    /// Motion energy that the best straight-line motion of the whole piece can show.
    pub fn shown(&self) -> f64 {
        let c = self.at.map(|x| x / self.m);
        let _ = c;
        let mut e = 0.0;
        for i in 0..3 {
            e += 0.5 * self.p[i] * self.p[i] / self.m;
            let a = solve3(tr_(&self.mm), self.bb[i]);
            for j in 0..3 {
                e += 0.5 * a[j] * self.bb[i][j];
            }
        }
        e
    }
    pub fn springs(&self, g: f64, k: f64) -> f64 {
        let e = self.strain.map(|r| r.map(|x| x / self.vol0));
        self.vol0 * en(&eig(e).0, g, k)
    }
}
pub fn levels() {
    let law = Law { e: 1e6, phi: 0.6109, coh: 5000.0, plastic: true };
    let (g, k) = law.gk();
    let mut s = bank(0.05, 0.25, 5.0, 8);
    while s.t < 0.7 {
        s.step();
    }
    println!("the bank at its fastest, 0.7 s: what each level of pieces cannot show");
    let mut m: std::collections::BTreeMap<(i64, i64, i64), Vec<P>> = Default::default();
    for p in &s.pts {
        let i = p.x.map(|x| ((x / 0.05).floor() as i64).max(0));
        m.entry((i[0], i[1], i[2])).or_default().push(p.clone());
    }
    let all = Piece::of(&s.pts, 0.05);
    let mut lv: std::collections::BTreeMap<(i64, i64, i64), Piece> = m.iter().map(|(k, v)| (*k, Piece::of(v, 0.05))).collect();
    let mut size = 0.05;
    loop {
        let ke: f64 = lv.values().map(|p| p.ke - p.shown()).sum();
        let el: f64 = lv.values().map(|p| p.el - p.springs(g, k)).sum();
        let worst = lv.values().map(|p| (p.ke - p.shown()) / p.m).fold(0.0, f64::max);
        println!("  {size:.2} m: {:5} pieces, motion not shown {:6.2}% ({:.1e} J/kg at worst), springs not shown {:6.2}%, least left over {:.0e} J",lv.len(),100.0*ke/all.ke,worst,100.0*el/all.el,lv.values().map(|p|(p.ke-p.shown()).min(p.el-p.springs(g,k))).fold(0.0,f64::min));
        if lv.len() == 1 {
            break;
        }
        let mut up: std::collections::BTreeMap<(i64, i64, i64), Piece> = Default::default();
        for (k, p) in &lv {
            let e = up.entry((k.0.div_euclid(2), k.1.div_euclid(2), k.2.div_euclid(2))).or_default();
            *e = Piece::join(e, p);
        }
        lv = up;
        size *= 2.0;
    }
    let t = lv.values().next().unwrap();
    let rel = |a: &M, b: &M| {
        let mut d = 0.0f64;
        let mut n = 0.0f64;
        for i in 0..3 {
            for j in 0..3 {
                d = d.max((a[i][j] - b[i][j]).abs());
                n = n.max(b[i][j].abs());
            }
        }
        d / n
    };
    println!(
        "  level by level against all at once: units {} apart, second moments {:.0e}, moment of momentum {:.0e}, strain {:.0e}",
        t.units - all.units,
        rel(&t.mm, &all.mm),
        rel(&t.bb, &all.bb),
        rel(&t.strain, &all.strain)
    );
}

//! A loaded bank of soil that fails: resolved, coarse, adaptive, and with different borders.
use super::*;
pub fn bank_load(t: f64) -> f64 {
    if t < 0.3 {
        2e4 * t / 0.3
    } else if t < 0.6 {
        2e4
    } else {
        0.0
    }
}
pub const BL: f64 = 2.4;
pub fn bank(dx: f64, cfl: f64, rate: f64, th: usize) -> Sim {
    let law = Law { e: 1e6, phi: 0.6109, coh: 5000.0, plastic: true };
    let mut s = Sim::new([4.6, 0.8, 1.6], dx, cfl, law, Walls { floor: true, back: true, sides: true, grav: true }, rate, th);
    s.w.sides = true;
    s.fill([0.0, 0.0, 0.0], [BL, 0.8, 1.0], |_| [0.0; 3]);
    s.load = bank_load;
    let (gm, km) = law.gk();
    for p in &mut s.pts {
        let sz = -RHO * G * (1.0 - p.x[2]);
        let k0 = 1.0 - law.phi.sin();
        let st = [k0 * sz, k0 * sz, sz];
        let mean = (st[0] + st[1] + st[2]) / 3.0;
        let e = st.map(|x| (x - mean) / (2.0 * gm) + mean / (3.0 * km));
        for a in 0..3 {
            p.b[a][a] = (2.0 * e[a]).exp();
        }
        p.el = p.vol0 * en(&e, gm, km);
        if p.x[2] > 1.0 - dx / 2.0 && p.x[0] > BL - 0.4 && p.x[1] < 0.4 {
            p.load = dx * dx / 4.0;
        }
    }
    s
}
pub fn map(s: &Sim) -> Vec<f64> {
    let mut m = vec![0.0; 23 * 4];
    for p in &s.pts {
        m[((p.x[1] / 0.2) as usize).min(3) * 23 + ((p.x[0] / 0.2) as usize).min(22)] += p.m / RHO / 0.04;
    }
    m
}
pub fn off(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f64>() * 0.04 / 2.0
}
pub fn banks() {
    let list = [
        (0.1, 0.25, 1e9, 3),
        (0.1, 0.0625, 1e9, 4),
        (0.1, 0.25, 5.0, 3),
        (0.1, 0.0625, 5.0, 4),
        (0.2 / 3.0, 0.25, 5.0, 4),
        (0.2 / 3.0, 0.125, 5.0, 5),
        (0.05, 0.25, 5.0, 7),
    ];
    let r: Vec<(String, Vec<f64>)> = std::thread::scope(|sc| {
        let h:Vec<_>=list.iter().map(|&(dx,cfl,rate,th)|sc.spawn(move||{let mut s=bank(dx,cfl,rate,th);let e0=s.energy();while s.t<1.6{s.step();}let b=s.book;let g=e0.iter().sum::<f64>()-s.energy().iter().sum::<f64>()+b.work;let m=map(&s);let fell:f64=(0..92).filter(|i|i%23>=12).map(|i|m[i]*0.04).sum();
  (format!("{} dx {dx:.3} cfl {cfl}: fell {fell:.4} m3; gave up {g:.0} J: plastic {:.1}%, relaxation less overshoot {:.1}%, transfers {:.1}%, walls {:.1}%; open by {:.0e}",if rate>1e6{"plain APIC"}else{"gradient turned"},100.0*b.plastic/g,100.0*(b.relax-b.time)/g,100.0*(b.to_grid+b.to_points)/g,100.0*b.walls/g,s.gap(e0).abs()/g),m)})).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for x in &r {
        println!("{}", x.0);
    }
    let n = |i: usize, j: usize| {
        println!(
            "  moved soil between {} and {}: {:.4} m3",
            r[i].0.split(':').next().unwrap(),
            r[j].0.split(':').next().unwrap(),
            off(&r[i].1, &r[j].1)
        )
    };
    n(0, 1);
    n(2, 3);
    n(4, 5);
    n(2, 4);
    n(4, 6);
    n(2, 6);
}

pub const TILE: f64 = 0.2;
impl Sim {
    pub fn mark(&mut self) {
        let n = self.n;
        self.held = vec![false; n[0] * n[1] * n[2]];
        let c = (TILE / self.dx).round() as usize;
        for k in self.asleep.keys() {
            let (i, j, z) = (k.0 as usize, k.1 as usize, k.2 as usize);
            for q in z * c..=(z + 1) * c {
                for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    self.held[((q + 2) * n[1] + j + b + 2) * n[0] + i + a + 2] = true;
                }
            }
        }
    }
    pub fn tile(x: &V) -> usize {
        ((x[1] / TILE) as usize).min(3) * 23 + ((x[0] / TILE) as usize).min(22)
    }
    pub fn sleep(&mut self, which: &[bool]) {
        let (g, k) = self.law.gk();
        let dx = self.dx;
        let mut m: std::collections::BTreeMap<(i64, i64, i64), Vec<P>> = Default::default();
        let mut keep = vec![];
        for p in self.pts.drain(..) {
            if which[Self::tile(&p.x)] {
                m.entry(((p.x[0] / dx).floor() as i64, (p.x[1] / dx).floor() as i64, (p.x[2] / TILE).floor() as i64))
                    .or_default()
                    .push(p);
            } else {
                keep.push(p);
            }
        }
        self.pts = keep;
        for (key, v) in m {
            let mut p = Piece::of(&v, dx);
            let (_, _, lost) = p.points(2, dx, g, k);
            self.book.rest += p.ke;
            self.book.changed += lost;
            p.el -= lost;
            p.ke = 0.0;
            p.p = [0.0; 3];
            p.bb = [[0.0; 3]; 3];
            assert!(!self.asleep.contains_key(&key));
            self.asleep.insert(key, p);
        }
        self.mark();
    }
    pub fn wake(&mut self, which: &[bool]) {
        let (g, k) = self.law.gk();
        let dx = self.dx;
        let n = (2.0 * TILE / dx).round() as usize;
        let keys: Vec<_> =
            self.asleep.iter().filter(|(_, p)| which[Self::tile(&p.at.map(|x| x / p.m))]).map(|(k, _)| *k).collect();
        for key in keys {
            let p = self.asleep.remove(&key).unwrap();
            let (v, _, lost) = p.points(n, dx, g, k);
            self.book.changed += lost;
            self.pts.extend(v);
        }
        self.mark();
    }
    pub fn heights(&self) -> Vec<f64> {
        let mut m = map(self);
        for p in self.asleep.values() {
            m[Self::tile(&p.at.map(|x| x / p.m))] += p.m / RHO / 0.04;
        }
        m
    }
    pub fn units(&self) -> i64 {
        self.pts.iter().map(|p| p.units).sum::<i64>() + self.asleep.values().map(|p| p.units).sum::<i64>()
    }
}
pub fn around(o: &mut Vec<bool>) {
    let w = o.clone();
    for t in 0..92 {
        if w[t] {
            let (x, y) = (t % 23, t / 23);
            if x > 0 {
                o[t - 1] = true;
            }
            if x < 22 {
                o[t + 1] = true;
            }
            if y > 0 {
                o[t - 23] = true;
            }
            if y < 3 {
                o[t + 23] = true;
            }
        }
    }
}
/// The bank, asleep to begin with. Wakes where its own strength says it fails, and where yielding reaches the border.
pub fn adaptive(dx: f64, th: usize, limit: f64, back: bool) -> (String, Vec<f64>) {
    let clock = Instant::now();
    let mut s = bank(dx, 0.25, 5.0, th);
    let u0 = s.units();
    s.sleep(&[true; 92]);
    s.book = Book::default();
    let e0 = s.energy();
    let ka = (std::f64::consts::FRAC_PI_4 - s.law.phi / 2.0).tan();
    let every = (0.01 / s.dt).round() as usize;
    let mut n = 0usize;
    let mut seen = vec![0.0; 92];
    let mut quiet = [0; 92];
    let (mut woke, mut slept, mut most) = (0, 0, 0);
    let mut change = 0.0;
    while s.t < 1.6 {
        s.step();
        n += 1;
        most = most.max(s.pts.len());
        if n % every != 0 {
            continue;
        }
        let c = Instant::now();
        let h = s.heights();
        let q = (s.load)(s.t);
        let mut up = vec![false; 92];
        let mut has = vec![false; 92];
        let mut load = vec![0.0; 92];
        let mut bond = vec![(0.0, 0.0); 92];
        for p in s.asleep.values() {
            let t = Sim::tile(&p.at.map(|x| x / p.m));
            has[t] = true;
            load[t] += p.load * q / 0.04;
            bond[t].0 += p.bond;
            bond[t].1 += p.vol0;
        }
        for t in 0..92 {
            if !has[t] {
                continue;
            }
            let (x, y) = ((t % 23) as i32, (t / 23) as i32);
            for (a, b) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (i, j) = (x + a, y + b);
                if i < 0 || j < 0 || i > 22 || j > 3 {
                    continue;
                }
                let bare = h[t] - h[(j * 23 + i) as usize] - TILE * s.law.phi.tan();
                if bare > 0.0 && (RHO * G * bare + load[t]) * ka * 1.2 > 2.0 * s.law.coh * bond[t].0 / bond[t].1 {
                    let reach = ((bare * ka + TILE) / TILE).ceil() as i32;
                    for r in 0..=reach {
                        for z in -1..=1 {
                            let (i, j) = (x - a * r + b * z, y - b * r + a * z);
                            if i >= 0 && j >= 0 && i < 23 && j < 4 {
                                up[(j * 23 + i) as usize] = true;
                            }
                        }
                    }
                }
            }
        }
        let mut st = vec![[0.0; 3]; 92];
        for p in &s.pts {
            let a = &mut st[Sim::tile(&p.x)];
            a[0] += p.m;
            a[1] += p.m * p.ep.min(2.0);
            a[2] += p.m * p.v.iter().map(|x| x * x).sum::<f64>();
        }
        let mut grew = vec![false; 92];
        let mut rest = vec![false; 92];
        for t in 0..92 {
            let e = if st[t][0] > 0.0 { st[t][1] / st[t][0] } else { 0.0 };
            let d = e - seen[t];
            seen[t] = e;
            grew[t] = st[t][0] > 0.0 && d > limit;
            let ok = st[t][0] > 0.0 && (st[t][2] / st[t][0]).sqrt() < 0.01 && d.abs() < 2e-4;
            quiet[t] = if ok { quiet[t] + 1 } else { 0 };
            rest[t] = quiet[t] >= 10;
        }
        around(&mut grew);
        for t in 0..92 {
            up[t] = (up[t] || grew[t]) && has[t];
        }
        if up.iter().any(|x| *x) {
            woke += up.iter().filter(|x| **x).count();
            s.wake(&up);
        }
        if back && s.t > 0.65 {
            for t in 0..92 {
                if rest[t] {
                    let (x, y) = ((t % 23) as i32, (t / 23) as i32);
                    for (a, b) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                        let (i, j) = (x + a, y + b);
                        if i < 0 || j < 0 || i > 22 || j > 3 {
                            continue;
                        }
                        let bare = h[t] - h[(j * 23 + i) as usize] - TILE * s.law.phi.tan();
                        let c = s.law.coh * (1.0 - st[t][1] / st[t][0] / SOFT).max(0.0);
                        if bare > 0.0 && RHO * G * bare * ka * 1.5 > 2.0 * c {
                            rest[t] = false;
                        }
                    }
                    if has[t] || grew[t] {
                        rest[t] = false;
                    }
                }
            }
            if rest.iter().any(|x| *x) {
                slept += rest.iter().filter(|x| **x).count();
                s.sleep(&rest);
            }
        }
        change += c.elapsed().as_secs_f64();
    }
    let b = s.book;
    let e = s.energy();
    let g = e0.iter().sum::<f64>() - e.iter().sum::<f64>() + b.work;
    let m = s.heights();
    let fell: f64 = (0..92).filter(|i| i % 23 >= 12).map(|i| m[i] * 0.04).sum();
    (format!("adaptive dx {dx:.3}{}: fell {fell:.4} m3; units off by {}; gave up {g:.0} J: plastic {:.1}%, transfers {:.1}%, walls {:.1}%, changes of form {:.2}%, put to rest {:.2}%, open by {:.0e}; {:.1} M point-steps, at most {most} points, {} left; {woke} tiles woken, {slept} put to sleep; checks and changes {:.0} ms of {:.1} s",if back{""}else{", never back"},s.units()-u0,100.0*b.plastic/g,100.0*(b.to_grid+b.to_points)/g,100.0*b.walls/g,100.0*b.changed/g,100.0*b.rest/g,s.gap(e0).abs()/g,s.steps as f64/1e6,s.pts.len(),change*1e3,clock.elapsed().as_secs_f64()),m)
}
pub fn compare() {
    let h = 0.2 / 3.0;
    let (full, ad) = std::thread::scope(|sc| {
        let f: Vec<_> = [(0.1, 3), (h, 4), (0.05, 8)]
            .iter()
            .map(|&(dx, th)| {
                sc.spawn(move || {
                    let mut s = bank(dx, 0.25, 5.0, th);
                    while s.t < 1.6 {
                        s.step();
                    }
                    (map(&s), s.steps)
                })
            })
            .collect();
        let a: Vec<_> =
            [(0.1, 2, 0.002, true), (h, 3, 0.002, true), (0.05, 4, 0.002, true), (h, 2, 0.002, false), (h, 2, 0.0005, true)]
                .iter()
                .map(|&(dx, th, l, b)| sc.spawn(move || adaptive(dx, th, l, b)))
                .collect();
        (
            f.into_iter().map(|h| h.join().unwrap()).collect::<Vec<_>>(),
            a.into_iter().map(|h| h.join().unwrap()).collect::<Vec<_>>(),
        )
    });
    for (i, (t, m)) in ad.iter().enumerate() {
        let j = [0, 1, 2, 1, 1][i];
        println!("{}{t}\n   against its own reference {:.4} m3, against the finest {:.4} m3 (that reference: {:.4}); reference {:.1} M point-steps",if i==4{"(limit 0.0005) "}else{""},off(m,&full[j].0),off(m,&full[2].0),off(&full[j].0,&full[2].0),full[j].1 as f64/1e6);
    }
}

/// What the border does, taken apart. Points stay points throughout, so changing form cannot be the cause.
/// `ring`: how many tiles around the live ones may move, elastically only; what lies beyond is held still. None: all may move.
pub fn border(dx: f64, th: usize, ring: Option<usize>, limit: f64) -> (Vec<f64>, f64, usize, f64, f64) {
    let mut s = bank(dx, 0.25, 5.0, th);
    let every = (0.01 / s.dt).round() as usize;
    let mut ice: Vec<P> = vec![];
    let mut gone = 0.0;
    let mut full = vec![false; 92];
    let ka = (std::f64::consts::FRAC_PI_4 - s.law.phi / 2.0).tan();
    let mut seen = vec![0.0; 92];
    let mut n = 0;
    let sort = |s: &mut Sim, ice: &mut Vec<P>, full: &[bool]| {
        let mut near = full.to_vec();
        for _ in 0..ring.unwrap_or(0) {
            around(&mut near);
        }
        if ring.is_none() {
            near = vec![true; 92];
        }
        let mut all: Vec<P> = s.pts.drain(..).collect();
        all.append(ice);
        let was: Vec<bool> = (0..92).map(|t| near[t]).collect();
        for mut p in all {
            let t = Sim::tile(&p.x);
            if full[t] {
                p.live = true;
            }
            if was[t] || p.v != [0.0; 3] {
                s.pts.push(p);
            } else {
                ice.push(p);
            }
        }
        let n = s.n;
        s.held = vec![false; n[0] * n[1] * n[2]];
        for p in ice.iter() {
            let i = p.x.map(|x| (x / s.dx).floor() as usize);
            for (a, b, c) in [(0, 0, 0), (1, 0, 0), (0, 1, 0), (1, 1, 0), (0, 0, 1), (1, 0, 1), (0, 1, 1), (1, 1, 1)] {
                s.held[((i[2] + c + 2) * n[1] + i[1] + b + 2) * n[0] + i[0] + a + 2] = true;
            }
        }
    };
    for p in &mut s.pts {
        p.live = false;
    }
    sort(&mut s, &mut ice, &full);
    while s.t < 1.6 {
        s.step();
        n += 1;
        // Loose bits may fly off the end of the floor. They are taken out, and counted.
        let size = s.n;
        s.pts.retain(|p| {
            let inside = (0..3).all(|a| p.x[a] > -0.5 * dx && p.x[a] < (size[a] as f64 - 4.5) * dx);
            gone += if inside { 0.0 } else { p.m / RHO };
            inside
        });
        if n % every != 0 {
            continue;
        }
        let mut h = map(&s);
        for p in &ice {
            h[Sim::tile(&p.x)] += p.m / RHO / 0.04;
        }
        let q = (s.load)(s.t);
        let mut st = vec![[0.0; 4]; 92];
        for p in s.pts.iter().chain(&ice) {
            let a = &mut st[Sim::tile(&p.x)];
            a[0] += p.m;
            a[1] += p.m * p.ep.min(2.0);
            a[2] += p.load * q / 0.04;
            a[3] += p.m * (1.0 - p.ep / SOFT).max(0.0);
        }
        let mut up = vec![false; 92];
        for t in 0..92 {
            if full[t] || st[t][0] == 0.0 {
                continue;
            }
            let (x, y) = ((t % 23) as i32, (t / 23) as i32);
            for (a, b) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (i, j) = (x + a, y + b);
                if i < 0 || j < 0 || i > 22 || j > 3 {
                    continue;
                }
                let bare = h[t] - h[(j * 23 + i) as usize] - TILE * s.law.phi.tan();
                if bare > 0.0 && (RHO * G * bare + st[t][2]) * ka * 1.2 > 2.0 * s.law.coh * st[t][3] / st[t][0] {
                    let reach = ((bare * ka + TILE) / TILE).ceil() as i32;
                    for r in 0..=reach {
                        for z in -1..=1 {
                            let (i, j) = (x - a * r + b * z, y - b * r + a * z);
                            if i >= 0 && j >= 0 && i < 23 && j < 4 {
                                up[(j * 23 + i) as usize] = true;
                            }
                        }
                    }
                }
            }
        }
        let mut grew = vec![false; 92];
        for t in 0..92 {
            let e = if st[t][0] > 0.0 { st[t][1] / st[t][0] } else { 0.0 };
            grew[t] = e - seen[t] > limit;
            seen[t] = e;
        }
        around(&mut grew);
        let before = full.clone();
        for t in 0..92 {
            full[t] |= up[t] || grew[t];
        }
        if full != before {
            sort(&mut s, &mut ice, &full);
        } else if !ice.is_empty() {
            sort(&mut s, &mut ice, &full);
        }
    }
    let mut m = map(&s);
    for p in &ice {
        m[Sim::tile(&p.x)] += p.m / RHO / 0.04;
    }
    let fell = (0..92).filter(|i| i % 23 >= 12).map(|i| m[i] * 0.04).sum();
    (m, fell, full.iter().filter(|x| **x).count(), s.steps as f64 / 1e6, gone)
}
pub fn borders(k: usize) {
    let (dx, th) = [(0.1, 2), (0.2 / 3.0, 4), (0.05, 6)][k];
    let kinds = [
        ("held border", Some(0), 0.002),
        ("1 elastic tile, then held", Some(1), 0.002),
        ("2 elastic tiles, then held", Some(2), 0.002),
        ("all else elastic", None, 0.002),
        ("all else elastic, earlier", None, 0.0005),
    ];
    let (full, r) = std::thread::scope(|sc| {
        let f = sc.spawn(move || {
            let mut s = bank(dx, 0.25, 5.0, th);
            while s.t < 1.6 {
                s.step();
            }
            let b = s.book;
            (map(&s), s.steps as f64 / 1e6, b)
        });
        let h: Vec<_> = kinds.iter().map(|&(_, r, l)| sc.spawn(move || border(dx, th, r, l))).collect();
        (f.join().unwrap(), h.into_iter().map(|h| h.join().unwrap()).collect::<Vec<_>>())
    });
    let fell: f64 = (0..92).filter(|i| i % 23 >= 12).map(|i| full.0[i] * 0.04).sum();
    println!("dx {dx:.3}: fully resolved fell {fell:.4} m3, {:.1} M point-steps", full.1);
    for ((n, ..), (m, f, t, w, g)) in kinds.iter().zip(&r) {
        println!(
            "  {n:28} fell {f:.4}, misplaced {:.4} m3, {t} tiles resolved, {w:.1} M point-steps, {g:.5} m3 flew off",
            off(m, &full.0)
        );
    }
}
/// The same law on coarser cells everywhere: what any refinement scheme has to beat.
pub fn scales() {
    let list = [(0.2, 1), (0.4 / 3.0, 1), (0.1, 2), (0.2 / 3.0, 4), (0.05, 16)];
    let r: Vec<_> = std::thread::scope(|sc| {
        let h: Vec<_> = list
            .iter()
            .map(|&(dx, th)| {
                sc.spawn(move || {
                    let mut s = bank(dx, 0.25, 5.0, th);
                    let e0 = s.energy();
                    while s.t < 1.6 {
                        s.step();
                    }
                    let b = s.book;
                    let g = e0.iter().sum::<f64>() - s.energy().iter().sum::<f64>() + b.work;
                    (
                        map(&s),
                        s.steps as f64 / 1e6,
                        100.0 * b.plastic / g,
                        100.0 * (b.to_grid + b.to_points) / g,
                        s.gap(e0).abs() / g,
                    )
                })
            })
            .collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for ((dx, _), (m, w, p, t, o)) in list.iter().zip(&r) {
        let fell: f64 = (0..92).filter(|i| i % 23 >= 12).map(|i| m[i] * 0.04).sum();
        println!("dx {dx:.3} everywhere: fell {fell:.4} m3, off the finest by {:.4} m3, {w:.2} M point-steps; plastic {p:.1}%, transfers {t:.1}%, open by {o:.0e}",off(m,&r[4].0));
    }
}

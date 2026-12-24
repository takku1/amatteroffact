//! Simple motions, one at a time, and the same motion seen from many frames.
use super::*;
pub fn basics(rate: f64, cfl: f64, own: bool) -> Vec<String> {
    let el = Law { e: 1e6, phi: 0.6109, coh: 5000.0, plastic: false };
    let mut out = vec![];
    let name = if rate > 1e6 {
        "APIC".to_string()
    } else if own {
        format!("turned, {rate}/s")
    } else {
        format!("spin repaid, {rate}/s")
    };
    let mut go = |what: &str, mut s: Sim, end: f64, say: &dyn Fn(&Sim, V, (V, V)) -> String| {
        s.turn = TURNED;
        let e0 = s.energy();
        let m0 = s.moments();
        while s.t < end {
            s.step();
        }
        let b = s.book;
        let sc = e0.iter().map(|x| x.abs()).sum::<f64>().max(1e-9);
        out.push(format!(
            "{name} | cfl {cfl} | {what}: {} | transfers {:.2}%, time {:+.2}%, walls {:.2}% | account open by {:.0e}",
            say(&s, e0, m0),
            100.0 * (b.to_grid + b.to_points) / sc,
            100.0 * b.time / sc,
            100.0 * b.walls / sc,
            s.gap(e0).abs() / sc
        ));
    };
    let dx = 0.1;
    let c = [0.8, 0.8, 0.8];
    let mut s = Sim::new([3.0, 1.8, 1.8], dx, cfl, el, FREE, rate, 2);
    s.fill([0.4, 0.4, 0.4], [1.2, 1.2, 1.2], |_| [1.0, 0.1, 0.05]);
    go("translation, 1 s", s, 1.0, &|s, e, m| {
        let a = s.moments().0;
        format!("kinetic kept {:.6}, momentum off {:.0e}", s.energy()[0] / e[0], (a[0] - m.0[0]).abs() / m.0[0])
    });
    let mut s = Sim::new([1.6, 1.6, 1.6], dx, cfl, el, FREE, rate, 2);
    s.fill([0.5, 0.5, 0.6], [1.1, 1.1, 1.0], |x| cross([0.0, 0.0, 6.0], [x[0] - c[0], x[1] - c[1], x[2] - c[2]]));
    go("rotation at 6/s, 1 s", s, 1.0, &|s, e, m| {
        format!("energy kept {:.4}, spin kept {:.6}", (s.energy()[0] + s.energy()[2]) / e[0], s.moments().1[2] / m.1[2])
    });
    let mut s = Sim::new([4.0, 1.6, 1.6], dx, cfl, el, FREE, rate, 2);
    s.fill([0.5, 0.5, 0.6], [1.1, 1.1, 1.0], |x| {
        let w = cross([0.0, 0.0, 6.0], [x[0] - c[0], x[1] - c[1], x[2] - c[2]]);
        [w[0] + 2.0, w[1], w[2]]
    });
    go("the same, travelling at 2 m/s", s, 1.0, &|s, e, m| {
        let t = |a: (V, V), s: &Sim| {
            a.1[2]
                - (s.pts.iter().map(|p| p.m * p.x[0]).sum::<f64>() * a.0[1]
                    - s.pts.iter().map(|p| p.m * p.x[1]).sum::<f64>() * a.0[0])
                    / s.pts.iter().map(|p| p.m).sum::<f64>()
        };
        let m0 = s.pts.iter().map(|p| p.m).sum::<f64>();
        let own = t(s.moments(), s);
        let had = m.1[2] + m.0[0] * 0.8;
        format!(
            "energy kept {:.4}, own spin kept {:.6}",
            (s.energy()[0] + s.energy()[2] - 2.0 * m0) / (e[0] - 2.0 * m0),
            own / had
        )
    });
    let mut s = Sim::new([1.6, 1.6, 2.6], dx, cfl, el, Walls { grav: true, ..FREE }, rate, 2);
    s.fill([0.5, 0.5, 1.8], [1.1, 1.1, 2.4], |_| [0.0; 3]);
    go("free fall, 0.5 s", s, 0.5, &|s, _, _| {
        let z = s.pts.iter().map(|p| p.x[2]).sum::<f64>() / s.pts.len() as f64;
        format!("fell {:.4} m of {:.4}", 2.1 - z, 0.5 * G * s.t * s.t)
    });
    let mut s = Sim::new([2.2, 1.4, 1.4], dx, cfl, el, FREE, rate, 2);
    s.fill([0.5, 0.5, 0.5], [1.7, 0.9, 0.9], |x| [1.0 * (std::f64::consts::PI * (x[0] - 1.1) / 1.2).sin(), 0.0, 0.0]);
    go("elastic bar ringing, 0.5 s", s, 0.5, &|s, e, _| format!("energy kept {:.4}", (s.energy()[0] + s.energy()[2]) / e[0]));
    let mut s = Sim::new([0.4, 0.4, 1.6], dx, cfl, el, Walls { floor: true, back: false, sides: true, grav: true }, rate, 2);
    s.fill([0.0, 0.0, 0.0], [0.4, 0.4, 1.0], |_| [0.0; 3]);
    let (gm, km) = el.gk();
    for p in &mut s.pts {
        let sz = -RHO * G * (1.0 - p.x[2]);
        let ez = sz / (km + 4.0 / 3.0 * gm);
        p.b[2][2] = (2.0 * ez).exp();
        p.el = p.vol0 * en(&[0.0, 0.0, ez], gm, km);
    }
    go("column at rest under its weight, 1 s", s, 1.0, &|s, _, _| {
        let (g, k) = s.law.gk();
        let mut er: f64 = 0.0;
        let mut v: f64 = 0.0;
        for p in &s.pts {
            let e = strain(&p.b);
            let t = e.0[0] + e.0[1] + e.0[2];
            let sz = build(&[0, 1, 2].map(|a| 2.0 * g * (e.0[a] - t / 3.0) + k * t), &e.1)[2][2];
            if p.x[2] > 0.1 && p.x[2] < 0.85 {
                er = er.max((sz + RHO * G * (1.0 - p.x[2])).abs() / (RHO * G));
            }
            v = v.max(p.v[2].abs());
        }
        format!("stress off by at most {:.1}% of the base, speed {:.4} m/s", 100.0 * er, v)
    });
    let soil = Law { plastic: true, ..el };
    let mut s = Sim::new(
        [2.6, 0.6, 1.4],
        dx,
        cfl,
        Law { coh: 0.0, ..soil },
        Walls { floor: true, back: true, sides: true, grav: true },
        rate,
        2,
    );
    s.fill([0.0, 0.0, 0.0], [0.8, 0.6, 1.0], |_| [0.0; 3]);
    go("loose column collapsing, 1.5 s", s, 1.5, &|s, e, _| {
        let g = e.iter().sum::<f64>() - s.energy().iter().sum::<f64>();
        let toe = s.pts.iter().map(|p| p.x[0]).fold(0.0, f64::max);
        let b = s.book;
        format!(
            "gave up {g:.1} J: plastic {:.1}%, relaxation {:.1}%, transfers {:.1}%, walls {:.1}%, time {:.1}%; front {toe:.3} m",
            100.0 * b.plastic / g,
            100.0 * b.relax / g,
            100.0 * (b.to_grid + b.to_points) / g,
            100.0 * b.walls / g,
            -100.0 * b.time / g
        )
    });
    out
}

/// The same spinning body in many frames of reference: at rest, travelling, shifted against the grid, turned.
pub fn frames() {
    let el = Law { e: 1e6, phi: 0.6109, coh: 5000.0, plastic: false };
    let dx = 0.1;
    let run = |name: &'static str, rate: f64, mode: u8, go: V, shift: V, axis: usize, cfl: f64| {
        let c = [1.2 + shift[0] * dx, 1.2 + shift[1] * dx, 1.2 + shift[2] * dx];
        let mut s = Sim::new([4.6, 4.6, 4.6], dx, cfl, el, FREE, rate, 1);
        s.own = mode == OWN;
        s.turn = if mode < 9 { mode } else { REPAID };
        let mut w = [0.0; 3];
        w[axis] = 6.0;
        let mut half = [0.3; 3];
        half[axis] = 0.2;
        s.fill([0, 1, 2].map(|a| c[a] - half[a]), [0, 1, 2].map(|a| c[a] + half[a]), |x| {
            let r = cross(w, [x[0] - c[0], x[1] - c[1], x[2] - c[2]]);
            [r[0] + go[0], r[1] + go[1], r[2] + go[2]]
        });
        let own_spin = |s: &Sim| {
            let (a, l) = s.moments();
            let m: f64 = s.pts.iter().map(|p| p.m).sum();
            let x = [0, 1, 2].map(|a| s.pts.iter().map(|p| p.m * p.x[a]).sum::<f64>() / m);
            l[axis] - cross(x, a)[axis]
        };
        let m: f64 = s.pts.iter().map(|p| p.m).sum();
        let bulk = 0.5 * m * go.iter().map(|x| x * x).sum::<f64>();
        let e0 = s.energy();
        let l0 = own_spin(&s);
        let mut most = f64::MIN;
        let mut b0 = 0.0;
        while s.t < 1.0 {
            s.step();
            let b = s.book.to_grid + s.book.to_points;
            most = most.max(b0 - b);
            b0 = b;
        }
        let e = s.energy();
        format!("{name:38} travels {:?} shift {:?} axis {axis} cfl {cfl:.4}: energy {:+.3}%, spin off {:.0e}, transfers lost {:.3}%, largest gain in one step {:.0e} J, size {:.3}",go,shift,100.0*((e[0]+e[2]-bulk)/(e0[0]-bulk)-1.0),(own_spin(&s)/l0-1.0).abs(),100.0*(s.book.to_grid+s.book.to_points)/(e0[0]-bulk),most,{let m:f64=s.pts.iter().map(|p|p.m).sum();let x=[0,1,2].map(|a|s.pts.iter().map(|p|p.m*p.x[a]).sum::<f64>()/m);(s.pts.iter().map(|p|p.m*(0..3).map(|a|(p.x[a]-x[a]).powi(2)).sum::<f64>()).sum::<f64>()/m/(0.22/3.0)).sqrt()})
    };
    let z = [0.0; 3];
    let mut jobs = vec![];
    for (n, r, o) in [
        ("plain APIC", 1e9, REPAID),
        ("spin repaid at each point", 5.0, REPAID),
        ("moved by own velocity", 5.0, OWN),
        ("gradient carried", 5.0, CARRIED),
        ("gradient turned", 5.0, TURNED),
        ("turned, with a limiter", 5.0, LIMITED),
    ] {
        for (g, sh, ax, c) in [
            (z, z, 2, 0.25),
            ([2.0, 0.0, 0.0], z, 2, 0.25),
            ([2.0, 1.3, 0.7], z, 2, 0.25),
            (z, [0.5, 0.25, 0.1], 2, 0.25),
            (z, z, 0, 0.25),
            (z, z, 2, 0.0625),
        ] {
            jobs.push((n, r, o, g, sh, ax, c));
        }
    }
    let out: Vec<String> = std::thread::scope(|s| {
        let run = &run;
        let h: Vec<_> = jobs.iter().map(|&(n, r, o, g, sh, ax, c)| s.spawn(move || run(n, r, o, g, sh, ax, c))).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for o in out {
        println!("{o}");
    }
}

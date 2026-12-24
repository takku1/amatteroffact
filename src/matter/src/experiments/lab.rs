//! Laboratory experiments: one mechanism at a time, where possible with an exact or published answer.

use super::*;

const PI: f64 = std::f64::consts::PI;

/// Three columns of dry sand, as tall as half, one and a half and four times their radius.
fn column_collapse() -> Experiment {
    let p = Params::new(320, 176, 0.1); let mid = [3.5, 10.5, 22.5]; let high = [0.4, 1.2, 3.2];
    let cols = build(&p, |x, y| { let n = (0..3).find(|&i| (x - mid[i]).hypot(y - 8.8) < 0.8); (0.5, only(SAND, n.map_or(0.0, |i| high[i])), 0) });
    ask(scene("column-collapse", p, cols, vec![wait(0.5), wait(1), wait(6)], 8.8, Box::new(move |p, s, _, _| {
        let all: Vec<(f64, f64)> = (0..3).map(|i| spread_of(p, &s[3], SAND, mid[i], 8.8, |x, _| (x - mid[i]).abs() < [3.5, 3.5, 8.5][i])).collect(); let got: Vec<f64> = all.iter().map(|a| a.0).collect();
        let want: Vec<f64> = high.iter().map(|h| { let a = h / 0.8; 0.8 * (1.0 + if a < 1.7 { 1.24 * a } else { 1.6 * a.sqrt() }) }).collect();
        (format!("final radius {} m; published {} m; reach along the diagonals over reach along the grid, less 1: {}", show(&got, 2), show(&want, 2), show(&all.iter().map(|a| a.1).collect::<Vec<_>>(), 2)), got.iter().zip(&want).all(|(g, w)| (g / w - 1.0).abs() < 0.2))
    })), "Grains", "Collapse of tall and squat sand columns", "Lube and others (2004) measured the final radius: r0(1 + 1.24a) for squat columns and r0(1 + 1.6 sqrt a) for tall ones, whatever the grain. A two-dimensional flow model is known to overshoot for tall ones.", "radius of the tall one, m", |p, s| spread_of(p, s, SAND, 22.5, 8.8, |x, _| x > 14.0).0)
}

/// The same column on the Moon, on Earth and on a heavy planet.
fn gravity(name: &'static str, title: &'static str, g: f32) -> Experiment {
    let mut p = Params::new(128, 128, 0.1); p.g = g; let t = (9.81 / g as f64).sqrt();
    let cols = build(&p, |x, y| (0.5, only(SAND, if (x - 6.4).hypot(y - 6.4) < 0.8 { 1.2 } else { 0.0 }), 0));
    ask(scene(name, p, cols, vec![wait(0.4 * t), wait(0.6 * t), wait(5.0 * t)], 6.4, Box::new(move |p, s, _, series| {
        let peak = series.iter().map(|s| s.motion).fold(0.0, f64::max); let stop = series.iter().filter(|s| s.motion > 0.01 * peak).map(|s| s.t).fold(0.0, f64::max);
        let r = spread_of(p, &s[3], SAND, 6.4, 6.4, everywhere).0;
        (format!("final radius {r:.2} m, over in {stop:.2} s, which is {:.2} in units of sqrt(height / g)", stop / (1.2 / p.g as f64).sqrt()), (r - 2.29).abs() < 0.46)
    })), "Grains", title, "Dry friction has no scale of its own, so the heap must be the same on every planet; only the clock changes, with 1 / sqrt(g).", "radius, m", |p, s| spread_of(p, s, SAND, 6.4, 6.4, everywhere).0)
}

/// Three equal ridges, turned 0, 22.5 and 45 degrees to the grid.
fn turned_ridges() -> Experiment {
    let p = Params::new(288, 96, 0.1); let turn = [0.0f64, 22.5, 45.0].map(|a| a.to_radians());
    let place = move |x: f64, y: f64| { let n = (x / 9.6) as usize; let (u, v) = (x - 9.6 * (n as f64 + 0.5), y - 4.8); let (s, c) = turn[n.min(2)].sin_cos(); (n.min(2), u * c + v * s, -u * s + v * c) };
    let cols = build(&p, |x, y| { let (_, a, b) = place(x, y); (0.5, only(SAND, if a.abs() < 2.5 && b.abs() < 0.6 { 1.0 } else { 0.0 }), 0) });
    ask(scene("turned-ridges", p, cols, vec![wait(0.5), wait(5)], 4.8, Box::new(move |p, s, _, _| {
        let half: Vec<f64> = (0..3).map(|n| (0..s[2].c.len()).filter(|&i| s[2].c[i].h[SAND] > 20_000).map(|i| spot(p, i as u32)).map(|(x, y)| place(x, y)).filter(|t| t.0 == n && t.1.abs() < 1.0).map(|t| t.2.abs()).fold(0.0, f64::max)).collect();
        (format!("half width at 0, 22.5 and 45 degrees: {} m", show(&half, 2)), half.iter().fold(0.0, |a: f64, &b| a.max(b)) - half.iter().fold(9.0, |a: f64, &b| a.min(b)) < 0.2)
    })), "Grains", "Does the grid show? Ridges at three angles", "Nature has no grid. All three ridges must end equally wide, within a cell or two.", "sand moved off the ridges, m3", move |p, s| volume(p, s, SAND, move |x, y| { let t = place(x, y); t.2.abs() > 0.6 || t.1.abs() > 2.5 }))
}

/// Sand poured without end on a small round table.
fn pile_on_a_table() -> Experiment {
    let p = Params::new(96, 96, 0.1); let r = |x: f64, y: f64| (x - 4.8).hypot(y - 4.8);
    let cols = build(&p, |x, y| (if r(x, y) < 2.0 { 2.5 } else { 0.5 }, [0.0; 6], 0));
    let pour = || vec![source(&p, |x, y| r(x, y) < 0.3, SAND, 0.03), edit(&p, |x, y| r(x, y) > 3.0, put(SAND, -1.0))];
    ask(scene("pile-on-a-table", p, cols, vec![feed(60, pour()), feed(120, pour()), feed(240, pour())], 4.8, Box::new(move |p, s, _, series| {
        let held: Vec<f64> = s.iter().map(|s| volume(p, s, SAND, |x, y| r(x, y) < 2.0)).collect(); let late: Vec<f64> = series[30..].iter().map(|s| s.probe).collect();
        let (lo, hi) = (late.iter().fold(99.0f64, |a, &b| a.min(b)), late.iter().fold(0.0f64, |a, &b| a.max(b)));
        let peak = metres(column(p, &s[3], 4.85, 4.85).h[SAND]);
        (format!("the table holds {} m3; once full it wanders between {lo:.2} and {hi:.2}; the cone is {peak:.2} m high on a 2 m radius, slope {:.2} against friction 0.60", show(&held, 2), peak / 2.0), (held[3] / held[2] - 1.0).abs() < 0.05 && peak / 2.0 > 0.4 && peak / 2.0 < 0.75)
    })), "Grains", "Sand poured on a table until it spills", "The cone grows to the friction angle and then stays: every grain poured on pushes one off. Real sand does this in bursts (avalanches of many sizes).", "sand held by the table, m3", move |p, s| volume(p, s, SAND, move |x, y| r(x, y) < 2.0))
}

/// Two equal bins with a narrow slot, one of sand and one of water.
fn slot() -> Experiment {
    let p = Params::new(128, 128, 0.1);
    let wall = |x: f64, y: f64| { let v = y % 6.4; (x < 4.4 && !(0.4..=5.6).contains(&v)) || x < 0.4 || ((4.0..4.4).contains(&x) && (v - 3.0).abs() > 0.4) };
    let cols = build(&p, |x, y| if wall(x, y) { (4.0, [0.0; 6], 0) } else { (0.5, only(if y < 6.4 { SAND } else { WATER }, if x < 4.0 { 2.0 } else { 0.0 }), 0) });
    let clear = || vec![edit(&p, |x, _| x > 4.6, Edit::new(0).with(SAND, -9.0).with(WATER, -9.0))];
    ask(scene("slot", p, cols, vec![feed(2, clear()), feed(6, clear()), feed(52, clear())], 3.0, Box::new(|p, s, _, _| {
        let left = |j: usize, k: usize| volume(p, &s[j], k, |x, _| x < 4.0);
        let (sand, water): (Vec<f64>, Vec<f64>) = ((0..4).map(|j| left(j, SAND)).collect(), (0..4).map(|j| left(j, WATER)).collect());
        (format!("left in the bin after 0, 2, 8 and 60 s: sand {} m3, water {} m3", show(&sand, 1), show(&water, 1)), sand[3] > 0.3 * sand[0] && water[3] < 0.05 * water[0])
    })), "Grains", "Sand and water leave through the same slot", "Water drains to the floor. Sand stops by itself when what is left leans at its own angle.", "sand left in its bin, m3", |p, s| volume(p, s, SAND, |x, _| x < 4.0))
}

/// A resting heap on a table that shakes up and down.
fn shaken_heap() -> Experiment {
    let p = Params::new(128, 128, 0.1);
    let cols = build(&p, |x, y| (0.5, only(SAND, (1.6 - 0.55 * (x - 6.4).hypot(y - 6.4)).max(0.0)), 0));
    let high = |p: &Params, s: &Shot| metres(column(p, s, 6.4, 6.4).h[SAND]);
    ask(scene("shaken-heap", p, cols, vec![wait(5), Stage { shake: Some((0.9, 5.0)), ..wait(20) }, wait(5)], 6.4, Box::new(move |p, s, _, _| {
        let h: Vec<f64> = s.iter().map(|s| high(p, s)).collect(); (format!("height {} m at the start, before, after shaking and at rest", show(&h, 3)), h[3] < 0.8 * h[1])
    })), "Grains", "A sand heap on a shaking table", "Real sand shaken up and down at 0.9 g five times a second loosens and flattens. Pure friction scales with weight, so a model with nothing else cannot.", "height, m", high)
}

/// Six materials let go at the top of the same steep chute.
fn chute_race() -> Experiment {
    let mut p = Params::new(256, 96, 0.25); p.air_c = -1.0; let kinds = [RUBBLE, SAND, MUD, LAVA, WATER, SNOW];
    let cols = build(&p, |x, y| { let v = y % 4.0; if !(0.5..=3.5).contains(&v) { return (4.0 + 0.8 * (60.0 - x).max(0.0), [0.0; 6], 0); } (1.0 + 0.8 * (60.0 - x).max(0.0), only(kinds[(y / 4.0) as usize], if x < 6.0 { 1.0 } else { 0.0 }), 0) });
    let front = move |p: &Params, s: &Shot, n: usize| (0..s.c.len()).filter(|&i| s.c[i].h[kinds[n]] > 20_000).map(|i| spot(p, i as u32)).filter(|&(_, y)| (y / 4.0) as usize == n).map(|(x, _)| x).fold(0.0, f64::max);
    ask(scene("chute-race", p, cols, vec![wait(2), wait(2), wait(6)], 6.0, Box::new(move |p, s, _, _| {
        let f = |j: usize| (0..6).map(|n| front(p, &s[j], n)).collect::<Vec<_>>(); let (a, b) = (f(1), f(2));
        // Down a slope of 0.8 a block with friction mu starts with g (0.8 - mu) / (1 + 0.64).
        (format!("fronts for rubble, sand, mud, lava, water, snow after 2 s: {} m, after 4 s: {} m", show(&a, 1), show(&b, 1)), b[4] > b[1] && b[1] > b[0])
    })), "Grains", "Six materials race down one chute", "On a slope of 0.8 water leads, then what has least friction: snow (0.45), sand (0.6), rubble (0.7). Mud and lava thin out and lag as viscosity takes hold.", "sand front, m", move |p, s| front(p, s, 1))
}

/// Sand poured on snow, and rubble on mud.
fn wrong_order() -> Experiment {
    let mut p = Params::new(128, 128, 0.1); p.air_c = -5.0;
    let cols = build(&p, |_, y| (0.5, only(if y < 6.4 { SNOW } else { MUD }, 0.6), 0));
    let pour = || vec![edit(&p, |x, y| (x - 6.4).hypot(y - 3.2) < 1.0, put(SAND, 1e-3)), edit(&p, |x, y| (x - 6.4).hypot(y - 9.6) < 1.0, put(RUBBLE, 1e-3))];
    ask(scene("sand-on-snow", p, cols, vec![feed(2, pour()), feed(3, pour()), wait(10)], 3.2, Box::new(|p, s, _, _| {
        let c = column(p, &s[3], 6.4, 3.2); let d = column(p, &s[3], 6.4, 9.6);
        (format!("where sand fell: {:.2} m of sand with {:.2} m of snow above it; where rubble fell: {:.2} m of rubble with {:.2} m of mud above it", metres(c.h[SAND]), metres(c.h[SNOW]), metres(d.h[RUBBLE]), metres(d.h[MUD])), metres(c.h[SNOW]) < 0.01)
    })), "Limits", "Sand poured on snow, rubble on mud", "Sand dropped on snow lies on top and buries it. The engine keeps six layers in one fixed order with snow above sand, so it should fail this.", "snow above poured sand, m", |p, s| metres(column(p, s, 6.4, 3.2).h[SNOW]))
}

// ---- water ----

/// Fast shallow water meets slow deep water.
fn hydraulic_jump() -> Experiment {
    let p = Params::new(256, 48, 0.1);
    let cols = build(&p, |x, _| (if (24.0..24.4).contains(&x) { 1.12 } else { 1.0 + 0.1 * (12.0 - x).max(0.0) }, [0.0; 6], 0));
    let flow = || vec![source(&p, |x, _| x < 0.5, WATER, 2.4), outlet(&p)];
    ask(scene("hydraulic-jump", p, cols, vec![feed(5, flow()), feed(35, flow()), feed(60, flow())], 2.4, Box::new(|p, s, _, _| {
        let n = p.size[0] as usize; let row = 24 * n; let l = &s[3];
        let h = |x: usize| metres(l.c[row + x].h[WATER]); let v = |x: usize| 0.5 * (l.v[row + x][0][WATER] + l.v[row + x - 1][0][WATER]) as f64; let fr = |x: usize| v(x) / (9.81 * h(x)).sqrt();
        let jump = (20..235).rev().find(|&x| fr(x) > 1.2);
        match jump { None => ("no jump".into(), false), Some(x) => {
            let (a, b) = (x.saturating_sub(6).max(1), (x + 12).min(235)); let want = 0.5 * ((1.0 + 8.0 * fr(a).powi(2)).sqrt() - 1.0) * h(a);
            (format!("jump at {:.1} m: {:.3} m deep at {:.2} m/s (Froude {:.2}) becomes {:.3} m; exact {want:.3}", x as f64 * 0.1, h(a), v(a), fr(a), h(b)), (h(b) / want - 1.0).abs() < 0.15)
        } }
    })), "Water", "A hydraulic jump", "Fast flow must jump to the depth that keeps momentum: h2 / h1 = (sqrt(1 + 8 Fr^2) - 1) / 2 (Belanger).", "depth 8 m from the outlet, m", |p, s| metres(column(p, s, 17.6, 2.4).h[WATER]))
}

/// Water rocks in a long basin.
fn seiche(name: &'static str, title: &'static str, g: f32, seconds: f64) -> Experiment {
    let mut p = Params::new(256, 16, 0.1); (p.g, p.mats[WATER].manning, p.rest[0]) = (g, 0.0, u32::MAX);
    let cols = build(&p, |x, _| (0.5, only(WATER, 1.0 + 0.03 * (PI * x / 25.6).cos()), 0));
    ask(scene(name, p, cols, vec![wait(0.25 * seconds), wait(0.25 * seconds), wait(0.5 * seconds)], 0.8, Box::new(|p, _, _, series| {
        let mut zero = vec![]; for w in series.windows(2) { let (a, b) = (w[0].probe - 1.0, w[1].probe - 1.0); if a * b < 0.0 { zero.push(w[0].t + (w[1].t - w[0].t) * a / (a - b)); } }
        let got = if zero.len() > 1 { 2.0 * (zero[zero.len() - 1] - zero[0]) / (zero.len() - 1) as f64 } else { 0.0 }; let want = 51.2 / (p.g as f64).sqrt();
        let late = series[series.len() / 2..].iter().map(|s| (s.probe - 1.0).abs()).fold(0.0, f64::max);
        (format!("period {got:.2} s, exact {want:.2}; the swing went from 30 to {:.1} mm", late * 1e3), (got / want - 1.0).abs() < 0.03)
    })), "Water", title, "Merian: the period is 2 L / sqrt(g h). With no friction the swing should not fade.", "depth at the left end, m", |p, s| metres(column(p, s, 0.05, 0.8).h[WATER]))
}

/// A splash in deep water.
fn short_waves() -> Experiment {
    let mut p = Params::new(256, 256, 0.1); p.rest[0] = u32::MAX;
    let r = |x: f64, y: f64| (x - 12.8).hypot(y - 12.8);
    let cols = build(&p, |x, y| (0.5, only(WATER, 5.0 + 0.3 * (-(r(x, y) / 0.6).powi(2)).exp()), 0));
    ask(scene("short-waves", p, cols, vec![wait(0.5), wait(0.5), wait(0.5)], 12.8, Box::new(|_, s, _, _| {
        let crest = |s: &Shot| { let row = &s.c[128 * 256 + 136..129 * 256]; (0..row.len()).max_by_key(|&i| row[i].h[WATER]).unwrap() as f64 * 0.1 + 0.8 };
        let v = (crest(&s[3]) - crest(&s[1])) / 1.0;
        (format!("the crest runs at {v:.1} m/s; sqrt(g h) is 7.0; real waves about 2 m long run at 1.8"), v < 3.0)
    })), "Limits", "A splash in deep water", "Waves shorter than the water is deep run at sqrt(g L / 2 pi), long ones faster, so rings spread out. One speed per column cannot know this: every wave should run at sqrt(g h).", "surface at 5 m from the splash, m", |p, s| metres(column(p, s, 17.8, 12.8).h[WATER]))
}

/// Reservoirs 1, 5, 20 and 80 m deep let go on a dry, smooth bed.
fn dam_heights() -> Experiment {
    let mut p = Params::new(512, 64, 0.25); p.mats[WATER].manning = 0.0; let deep = [1.0, 5.0, 20.0, 80.0];
    let cols = build(&p, |x, y| if y % 4.0 < 0.5 { (120.0, [0.0; 6], 0) } else { (0.0, only(WATER, if x < 50.0 { deep[(y / 4.0) as usize] } else { 0.0 }), 0) });
    let front = |p: &Params, s: &Shot, n: usize| (0..p.size[0]).filter(|&i| s.c[((n * 16 + 9) as u32 * p.size[0] + i) as usize].h[WATER] > 20_000).map(|i| (i as f64 + 0.5) * p.dx as f64).fold(0.0, f64::max);
    ask(scene("dam-heights", p, cols, vec![wait(0.5), wait(0.5), wait(1.5)], 14.3, Box::new(move |p, s, _, _| {
        let v: Vec<f64> = (0..4).map(|n| (front(p, &s[2], n) - front(p, &s[1], n)) / 0.5).collect(); let want: Vec<f64> = deep.iter().map(|h: &f64| 2.0 * (9.81 * h).sqrt() - 3.0 * (9.81f64 * 0.02).sqrt()).collect();
        (format!("the place where the water is 2 cm deep runs at {} m/s; exact {} m/s", show(&v, 1), show(&want, 1)), v.iter().zip(&want).all(|(a, b)| a / b > 0.7))
    })), "Limits", "How deep a reservoir can the engine let go?", "Ritter: the front runs at 2 sqrt(g h). The engine clamps every speed to half a cell a step, here 15 m/s, so the 20 and 80 m reservoirs should come out far too slow.", "front of the 80 m reservoir, m", move |p, s| front(p, s, 3))
}

/// A current past a round pillar.
fn pillar_wake() -> Experiment {
    let mut p = Params::new(320, 128, 0.1); p.mats[WATER].manning = 0.01; let y0 = 6.4;
    let cols = build(&p, |x, y| if (x - 7.0).hypot(y - y0 - 0.05) < 0.8 { (2.0, [0.0; 6], 0) } else { (1.0 - 0.001 * x, only(WATER, 0.4), 0) });
    let flow = || vec![source(&p, |x, _| x < 0.5, WATER, 4.0), edit(&p, |x, _| x > 31.8, put(WATER, -0.03))];
    ask(scene("pillar-wake", p, cols, vec![feed(20, flow()), feed(60, flow()), feed(60, flow())], y0, Box::new(|_, _, _, series| {
        let late: Vec<f64> = series[30..].iter().map(|s| s.probe).collect(); let mean = late.iter().sum::<f64>() / late.len() as f64; let swing = (late.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / late.len() as f64).sqrt();
        let turns = late.windows(2).filter(|w| (w[0] - mean) * (w[1] - mean) < 0.0).count();
        (format!("sideways speed behind the pillar swings by {swing:.3} m/s and changes side {turns} times in 70 s"), swing > 0.05 && turns >= 6)
    })), "Water", "A current past a pillar", "Eddies should leave the two sides in turn (a vortex street), about 0.2 x speed / width = one every 8 s here.", "sideways speed 4 m behind it, m/s", |p, s| s.v[at(p, 12.0, 6.4)][1][WATER] as f64)
}

/// Thick syrup spreads from a round heap. The lava layer stands in for it: no heat loss, no strength.
fn syrup() -> Experiment {
    let mut p = Params::new(192, 192, 0.05); (p.mats[LAVA].eta, p.mats[LAVA].yield_pa, p.mats[LAVA].b, p.rest[0]) = (2000.0, 0.0, 0.0, u32::MAX);
    let cols = build(&p, |x, y| (0.5, only(LAVA, if (x - 4.8).hypot(y - 4.8) < 1.0 { 1.0 } else { 0.0 }), 0));
    let radius = |p: &Params, s: &Shot| (s.c.iter().filter(|c| c.h[LAVA] > 5000).count() as f64 * (p.dx as f64).powi(2) / PI).sqrt();
    let want = |t: f64| 0.894 * (9.81 * PI.powi(3) / (3.0 * 2000.0 / 2700.0) * t).powf(0.125);
    ask(scene("syrup", p, cols, vec![wait(5), wait(25), wait(90)], 4.8, Box::new(move |p, s, _, _| {
        let (g, w): (Vec<f64>, Vec<f64>) = ((1..4).map(|j| radius(p, &s[j])).collect(), (1..4).map(|j| want(s[j].t)).collect());
        (format!("radius after 5, 30 and 120 s: {} m; exact {} m", show(&g, 2), show(&w, 2)), g.iter().zip(&w).all(|(a, b)| (a / b - 1.0).abs() < 0.06))
    })), "Water", "Syrup spreads ever more slowly", "Huppert (1982): r = 0.894 (g V^3 / 3 nu)^(1/8) t^(1/8). Each doubling of the radius takes 256 times as long.", "radius, m", radius)
}

/// Oil let go at the bottom of a pond. The mud layer stands in for it: lighter than water, no strength.
fn oil_under_water() -> Experiment {
    let mut p = Params::new(128, 128, 0.1); (p.mats[MUD].rho, p.mats[MUD].yield_pa, p.mats[MUD].bond_pa, p.mats[MUD].eta, p.rest[0]) = (850.0, 0.0, 0.0, 0.5, u32::MAX);
    let cols = build(&p, |x, y| { let oil = if (x - 6.4).hypot(y - 6.4) < 1.0 { 0.6 } else { 0.0 }; let mut h = only(MUD, oil); h[WATER] = 1.0 - oil; (0.5, h, 0) });
    let covered = |p: &Params, s: &Shot| { let _ = p; let (mut a, mut b) = (0.0, 0.0); for c in &s.c { if c.h[MUD] > 1000 { a += c.h[MUD] as f64; if c.h[WATER] > 10_000 { b += c.h[MUD] as f64; } } } b / a };
    ask(scene("oil-under-water", p, cols, vec![wait(2), wait(8), wait(50)], 6.4, Box::new(move |p, s, _, _| {
        let c = covered(p, &s[3]); (format!("after a minute the oil reaches {:.1} m from the middle and {:.0}% of it still lies under water", reach(p, &s[3], MUD, 6.4, 6.4, everywhere), c * 100.0), c < 0.05)
    })), "Limits", "Oil let go under water", "Oil at 850 kg/m3 rises in seconds and floats as a slick. Layers here never swap places, so it should stay below.", "share of the oil under water", covered)
}

/// The same rain on rubble, sand, mud and rock.
fn infiltration() -> Experiment {
    let p = Params::new(128, 96, 0.1); let kinds = [Some(RUBBLE), Some(SAND), Some(MUD), None]; let lane = |y: f64| ((y / 2.4) as usize).min(3);
    let cols = build(&p, |x, y| if y % 2.4 < 0.3 { (3.0, [0.0; 6], 0) } else { let base = 1.0 + 0.05 * (12.8 - x); match kinds[lane(y)] { Some(k) => (base, only(k, 0.4), 0), None => (base + 0.4, [0.0; 6], 0) } });
    let rain = || vec![edit(&p, |_, y| y % 2.4 >= 0.3, put(WATER, 2e-6)), outlet(&p)];
    let in_lane = move |p: &Params, s: &Shot, n: usize| { let on: Vec<usize> = (0..s.c.len()).filter(|&i| { let (x, y) = spot(p, i as u32); lane(y) == n && y % 2.4 >= 0.3 && x < 12.0 }).collect(); let m = on.len() as f64; (on.iter().map(|&i| metres(s.q[i][SOAK])).sum::<f64>() / m * 1e3, on.iter().map(|&i| metres(s.c[i].h[WATER])).sum::<f64>() / m * 1e3) };
    ask(scene("infiltration", p, cols, vec![feed(30, rain()), feed(120, rain()), feed(300, rain())], 3.6, Box::new(move |p, s, _, _| {
        let v: Vec<(f64, f64)> = (0..4).map(|n| in_lane(p, &s[1], n)).collect(); let w: Vec<(f64, f64)> = (0..4).map(|n| in_lane(p, &s[3], n)).collect();
        (format!("rubble, sand, mud, rock after 30 s (7 mm of rain): soaked in {} mm, on top {} mm; after 450 s: soaked in {} mm, on top {} mm", show(&v.iter().map(|a| a.0).collect::<Vec<_>>(), 1), show(&v.iter().map(|a| a.1).collect::<Vec<_>>(), 1), show(&w.iter().map(|a| a.0).collect::<Vec<_>>(), 1), show(&w.iter().map(|a| a.1).collect::<Vec<_>>(), 1)), v[0].1 < 1.0 && v[1].1 < 1.0 && v[2].0 == 0.0 && v[2].1 > 1.0)
    })), "Ground", "The same rain on four grounds", "Rubble and sand drink the rain until they are full, and only then does it run off. Mud and rock shed it at once.", "water on top of the sand, mm", move |p, s| in_lane(p, s, 1).1)
}

// ---- moving sand ----

/// A steady stream over a flat bed of sand.
fn bedforms() -> Experiment {
    let p = Params::new(384, 48, 0.1);
    let cols = build(&p, |x, y| if x > 37.9 { (0.9, only(WATER, 0.35), 0) } else { (0.5 + 0.004 * (38.4 - x), { let mut h = only(SAND, if x < 36.0 { 0.4 + 0.004 * grit(7, x, y) } else { 0.4 }); h[WATER] = 0.35; h }, 0) });
    let flow = || vec![source(&p, |x, _| x < 0.5, WATER, 2.2), outlet(&p)];
    let relief = |p: &Params, s: &Shot| { let n = p.size[0] as usize; let z: Vec<f64> = (80..340).map(|x| metres(s.c[24 * n + x].h[SAND])).collect(); let m = z.len() as f64;
        let (mx, mz) = ((m - 1.0) / 2.0, z.iter().sum::<f64>() / m); let b = z.iter().enumerate().map(|(i, z)| (i as f64 - mx) * (z - mz)).sum::<f64>() / z.iter().enumerate().map(|(i, _)| (i as f64 - mx).powi(2)).sum::<f64>();
        (z.iter().enumerate().map(|(i, z)| (z - mz - b * (i as f64 - mx)).powi(2)).sum::<f64>() / m).sqrt() * 1e3 };
    ask(scene("bedforms", p, cols, vec![feed(60, flow()), feed(240, flow()), feed(600, flow())], 2.4, Box::new(move |p, s, _, _| {
        let r: Vec<f64> = s.iter().map(|s| relief(p, s)).collect(); (format!("roughness of the bed {} mm", show(&r, 1)), r[3] > 5.0 * r[0])
    })), "Erosion", "Does a flat sand bed grow ripples and dunes?", "A real stream at this speed raises dunes about as long as five depths. That needs the drag to peak just ahead of each crest, which a depth-averaged flow lacks, so the bed should stay smooth.", "roughness of the bed, mm", relief)
}

/// A river in bends through deep sand.
fn meander() -> Experiment {
    let p = Params::new(256, 160, 0.25); let mid = |x: f64| 20.0 + 5.0 * (2.0 * PI * x / 32.0).sin();
    let cols = build(&p, |x, y| { let d = (y - mid(x)).abs(); let z = 3.0 - 0.012 * x; if x > 63.0 { return (z - 0.7 * (1.0 - ramp(d, 1.0, 3.0)), [0.0; 6], 0); } (0.5, only(SAND, z - 0.5 - 0.7 * (1.0 - ramp(d, 1.0, 3.0))), 0) });
    let flow = || vec![source(&p, |x, y| x < 1.0 && (y - mid(0.0)).abs() < 1.5, WATER, 1.6), outlet(&p)];
    // At the outer bends the river should move away from the middle line.
    let swing = move |p: &Params, s: &Shot| { let mut a = 0.0; for (x, side) in [(8.0, 1.0), (24.0, -1.0), (40.0, 1.0), (56.0, -1.0)] {
        let i0 = at(p, x, 0.1); let n = p.size[0] as usize; let (mut w, mut m) = (0.0, 0.0); for y in 0..p.size[1] as usize { let h = metres(s.c[i0 + y * n].h[WATER]); w += h; m += h * ((y as f64 + 0.5) * p.dx as f64 - 20.0); } a += side * m / f64::max(w, 1e-9) / 4.0; } a };
    ask(scene("meander", p, cols, vec![feed(60, flow()), feed(540, flow()), feed(1200, flow())], 25.0, Box::new(move |p, s, _, _| {
        let a: Vec<f64> = s[1..].iter().map(|s| swing(p, s)).collect(); (format!("the bends swing {} m from the middle line after 1, 10 and 30 minutes; they were cut at 5.0", show(&a, 2)), a[2] > a[0] + 0.25)
    })), "Erosion", "Do river bends grow?", "In nature the outer bank is eaten and the inner one built up, so bends grow. That is driven by a cross-current near the bed that a single speed per column lacks. Erosion of the bank itself may still move it.", "swing of the bends, m", swing)
}

/// A round pillar standing in a sand bed under a current.
fn pier_scour() -> Experiment {
    let p = Params::new(224, 96, 0.1); let r = |x: f64, y: f64| (x - 7.0).hypot(y - 4.8);
    let cols = build(&p, |x, y| if r(x, y) < 0.6 { (3.0, [0.0; 6], 0) } else if x > 21.9 { (1.5, only(WATER, 0.5), 0) } else { (0.5 + 0.002 * (22.4 - x), { let mut h = only(SAND, 1.0); h[WATER] = 0.5; h }, 0) });
    let flow = || vec![source(&p, |x, _| x < 0.5, WATER, 4.3), outlet(&p)];
    let dig = move |p: &Params, s: &Shot| { let far = metres(column(p, s, 12.0, 1.5).h[SAND]); let deep = (0..s.c.len()).filter(|&i| { let (x, y) = spot(p, i as u32); let d = r(x, y); d > 0.6 && d < 1.6 }).map(|i| metres(s.c[i].h[SAND])).fold(9.0, f64::min); far - deep };
    ask(scene("pier-scour", p, cols, vec![feed(60, flow()), feed(240, flow()), feed(600, flow())], 4.8, Box::new(move |p, s, _, _| {
        let d: Vec<f64> = s[1..].iter().map(|s| dig(p, s)).collect(); let front = metres(column(p, &s[3], 6.15, 4.8).h[SAND]); let side = metres(column(p, &s[3], 7.0, 3.95).h[SAND]);
        (format!("deepest hole beside the pier {} m below the bed; sand left in front {front:.2} m, at the side {side:.2} m, of 1.00", show(&d, 2)), d[2] > 0.3 && front < side)
    })), "Erosion", "Scour round a bridge pier", "Real piers are undermined most at the front, to one or two pier widths, by water diving down their face. A single speed per column has no dive, so expect a hole at the sides, where the flow is squeezed.", "deepest hole, m", dig)
}

/// The same rubble and sand under a current.
fn armour() -> Experiment {
    let p = Params::new(192, 48, 0.1);
    let cols = build(&p, |x, _| if x > 18.7 { (0.8, only(WATER, 0.25), 0) } else { (0.5 + 0.03 * (19.2 - x), { let mut h = only(SAND, 0.15); h[RUBBLE] = 0.15; h[WATER] = 0.25; h }, 0) });
    let flow = || vec![source(&p, |x, _| x < 0.5, WATER, 2.4), outlet(&p)];
    ask(scene("gravel-and-sand", p, cols, vec![feed(60, flow()), feed(240, flow()), feed(900, flow())], 2.4, Box::new(|p, s, _, _| {
        let v = |j: usize, k: usize| volume(p, &s[j], k, |x, _| x < 18.0); let (a, b): (Vec<f64>, Vec<f64>) = ((0..4).map(|j| v(j, SAND)).collect(), (0..4).map(|j| v(j, RUBBLE)).collect());
        (format!("sand left {} m3; rubble left {} m3", show(&a, 2), show(&b, 2)), a[3] < 0.5 * a[0] && b[3] > 0.95 * b[0])
    })), "Erosion", "A stream sorts sand from gravel", "The stream takes the sand and leaves the coarse stuff, which then shields the bed. The engine only knows sand on top of rubble, not a mix, so it can show the order but not the shielding.", "sand left, m3", |p, s| volume(p, s, SAND, |x, _| x < 18.0))
}

// ---- ground water and strength ----

fn soaked_to(cols: &[Column], level: f64) -> Vec<Edit> {
    // Fill the gaps up to a level, with the tenth that clings, in sand and rubble.
    cols.iter().enumerate().filter_map(|(i, c)| { let loose = metres(c.h[SAND] + c.h[RUBBLE]); let f = ((level - metres(c.rock)) / loose.max(1e-6)).clamp(0.0, 1.0); (loose > 0.0 && f > 0.0).then(|| Edit { soak: units(0.4 * loose * (0.1 + 0.9 * f)), ..Edit::new(i as u32) }) }).collect()
}

/// A bank beside a full pond. The pond is emptied fast or slowly.
fn drawdown(name: &'static str, title: &'static str, seconds: f64) -> Experiment {
    let mut p = Params::new(128, 32, 0.1); p.wet[0] = 0.0; p.mats[SAND].seep = 1e-2;
    let cols = build(&p, |x, _| { let sand = (1.8 - 0.5 * (x - 5.0).max(0.0)).clamp(0.0, 1.8); let mut h = only(SAND, sand); h[WATER] = 1.5 - sand; (0.5, h, 0) });
    let first = soaked_to(&cols, 2.0); let rate = 1.5 * 128.0 * 32.0 * 0.01 / seconds;
    let drain = || vec![source(&p, |x, _| x > 12.0, WATER, -rate)];
    let toe = |p: &Params, s: &Shot| volume(p, s, SAND, |x, _| x > 8.6);
    ask(Scene { first, ..scene(name, p, cols, vec![wait(20), feed(seconds, drain()), wait(60)], 1.6, Box::new(move |p, s, _, _| {
        let v: Vec<f64> = s.iter().map(|s| toe(p, s)).collect(); let crest = metres(column(p, &s[3], 4.95, 1.6).h[SAND]);
        (format!("sand past the old toe {} m3 at the start, before, after emptying and at rest; the edge of the crest went from 1.80 to {crest:.2} m", show(&v, 2)), if seconds < 100.0 { v[3] > v[1] + 0.3 } else { v[3] < v[1] + 0.3 })
    })) }, "Ground", title, if seconds < 100.0 { "The sand is coarse and passes 1 cm/s. The pond held the bank up from outside. Emptied fast, the bank is still full of water inside and slides (rapid drawdown)." } else { "Emptied slowly, the bank drains with the pond and stands: 0.5 is under the 0.6 that dry sand can hold." }, "sand past the old toe, m3", toe)
}

/// A tower of damp sand as the tide comes in.
fn sandcastle() -> Experiment {
    let p = Params::new(128, 128, 0.1); let r = |x: f64, y: f64| (x - 6.4).hypot(y - 6.4);
    let cols = build(&p, |x, y| (0.5, only(SAND, if r(x, y) < 0.9 { 1.0 } else { 0.4 }), 0));
    let first = edit(&p, everywhere, Edit { soak: units(0.035), ..Edit::new(0) });
    let tide = |mm_s: f64| vec![edit(&p, |x, y| r(x, y) > 5.0, put(WATER, mm_s * 1e-3 / 120.0 * 1.92))];
    let high = |p: &Params, s: &Shot| metres(column(p, s, 6.4, 6.4).h[SAND]) - 0.4;
    ask(Scene { first, ..scene("sandcastle", p, cols, vec![wait(60), feed(300, tide(2.0)), wait(300)], 6.4, Box::new(move |p, s, _, _| {
        let h: Vec<f64> = s.iter().map(|s| high(p, s)).collect(); (format!("tower {} m high at the start, after a dry minute, at high tide and 5 minutes later", show(&h, 2)), h[1] > 0.57 && h[3] < 0.4)
    })) }, "Ground", "A sandcastle and the tide", "Damp sand sticks and the tower stands with upright walls. The tide soaks its foot, the stickiness goes, and it slumps.", "height of the tower, m", high)
}

/// Five loads on the same small plate.
fn plate_loads() -> Experiment {
    let p = Params::new(192, 48, 0.1); let mass = [500.0f32, 1000.0, 2000.0, 4000.0, 8000.0];
    let cols = build(&p, |_, _| (0.5, only(SAND, 1.5), 0));
    let sunk = |s: &Shot| s.things.iter().map(|t| 2.0 - t.height()).collect::<Vec<_>>();
    ask(Scene { things: (0..5).map(|i| Thing::new([2.0 + 3.8 * i as f32, 2.4], 2.0, [0.5, 0.5], mass[i])).collect(), ..scene("plate-loads", p, cols, vec![wait(0.5), wait(2), wait(6)], 2.4, Box::new(move |_, s, _, _| {
        let d = sunk(&s[3]); (format!("0.5, 1, 2, 4 and 8 t on a 0.5 m plate sink {} m; the textbook limit is about 2.1 t", show(&d, 3)), d[1] < 0.05 && d[4] > 0.15)
    })) }, "Ground", "How much can dry sand carry?", "Terzaghi and Meyerhof: a square plate on dry sand fails at 0.4 x weight x width x N, about 81 kPa or 2.1 t here (N = 26 for 31 degrees).", "deepest plate, m", move |_, s| sunk(s).into_iter().fold(0.0, f64::max))
}

/// Ground water rises under a small building.
fn rising_water() -> Experiment {
    let p = Params::new(96, 96, 0.1); let cols = build(&p, |_, _| (0.5, only(SAND, 1.0), 0));
    let up = || vec![edit(&p, everywhere, Edit { soak: 14, ..Edit::new(0) })];
    ask(Scene { things: vec![Thing::new([4.8, 4.8], 1.5, [1.2, 1.2], 2500.0)], ..scene("rising-water-table", p, cols, vec![feed(80, up()), feed(100, up()), feed(100, up())], 4.8, Box::new(|_, s, _, series| {
        let went = series.iter().find(|s| s.probe > 0.02).map(|s| (s.t * 14.0 * 120.0 * 1e-6 / 0.4 * 100.0).min(100.0));
        (format!("it stood until the gaps were {} full and ended {:.2} m down", went.map_or("never".into(), |w| format!("{w:.0}%")), 1.5 - s[3].things[0].height()), went.is_some_and(|w| w > 50.0) && s[3].things[0].height() < 1.4)
    })) }, "Ground", "Ground water rises under a building", "17 kPa is safe on dry sand. As the water table nears the surface the grains lose about half their weight against each other, so bearing strength halves; it should settle only late, if at all.", "settlement, m", |_, s| 1.5 - s.things[0].height())
}

/// A soaked slope in hard frost.
fn frozen_ground() -> Experiment {
    let mut p = Params::new(128, 32, 0.1); (p.air_c, p.wet[0]) = (-40.0, 0.0);
    let cols = build(&p, |x, _| (0.5 + 0.2 * (9.0 - x).max(0.0), only(SAND, 0.3), 0)); let first = edit(&p, everywhere, Edit { soak: units(0.1), ..Edit::new(0) });
    let tilt = |p: &Params, s: &Shot| volume(p, s, SAND, |x, _| x > 9.5);
    let rain = || vec![edit(&p, |x, _| x < 9.0, Edit { soak: 6, ..Edit::new(0) })];
    ask(Scene { first, ..scene("frozen-ground", p, cols, vec![wait(1200), feed(60, rain()), wait(60)], 1.6, Box::new(move |_, s, _, _| {
        let ice = s[1].q.iter().zip(&s[1].c).filter(|(q, c)| iced(c, q) > 0.0).count();
        (format!("after 20 minutes at -40 C, {ice} of 4096 columns hold ice, all of it water that had seeped out on top"), ice > 100)
    })) }, "Limits", "Does wet ground freeze?", "Wet sand at -40 C freezes from the top, about 2 cm in 20 minutes, and becomes as strong as weak concrete. The engine gives a temperature to open water and lava only.", "sand at the foot, m3", tilt)
}

/// A pit dug below the water table.
fn flooded_pit() -> Experiment {
    let p = Params::new(96, 96, 0.1); let pit = |x: f64, y: f64| (x - 4.8).abs() < 2.8 && (y - 4.8).abs() < 2.8;
    let cols = build(&p, |x, y| (0.5, only(SAND, if pit(x, y) { 0.4 } else { 1.4 }), 0)); let first = soaked_to(&cols, 1.4);
    let level = |p: &Params, s: &Shot| { let c = column(p, s, 4.85, 4.85); metres(c.rock + c.h[SAND] + c.h[WATER]) - 0.5 };
    ask(Scene { first, ..scene("pit-below-water", p, cols, vec![wait(10), wait(590), wait(1800)], 4.8, Box::new(move |p, s, _, _| {
        let l: Vec<f64> = s.iter().map(|s| level(p, s)).collect(); let floor: Vec<f64> = s.iter().map(|s| metres(column(p, s, 4.85, 4.85).h[SAND])).collect();
        (format!("water or floor in the pit at {} m, where the table was at 0.90; floor at {} m", show(&l, 2), show(&floor, 2)), l[3] > 0.7 && l[3] < 0.95)
    })) }, "Ground", "A pit dug below the water table", "Ground water seeps in until the pit is as full as the ground around. The soaked walls cannot stand upright and run in.", "level in the pit, m", level)
}

// ---- heat ----

/// Still ponds 5, 20 and 100 cm deep in hard frost.
fn pond_freezes() -> Experiment {
    let mut p = Params::new(48, 48, 0.1); (p.air_c, p.dt) = (-20.0, 0.1); let deep = [0.05, 0.2, 1.0]; let lane = |x: f64| ((x / 1.6) as usize).min(2);
    let cols = build(&p, |x, y| if x % 1.6 < 0.2 || !(0.2..4.6).contains(&y) { (2.0, [0.0; 6], 0) } else { (1.9 - deep[lane(x)], only(WATER, deep[lane(x)]), 0) });
    let thick = move |p: &Params, s: &Shot, n: usize| { let i = at(p, 0.9 + 1.6 * n as f64, 2.4); iced(&s.c[i], &s.q[i]) * metres(s.c[i].h[WATER]) * 1e3 };
    ask(scene("pond-freezes", p, cols, vec![wait(3600), wait(7200), wait(10800)], 2.4, Box::new(move |p, s, _, _| {
        let g: Vec<f64> = (0..3).map(|n| thick(p, &s[3], n)).collect(); let want = (2.0f64 * 2.2 * 20.0 * 21600.0 / (917.0 * 334_000.0)).sqrt() * 1e3;
        (format!("ice after 6 hours: {} mm in ponds of 50, 200 and 1000 mm; Stefan gives at most {want:.0} mm", show(&g, 0)), g.iter().all(|a| (a / want - 1.0).abs() < 0.3 || *a > 49.0))
    })), "Heat", "Ponds freeze over", "Stefan: ice thickens with the square root of time, because it insulates the water below. The engine gives a pond one temperature and lets the wind take heat at a steady rate, so its ice should grow in a straight line.", "ice on the 1 m pond, mm", move |p, s| thick(p, s, 2))
}

/// Lava 10, 30 and 100 cm deep in rock basins.
fn lava_cools() -> Experiment {
    let mut p = Params::new(48, 48, 0.1); p.dt = 0.1; let deep = [0.1, 0.3, 1.0]; let lane = |x: f64| ((x / 1.6) as usize).min(2);
    let cols = build(&p, |x, y| if x % 1.6 < 0.2 || !(0.2..4.6).contains(&y) { (2.0, [0.0; 6], 0) } else { (1.9 - deep[lane(x)], only(LAVA, deep[lane(x)]), 0) });
    let set = move |p: &Params, s: &Shot, n: usize| (deep[n] - metres(s.c[at(p, 0.9 + 1.6 * n as f64, 2.4)].h[LAVA])) * 1e3;
    ask(scene("lava-cools", p, cols, vec![wait(1800), wait(3600), wait(9000)], 2.4, Box::new(move |p, s, _, _| {
        let g: Vec<Vec<f64>> = (1..4).map(|j| (0..3).map(|n| set(p, &s[j], n)).collect()).collect(); let want: Vec<f64> = [0.5f64, 1.5, 4.0].iter().map(|t| 77.9 * t.sqrt()).collect();
        (format!("rock grown in 100, 300 and 1000 mm of lava: {} mm after 30 min, {} after 90, {} after 4 h; measured crusts are {} mm", show(&g[0], 0), show(&g[1], 0), show(&g[2], 0), show(&want, 0)), (g[2][2] / want[2] - 1.0).abs() < 0.3)
    })), "Heat", "Lava sets in basins of three depths", "Hon and others (1994) measured crusts on Hawaiian lava: 7.8 cm x sqrt(hours), whatever the depth below. The engine cools the whole depth as one, so thin lava should set in time and thick lava stay runny too long, then set too fast.", "rock grown in 1 m of lava, mm", move |p, s| set(p, s, 2))
}

/// Hot water beside cold water, both still.
fn hot_beside_cold() -> Experiment {
    let mut p = Params::new(128, 32, 0.1); p.air_c = 20.0; let cols = build(&p, |_, _| (0.5, only(WATER, 0.5), 0));
    let heat = |c: f64| (0.5 * 1000.0 * 4186.0 * c / 100.0) as i32;
    let mut first = edit(&p, |x, _| x < 6.4, Edit { warm: heat(60.0), ..Edit::new(0) }); first.extend(edit(&p, |x, _| x >= 6.4, Edit { warm: heat(10.0), ..Edit::new(0) }));
    let gap = |p: &Params, s: &Shot| { let c = |x: f64| { let i = at(p, x, 1.6); s.q[i][WARM] as f64 * 100.0 / (metres(s.c[i].h[WATER]) * 1000.0 * 4186.0) }; c(5.5) - c(7.3) };
    ask(Scene { first, ..scene("hot-beside-cold", p, cols, vec![wait(30), wait(270), wait(600)], 1.6, Box::new(move |p, s, _, _| {
        let g: Vec<f64> = s.iter().map(|s| gap(p, s)).collect(); (format!("difference across the middle {} C", show(&g, 1)), g[3] < 10.0)
    })) }, "Heat", "Hot water beside cold water", "Hot water is lighter: it slides over the cold and the two level out within a minute. Here density does not depend on heat and columns pass no heat to each other, so still water should stay split for ever.", "difference, C", gap)
}

/// A trickle down a slope in deep frost.
fn icing() -> Experiment {
    let mut p = Params::new(128, 64, 0.25); p.air_c = -60.0;
    let cols = build(&p, |x, y| (1.0 + 0.08 * (32.0 - x) + 0.15 * bumps(x * 2.0, y * 2.0) + 0.02 * (y - 8.0).powi(2), [0.0; 6], 0));
    let drip = || vec![source(&p, |x, y| x < 1.0 && (y - 8.0).abs() < 1.0, WATER, 0.01)];
    let ice = |p: &Params, s: &Shot| (0..s.c.len()).map(|i| iced(&s.c[i], &s.q[i]) * metres(s.c[i].h[WATER])).sum::<f64>() * (p.dx as f64).powi(2);
    ask(scene("icing", p, cols, vec![feed(300, drip()), feed(900, drip()), feed(2400, drip())], 8.0, Box::new(move |p, s, _, _| {
        let v: Vec<f64> = s[1..].iter().map(|s| ice(p, s)).collect(); let thick = (0..s[3].c.len()).filter(|&i| iced(&s[3].c[i], &s[3].q[i]) > 0.4).map(|i| metres(s[3].c[i].h[WATER])).fold(0.0, f64::max);
        (format!("ice on the slope {} m3 after 5, 20 and 60 minutes, locked ice up to {thick:.2} m thick; 36 m3 went in", show(&v, 1)), v[2] > 3.0 && thick > 0.05)
    })), "Snow and ice", "A trickle builds an ice sheet", "Water that freezes as it runs blocks its own path, turns aside and builds a spreading sheet of ice (an icing).", "ice, m3", ice)
}

/// Ice 15, 30 and 60 m thick on a slope.
fn glacier() -> Experiment {
    let mut p = Params::new(256, 48, 2.0); p.air_c = -10.0; let thick = [15.0, 30.0, 60.0]; let lane = |y: f64| ((y / 32.0) as usize).min(2);
    let cols = build(&p, |x, y| { let z = 5.0 + 0.3 * (400.0 - x).max(0.0); if y % 32.0 < 4.0 { (z + 90.0, [0.0; 6], 0) } else { (z, only(WATER, if x < 200.0 { thick[lane(y)] * (1.0 - ramp(x, 150.0, 200.0)) } else { 0.0 }), 0) } });
    let first = (0..cols.len()).filter(|&i| cols[i].h[WATER] > 0).map(|i| Edit { warm: full_ice(metres(cols[i].h[WATER])), ..Edit::new(i as u32) }).collect();
    let front = move |p: &Params, s: &Shot, n: usize| (0..s.c.len()).filter(|&i| s.c[i].h[WATER] > 500_000).map(|i| spot(p, i as u32)).filter(|&(_, y)| lane(y) == n).map(|(x, _)| x).fold(0.0, f64::max);
    ask(Scene { first, ..scene("glacier", p, cols, vec![wait(5), wait(15), wait(40)], 80.0, Box::new(move |p, s, _, series| {
        let f: Vec<f64> = (0..3).map(|n| front(p, &s[3], n) - front(p, &s[0], n)).collect(); let v = series.iter().map(|s| s.fastest).fold(0.0, f64::max);
        (format!("in a minute the fronts of 15, 30 and 60 m of ice moved {} m; fastest ice {v:.1} m/s", show(&f, 0)), f.iter().all(|a| *a < 1.0))
    })) }, "Limits", "Does ice creep like a glacier?", "Ice yields near 100 kPa, so on a slope of 0.3 it moves once it is 34 m thick. A real glacier then creeps metres a day. The engine's ice has water's thinness once it yields, so the 60 m sheet should rush off.", "front of the 60 m ice, m", move |p, s| front(p, s, 2))
}

// ---- rock ----

/// Towers 0.5, 2 and 8 m wide, all 20 m tall, of rock that can stand 16.
fn towers() -> Experiment {
    let p = Params::new(192, 64, 0.25); let mid = [6.0, 18.0, 36.0]; let half = [0.25, 1.0, 4.0]; let on = move |x: f64, y: f64| (0..3).find(|&i| (x - mid[i]).abs() < half[i] && (y - 8.0).abs() < half[i]);
    let cols = build(&p, |x, y| (if on(x, y).is_some() { 21.0 } else { 1.0 }, [0.0; 6], 2)); let high = move |p: &Params, s: &Shot, i: usize| metres(column(p, s, mid[i] + 0.01, 8.01).rock) - 1.0;
    ask(scene("towers", p, cols, vec![wait(2), wait(10), wait(30)], 8.0, Box::new(move |p, s, _, _| {
        let h: Vec<f64> = (0..3).map(|i| high(p, &s[3], i)).collect(); (format!("towers 0.5, 2 and 8 m wide end {} m tall", show(&h, 1)), h[0] + 1.0 < h[2])
    })), "Rock", "Thin and thick rock towers", "All overload at the foot, but a needle 40 times as tall as wide should also buckle and topple. The engine asks only how tall a face is, so width should not matter except from the edges inward.", "height of the thin tower, m", move |p, s| high(p, s, 0))
}

/// Rain on a gently sloping plate of soluble rock.
fn karst() -> Experiment {
    let mut p = Params::new(192, 192, 0.25); p.dissolve = [2e-3; 4];
    let cols = build(&p, |x, y| (if x > 47.75 { 0.0 } else { 3.0 + 0.03 * (48.0 - x) + 0.03 * grit(11, x, y) + 0.03 * bumps(x * 2.0, y * 2.0) }, [0.0; 6], 1));
    // Drained water leaves its dissolved rock behind, so the drain is a pit that is kept empty of rock too.
    let rain = || vec![edit(&p, |x, _| x < 47.0, put(WATER, 1e-6)), edit(&p, |x, _| x > 47.75, Edit { rock: -1_000_000, ..put(WATER, -5.0) })];
    let relief = |p: &Params, s: &Shot| { let mut a = 0.0; let mut n = 0.0; for x in [12.0, 24.0, 36.0] { let z: Vec<f64> = (4..188).map(|y| metres(s.c[at(p, x, (y as f64 + 0.5) * 0.25)].rock)).collect(); let m = z.iter().sum::<f64>() / z.len() as f64; a += z.iter().map(|z| (z - m).powi(2)).sum::<f64>(); n += z.len() as f64; } (a / n).sqrt() * 1e3 };
    ask(scene("karst", p, cols, vec![feed(300, rain()), feed(900, rain()), feed(1200, rain())], 24.0, Box::new(move |p, s, _, _| {
        let r: Vec<f64> = s.iter().map(|s| relief(p, s)).collect(); let gone = (0..s[0].c.len()).map(|i| metres(s[0].c[i].rock - s[3].c[i].rock)).sum::<f64>() / s[0].c.len() as f64 * 1e3;
        (format!("{gone:.0} mm of rock dissolved on average; relief across the slope {} mm", show(&r, 0)), r[3] > 1.5 * r[0])
    })), "Rock", "Rain dissolves channels into soluble rock", "Where water gathers it dissolves more, and deeper hollows gather more water: grooves should grow out of random roughness. Rock dissolves far faster here than limestone does.", "relief across the slope, mm", relief)
}

/// Twenty cycles of frost and thaw on a wet cliff that can just stand.
fn frost_cycles() -> Experiment {
    let p = Params::new(64, 32, 0.1); let cols = build(&p, |x, _| (if x < 3.2 { 1.9 } else { 0.5 }, only(WATER, 0.02), 3));
    let stages = std::iter::once(Stage { air: Some(-20_000.0), quiet: true, ..wait(1) }).chain((0..40).map(|i| Stage { air: Some(if i % 2 == 0 { 20.0 * 200.0 } else { -20.0 * 200.0 }), quiet: i != 9 && i != 39, ..wait(15) })).collect();
    ask(scene("frost-cycles", p, cols, stages, 1.6, Box::new(|p, s, l, _| {
        (format!("rubble after 20 cycles: {:.4} m3; {} units of rock cracked", volume(p, &s[2], RUBBLE, everywhere), l.cracked), l.cracked > 0)
    })), "Limits", "Frost and thaw on a wet cliff", "Freezing water swells by 9% and splits rock; a cliff at its limit should shed rubble cycle by cycle. The engine has no damage in rock, so nothing should happen.", "rubble, m3", |p, s| volume(p, s, RUBBLE, everywhere))
}

// ---- solid things ----

/// The same 2 t block falls into dry sand at 2, 5, 10 and 20 m/s.
fn impacts() -> Experiment {
    let p = Params::new(256, 80, 0.1); let v = [2.0f32, 5.0, 10.0, 20.0];
    let cols = build(&p, |_, _| (0.5, only(SAND, 2.0), 0));
    let depth = |s: &Shot| s.things.iter().map(|t| 2.5 - t.height()).collect::<Vec<_>>();
    ask(Scene { things: (0..4).map(|i| Thing { speed: [0.0, 0.0, -v[i]], ..Thing::new([3.2 + 6.4 * i as f32, 4.0], 2.5, [1.0, 1.0], 2000.0) }).collect(), ..scene("impacts", p, cols, vec![wait(0.1), wait(0.4), wait(4)], 4.0, Box::new(move |_, s, _, _| {
        let d: Vec<Vec<f64>> = (1..4).map(|j| depth(&s[j])).collect(); (format!("depth {} m after 0.1 s and {} m at rest", show(&d[0], 2), show(&d[2], 2)), d[2][3] > d[2][2] && d[2][2] > d[2][1] && d[2][3] > 0.3)
    })) }, "Solid things", "Blocks fall into sand", "Depth grows with speed, roughly as its 2/3 power, with a raised rim. The faster ones carry up to 400 kJ.", "deepest block, m", move |_, s| depth(s).into_iter().fold(-9.0, f64::max))
}

/// Crates of six weights set down gently on half a metre of loose snow.
fn on_snow() -> Experiment {
    let mut p = Params::new(192, 64, 0.1); p.air_c = -5.0; let mass = [20.0f32, 50.0, 100.0, 150.0, 300.0, 600.0]; let cols = build(&p, |_, _| (0.5, only(SNOW, 0.5), 0));
    let high = |s: &Shot| s.things.iter().map(|t| t.height() - 0.5).fold(-99.0, f64::max);
    ask(Scene { things: (0..6).map(|i| Thing::new([1.6 + 3.2 * i as f32, 3.2], 1.0, [0.5, 0.5], mass[i])).collect(), ..scene("crates-on-snow", p, cols, vec![wait(0.5), wait(1.5), wait(8)], 3.2, Box::new(|_, s, _, series| {
        let z: Vec<f64> = s[3].things.iter().map(|t| t.height() - 0.5).collect(); let most = series.iter().map(|s| s.probe).fold(0.0, f64::max); let low = z.iter().fold(9.0f64, |a, &b| a.min(b));
        (format!("undersides end {} m above the rock; one was seen {most:.2} m up, though all were set down at 0.50", show(&z, 2)), most < 0.55 && low > -0.02)
    })) }, "Solid things", "Crates set down on loose snow", "Each sinks until the snow can bear it, or to the rock, and stays there. None can rise above where it was put, or go into the rock.", "highest underside, m", move |_, s| high(s))
}

/// Blocks with grip 0.3 on rock of six slopes.
fn steep_rock() -> Experiment {
    let p = Params::new(128, 192, 0.1); let slope = [0.2, 0.4, 0.55, 0.65, 0.8, 1.2]; let lane = |y: f64| ((y / 3.2) as usize).min(5);
    let cols = build(&p, |x, y| (0.5 + slope[lane(y)] * (12.8 - x), [0.0; 6], 0));
    let far = |s: &Shot| s.things.iter().map(|t| t.at[0] as f64 - 2.0).collect::<Vec<_>>();
    ask(Scene { things: (0..6).map(|i| Thing { grip: 0.3, ..Thing::new([2.0, 1.6 + 3.2 * i as f32], 0.5 + slope[i] * 11.05, [0.5, 0.5], 100.0) }).collect(), ..scene("blocks-on-steep-rock", p, cols, vec![wait(0.5), wait(0.5), wait(1)], 11.2, Box::new(move |_, s, _, _| {
        let d = far(&s[2]); (format!("on slopes of {} the blocks went {} m in one second", show(&slope, 2), show(&d, 2)), d[0] < 0.01 && d[1..].windows(2).all(|w| w[1] > w[0]))
    })) }, "Solid things", "Blocks on ever steeper rock", "With grip 0.3 a block stays at 0.2 and slides on everything steeper, faster the steeper it is.", "distance on slope 0.8, m", move |_, s| far(s)[4])
}

/// One crate pushed to and fro over damp sand, mud and snow.
fn trodden_path() -> Experiment {
    let mut p = Params::new(128, 96, 0.1); p.air_c = -5.0; let kinds = [SAND, MUD, SNOW]; let lane = |y: f64| ((y / 3.2) as usize).min(2);
    let cols = build(&p, |_, y| (0.5, only(kinds[lane(y)], 0.4), 0)); let first = edit(&p, |_, y| y < 3.2, Edit { soak: units(0.03), ..Edit::new(0) });
    let stages = std::iter::once(wait(1)).chain((0..12).map(|i| Stage { push: Some([if i % 2 == 0 { 400.0 } else { -400.0 }, 0.0, 0.0]), quiet: i != 1 && i != 11, ..wait(3) })).collect();
    let rut = move |p: &Params, s: &Shot| (0..3).map(|n| { let y = 1.6 + 3.2 * n as f64; let v: Vec<f64> = (50..90).map(|x| metres(column(p, s, x as f64 * 0.1 + 0.05, y).h[kinds[n]])).collect(); 0.4 - v.iter().sum::<f64>() / 40.0 }).collect::<Vec<_>>();
    ask(Scene { first, things: (0..3).map(|i| Thing::new([6.0, 1.6 + 3.2 * i as f32], 0.9, [0.4, 0.4], 40.0)).collect(), ..scene("trodden-path", p, cols, stages, 8.0, Box::new(move |p, s, _, _| {
        let (a, b) = (rut(p, &s[2]), rut(p, &s[3])); (format!("ruts in damp sand, mud and snow: {} m after one round trip, {} m after six", show(&a, 3), show(&b, 3)), b[2] > a[2] && b[2] > 0.05)
    })) }, "Solid things", "The same path trodden again and again", "Snow and mud pack down: each pass deepens the rut less than the last. The engine moves matter aside but cannot pack it.", "rut in the snow, m", move |p, s| rut(p, s)[2])
}

// ---- things that must stay as they are ----

/// Five quiet layers for twenty minutes.
fn quiet_layers() -> Experiment {
    let mut p = Params::new(64, 64, 0.1); p.air_c = 0.0; let cols = build(&p, |x, y| { let rock = 1.0 + 0.1 * bumps(x, y); (rock, [0.2, 0.2, 0.2, 0.0, 2.0 - rock - 0.6, 0.3], 0) });
    let first = edit(&p, everywhere, Edit { soak: units(0.16), ..Edit::new(0) });
    let drift = { let start = cols.clone(); move |s: &Shot| s.c.iter().zip(&start).map(|(a, b)| (0..LAYERS).map(|k| (a.h[k] - b.h[k]).abs()).max().unwrap()).max().unwrap() as f64 }; let again = drift.clone();
    ask(Scene { first, ..scene("quiet-layers", p, cols, vec![wait(60), wait(300), wait(840)], 3.2, Box::new(move |_, s, _, _| {
        let d: Vec<f64> = s.iter().map(&drift).collect(); (format!("largest change in any layer {} um; {} tiles awake at the end", show(&d, 0), s[3].awake), d[3] < 1000.0 && s[3].awake == 0)
    })) }, "Stability", "Five quiet layers for 20 minutes", "Rubble, sand, mud, still water and snow at 0 C lie over a rough bed with a level surface. Nothing drives them, so nothing may move.", "largest change, um", move |_, s| again(s))
}

/// A heap on a rise in the middle of a flood.
fn island_in_flood() -> Experiment {
    let p = Params::new(192, 128, 0.25); let r = |x: f64, y: f64| (x - 24.0).hypot(y - 16.0);
    let heap = move |x: f64, y: f64| (1.5 - 0.5 * r(x, y)).max(0.0);
    let cols = build(&p, |x, y| (1.0 + 0.01 * (48.0 - x) + 2.5 * (1.0 - ramp(r(x, y), 5.0, 9.0)), only(SAND, heap(x, y)), 0)); let start = cols.clone();
    let flood = || vec![source(&p, |x, _| x < 1.0, WATER, 30.0), outlet(&p)];
    let moved = move |p: &Params, s: &Shot| (0..s.c.len()).filter(|&i| { let (x, y) = spot(p, i as u32); r(x, y) < 5.0 }).map(|i| (s.c[i].h[SAND] - start[i].h[SAND]).abs()).max().unwrap() as f64; let again = moved.clone();
    ask(scene("heap-in-a-flood", p, cols, vec![feed(20, flood()), feed(100, flood()), feed(180, flood())], 16.0, Box::new(move |p, s, _, _| {
        let deep = metres(column(p, &s[3], 24.0, 4.0).h[WATER]); (format!("the flood ran {deep:.2} m deep past the rise; the largest change in the heap was {:.0} um", moved(p, &s[3])), deep > 0.3 && moved(p, &s[3]) == 0.0)
    })), "Stability", "A dry heap while a flood goes by", "The water never touches the heap, so not one grain may move, however busy the world around it.", "largest change, um", move |p, s| again(p, s))
}

pub fn list() -> Vec<Experiment> {
    vec![column_collapse(), gravity("collapse-moon", "The same column on the Moon", 1.62), gravity("collapse-earth", "The same column on Earth", 9.81), gravity("collapse-heavy", "The same column at 2.5 g", 24.8), turned_ridges(), pile_on_a_table(), slot(), shaken_heap(), chute_race(), wrong_order(),
        hydraulic_jump(), seiche("seiche-earth", "Water rocks in a basin", 9.81, 60.0), seiche("seiche-moon", "The same basin on the Moon", 1.62, 150.0), short_waves(), dam_heights(), pillar_wake(), syrup(), oil_under_water(), infiltration(),
        bedforms(), meander(), pier_scour(), armour(), drawdown("drawdown-fast", "A pond emptied in 10 seconds", 10.0), drawdown("drawdown-slow", "The same pond emptied in 40 minutes", 2400.0), sandcastle(), plate_loads(), rising_water(), frozen_ground(), flooded_pit(),
        pond_freezes(), lava_cools(), hot_beside_cold(), icing(), glacier(), towers(), karst(), frost_cycles(), impacts(), on_snow(), steep_rock(), trodden_path(), quiet_layers(), island_in_flood()]
}

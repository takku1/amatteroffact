//! Larger places where several mechanisms run at once, and disturbances that come again and again.

use super::*;

/// A stream falls over a rock ledge on to sand.
fn waterfall() -> Experiment {
    let p = Params::new(224, 96, 0.25);
    let cols = build(&p, |x, y| { let rock = if x < 20.0 { 5.0 + 0.02 * (20.0 - x) + 0.05 * (y - 12.0).powi(2).min(20.0) } else { 0.5 + 0.01 * (56.0 - x) + 0.03 * (y - 12.0).powi(2) }; if x > 55.0 { (rock + 2.0, [0.0; 6], 0) } else { (rock, only(SAND, if x > 20.0 { 2.0 } else { 0.0 }), 0) } });
    let flow = || vec![source(&p, |x, y| x < 1.0 && (y - 12.0).abs() < 1.5, WATER, 1.5), outlet(&p)];
    let pool = |p: &Params, s: &Shot| 2.0 - (81..100).map(|i| metres(column(p, s, i as f64 * 0.25, 12.1).h[SAND])).fold(9.0, f64::min);
    ask(scene("waterfall", p, cols, vec![feed(30, flow()), feed(270, flow()), feed(600, flow())], 12.0, Box::new(move |p, s, l, _| {
        let d: Vec<f64> = s[1..].iter().map(|s| pool(p, s)).collect(); let back = (0..s[0].c.len()).map(|i| (s[0].c[i].rock - s[3].c[i].rock).abs()).max().unwrap();
        (format!("the pool at its foot is {} m deep; the ledge changed by {back} um and {} units cracked", show(&d, 2), l.cracked), d[2] > 0.3 && back > 1000)
    })), "Erosion", "A waterfall over a rock ledge", "The fall digs a pool and undercuts the ledge, which breaks and steps back. Water here wears only sand, and a column has no undercut, so expect a pool but no retreat.", "depth of the pool, m", pool)
}

/// Rain on a smooth slope of soaked sand.
fn rills() -> Experiment {
    let p = Params::new(256, 192, 0.25);
    let cols = build(&p, |x, y| if x > 63.0 { (2.0 + 0.2 * (64.0 - x), [0.0; 6], 0) } else { (1.0 + 0.2 * (64.0 - x), only(SAND, 1.0 + 0.02 * grit(5, x, y)), 0) }); let first = edit(&p, |x, _| x < 63.0, Edit { soak: units(0.4), ..Edit::new(0) });
    let rain = || vec![edit(&p, |x, _| x < 62.0, put(WATER, 2e-6)), outlet(&p)];
    let relief = |p: &Params, s: &Shot| { let mut a = 0.0; for x in [32.0, 44.0, 56.0] { let z: Vec<f64> = (0..192).map(|y| metres(column(p, s, x, y as f64 * 0.25 + 0.1).h[SAND])).collect(); let m = z.iter().sum::<f64>() / 192.0; a += z.iter().map(|z| (z - m).powi(2)).sum::<f64>() / 576.0; } a.sqrt() * 1e3 };
    ask(Scene { first, ..scene("rills", p, cols, vec![feed(120, rain()), feed(480, rain()), feed(1200, rain())], 24.0, Box::new(move |p, s, _, _| {
        let r: Vec<f64> = s.iter().map(|s| relief(p, s)).collect(); let silt = s[3].q.iter().map(|q| metres(q[SILT])).sum::<f64>() * 0.0625;
        (format!("relief across the slope {} mm at 0, 2, 10 and 30 minutes; {silt:.2} m3 of sand was on the move at the end", show(&r, 0)), r[3] > 3.0 * r[0])
    })) }, "Erosion", "Rain cuts rills into a smooth slope", "A sheet of water on sand is unstable: the smallest hollow gathers flow and cuts deeper. Evenly spaced rills should appear from nothing but 2 cm of random roughness.", "relief across the slope, mm", relief)
}

/// Thirty waves, one every ten seconds, on a plain beach.
fn many_waves() -> Experiment {
    let p = Params::new(192, 64, 0.25);
    let cols = build(&p, |x, _| { let sand = 0.3 + 0.12 * (x - 12.0).max(0.0); let mut h = only(SAND, sand); h[WATER] = 2.5 - sand; (0.5, h, 0) });
    let start = cols.clone(); let mut stages = vec![];
    for i in 0..30 { stages.push(Stage { quiet: true, ..feed(1, vec![source(&p, |x, _| x < 3.0, WATER, 24.0)]) }); stages.push(Stage { quiet: true, ..feed(4, vec![source(&p, |x, _| x < 3.0, WATER, -6.0)]) }); stages.push(Stage { quiet: ![0, 9, 29].contains(&i), ..wait(5) }); }
    let work = |a: &[Column], b: &[Column]| a.iter().zip(b).map(|(a, b)| metres((a.h[SAND] - b.h[SAND]).abs())).sum::<f64>() / 2.0 * 0.0625;
    ask(scene("thirty-waves", p, cols, stages, 8.0, Box::new(move |_, s, _, _| {
        let w = [work(&s[1].c, &s[0].c), work(&s[2].c, &s[1].c) / 9.0, work(&s[3].c, &s[2].c) / 20.0]; (format!("sand moved for good by each wave: {} m3 in the first, 2nd to 10th, and 11th to 30th", show(&w, 2)), w[2] < 0.6 * w[1])
    })), "Erosion", "Thirty waves shape a beach", "Each wave moves sand; the beach should near a profile that the waves no longer change. This plain model may keep moving sand one way instead.", "sand moved so far, m3", move |_, s| work(&s.c, &start))
}

/// A river that floods every minute, building into a lake.
fn delta() -> Experiment {
    let p = Params::new(256, 192, 0.25);
    let cols = build(&p, |x, y| { let d = (y - 24.0).abs(); let land = 1.0 - ramp(x, 24.0, 30.0); let bed = 1.0 + 2.6 * land + 0.02 * (24.0 - x).max(0.0); let sand = land * (0.8 + 0.6 * ramp(d, 2.0, 4.0)); let mut h = only(SAND, sand); if x > 24.0 { h[WATER] = 3.5 - bed - sand; } (if x > 62.0 { 3.5 } else { bed }, if x > 62.0 { [0.0; 6] } else { h }, 0) });
    let on = |q: f64, sand: f64| { let mut l = vec![source(&p, |x, y| x < 1.0 && (y - 24.0).abs() < 1.5, WATER, q), outlet(&p)]; l.push(source(&p, |x, y| (2.0..22.0).contains(&x) && (y - 24.0).abs() < 1.5, SAND, sand)); l };
    let stages = (0..10).flat_map(|i| [Stage { quiet: true, ..feed(20, on(6.0, 0.15)) }, Stage { quiet: ![0, 3, 9].contains(&i), ..feed(40, on(0.5, 0.02)) }]).collect();
    let built = |p: &Params, s: &Shot| volume(p, s, SAND, |x, _| x > 30.0);
    ask(scene("delta", p, cols, stages, 24.0, Box::new(move |p, s, _, _| {
        let v: Vec<f64> = s.iter().map(|s| built(p, s)).collect(); let land = (0..s[3].c.len()).filter(|&i| spot(p, i as u32).0 > 30.0 && spot(p, i as u32).0 < 62.0 && s[3].c[i].h[WATER] < 50_000).count() as f64 * 0.0625;
        (format!("sand in the lake after 0, 1, 4 and 10 floods: {} m3; {land:.0} m2 of new land", show(&v, 1)), v[3] > v[2] && v[2] > v[1] && v[3] > 10.0)
    })), "Erosion", "Ten floods build a delta", "Each flood carries sand into still water and drops it. The bar should grow, split the flow and send it to new places.", "sand in the lake, m3", built)
}

/// Waves against a bluff of damp sand.
fn bluff_and_waves() -> Experiment {
    let p = Params::new(160, 96, 0.1); let edge = |y: f64| 9.0 + 0.4 * (y * 1.3).sin();
    let cols = build(&p, |x, y| { let sand = if x > edge(y) { 1.5 } else { 0.25 }; let mut h = only(SAND, sand); h[WATER] = 0.7 - sand; (0.5, h, 0) });
    let mut first = edit(&p, |x, y| x > edge(y), Edit { soak: units(0.08), ..Edit::new(0) }); first.extend(edit(&p, |x, y| x <= edge(y), Edit { soak: units(0.1), ..Edit::new(0) }));
    let mut stages = vec![Stage { quiet: true, ..wait(20) }]; for i in 0..24 { stages.push(Stage { quiet: true, ..feed(0.5, vec![source(&p, |x, _| x < 1.0, WATER, 5.0)]) }); stages.push(Stage { quiet: true, ..feed(1.5, vec![source(&p, |x, _| x < 1.0, WATER, -5.0 / 3.0)]) }); stages.push(Stage { quiet: ![2, 11, 23].contains(&i), ..wait(3) }); }
    let left = |p: &Params, s: &Shot| (0..s.c.len()).filter(|&i| s.c[i].h[SAND] > 1_300_000).count() as f64 * (p.dx as f64).powi(2);
    ask(Scene { first, ..scene("bluff-and-waves", p, cols, stages, 4.8, Box::new(move |p, s, _, _| {
        let a: Vec<f64> = s.iter().map(|s| left(p, s)).collect(); (format!("top of the bluff {} m2 at the start and after 3, 12 and 24 waves", show(&a, 1)), a[3] < a[1] && a[1] < a[0] + 0.1 && a[3] < 0.9 * a[0])
    })) }, "Cascades", "Waves eat a bluff of damp sand", "Damp sand stands upright. Waves soak and carry off its foot, a slab falls, the waves clear it, and the bluff steps back again and again.", "top of the bluff, m2", left)
}

/// Lava in five pulses, each setting before the next. It sheds heat 40 times faster than real.
fn lava_shield() -> Experiment {
    let mut p = Params::new(160, 160, 0.25); p.mats[LAVA].b = 24.0; let cols = build(&p, |x, y| (1.0 + 0.1 * bumps(x, y), [0.0; 6], 0)); let r = |x: f64, y: f64| (x - 20.0).hypot(y - 20.0);
    let stages = (0..5).flat_map(|i| [Stage { quiet: true, ..feed(20, vec![source(&p, |x, y| r(x, y) < 1.0, LAVA, 2.0)]) }, Stage { quiet: ![0, 2, 4].contains(&i), ..wait(100) }]).collect();
    let high = move |p: &Params, s: &Shot| (0..s.c.len()).filter(|&i| { let (x, y) = spot(p, i as u32); r(x, y) < 12.0 }).map(|i| top(&s.c[i])).fold(0.0, f64::max) - 1.0;
    ask(scene("lava-shield", p, cols, stages, 20.0, Box::new(move |p, s, l, _| {
        let h: Vec<f64> = s[1..].iter().map(|s| high(p, s)).collect(); (format!("the shield is {} m high after 1, 3 and 5 flows; {:.0} of 200 m3 has set", show(&h, 2), l.frozen as f64 * 1e-5 * 0.0625), h[2] > 1.5 * h[0] && l.frozen > 0)
    })), "Heat", "Five lava flows build a shield", "Each flow sets and steers the next one into the gaps, so a broad, lumpy shield grows in lobes.", "height, m", high)
}

/// Lava breaks out on a snowy volcano above sand and a lake.
fn volcano() -> Experiment {
    let mut p = Params::new(384, 384, 0.5); p.air_c = -2.0; let r = |x: f64, y: f64| (x - 96.0).hypot(y - 96.0);
    let ground = move |x: f64, y: f64| { let r = r(x, y); let a = (y - 96.0).atan2(x - 96.0); 4.0 + 42.0 * (-(r / 38.0).powi(2)).exp() * (1.0 + 0.1 * (a * 7.0).sin() * ramp(r, 5.0, 30.0)) + 0.8 * bumps(x * 0.4, y * 0.4) - 3.0 * ramp(x, 150.0, 180.0) };
    let cols = build(&p, |x, y| { let z = ground(x, y); let mut h = [0.0; LAYERS]; h[SNOW] = 1.5 * ramp(z, 20.0, 28.0); h[SAND] = 1.0 * ramp(r(x, y), 45.0, 55.0); h[WATER] = 4.2 - z - h[SAND]; (z, h, 0) });
    let vent = || vec![source(&p, |x, y| (x - 99.0).hypot(y - 96.0) < 2.0, LAVA, 40.0)];
    ask(scene("volcano", p, cols, vec![feed(30, vent()), feed(90, vent()), feed(180, vent())], 96.0, Box::new(|p, s, l, _| {
        let v = |j: usize, k: usize| volume(p, &s[j], k, everywhere); let far = reach(p, &s[3], LAVA, 96.0, 96.0, everywhere);
        (format!("lava reached {far:.0} m; snow went from {:.0} to {:.0} m3; {:.0} m3 of water boiled away", v(0, SNOW), v(3, SNOW), l.steam as f64 * 1e-4 * 0.25), v(3, SNOW) < 0.95 * v(0, SNOW) && far > 40.0)
    })), "Cascades", "A snowy volcano erupts", "Lava melts the snow it crosses; the meltwater runs ahead, picks up sand and reaches the lake before the lava (a lahar).", "snow, m3", |p, s| volume(p, s, SNOW, everywhere))
}

/// A storm over a steep valley with a river, loose slopes and snow above.
fn valley() -> Experiment {
    let p = Params::new(512, 256, 0.5); let mid = |x: f64| 64.0 + 8.0 * (x * 0.04).sin();
    let cols = build(&p, |x, y| { let d = (y - mid(x)).abs(); let floor = 4.0 + 0.03 * (256.0 - x); let side = 0.52 * (d - 7.0).max(0.0) * (1.0 + 0.12 * (x * 0.09).sin() * (d * 0.05).min(1.0)); let z = floor + side.min(28.0) + 0.3 * bumps(x * 0.5, y * 0.5);
        let mut h = [0.0; LAYERS]; h[SAND] = if d < 7.0 { 0.5 } else { 1.2 * (1.0 - ramp(side, 18.0, 24.0)) }; h[SNOW] = 0.8 * ramp(side, 22.0, 27.0); (z, h, 0) });
    let storm = |mm: f64| vec![edit(&p, |x, y| (90.0..150.0).contains(&x) && (y - mid(x)).abs() > 7.0, put(WATER, mm * 1e-6)), source(&p, |x, y| x < 1.0 && (y - mid(0.0)).abs() < 3.0, WATER, 12.0), outlet(&p)];
    let held = |p: &Params, s: &Shot| volume(p, s, WATER, |x, _| x < 120.0);
    let first = edit(&p, everywhere, Edit { bond: bonded(254), ..Edit::new(0) });
    ask(Scene { first, ..scene("valley-storm", p, cols, vec![feed(60, storm(8.0)), feed(240, storm(8.0)), feed(300, storm(0.0)[1..].to_vec()), feed(300, storm(0.0)[1..].to_vec())], 64.0, Box::new(move |p, s, _, _| {
        let w: Vec<f64> = s.iter().map(|s| held(p, s)).collect(); let floor = |s: &Shot| volume(p, s, SAND, |x, y| (y - mid(x)).abs() < 7.0 && (80.0..160.0).contains(&x)); let f: Vec<f64> = s.iter().map(floor).collect();
        (format!("sand on the valley floor under the storm {} m3; water held above it {} m3 at 0, 1, 5, 10 and 15 minutes", show(&f, 0), show(&w, 0)), f[2] > 1.5 * f[0] && w[2] > 3.0 * w[1].min(w[4]))
    })) }, "Cascades", "A storm in a steep valley", "Rain soaks the slopes, they slide and block the river, a lake rises behind the slide, spills over and cuts through.", "water above the slide, m3", held)
}

/// A lake 1 km across, 60 m deep, breaks through a ridge of sand on to a plain.
fn megaflood() -> Experiment {
    let p = Params::new(1024, 512, 2.0);
    let cols = build(&p, |x, y| { let plain = 20.0 + 0.004 * (2048.0 - x) + 3.0 * bumps(x * 0.012, y * 0.012); let gap = 45.0 * (1.0 - ramp((y - 512.0).abs(), 30.0, 90.0)); let ridge = (70.0 - gap - 0.4 * (x - 700.0).abs()).max(0.0);
        let sand = 6.0 + ridge; let mut h = only(SAND, sand); h[WATER] = if x < 700.0 { 80.0 - plain - sand } else { 0.0 }; (if x < 8.0 || x > 2040.0 { 120.0 } else { plain }, if x < 8.0 || x > 2040.0 { [0.0; 6] } else { h }, 0) });
    ask(scene("megaflood", p, cols, vec![wait(60), wait(180), wait(360)], 512.0, Box::new(|p, s, _, series| {
        let past: Vec<f64> = s.iter().map(|s| volume(p, s, WATER, |x, _| x > 800.0) / 1e6).collect(); let v = series.iter().map(|s| s.fastest).fold(0.0, f64::max); let cut = metres(column(p, &s[3], 700.0, 512.0).h[SAND]);
        (format!("{} million m3 of water past the ridge; fastest flow {v:.0} m/s; sand left in the gap {cut:.0} of 31 m", show(&past, 1)), past[3] > 5.0 && cut < 25.0)
    })), "Large scale", "A great lake bursts on to a plain", "Two square kilometres in 2 m cells. The gap deepens and widens as the flood runs through it, as in the Channeled Scablands, and the plain is scoured in a fan.", "water past the ridge, million m3", |p, s| volume(p, s, WATER, |x, _| x > 800.0) / 1e6)
}

/// A desk-sized model of the bursting dam: a tenth the size, with times to match.
fn small_dam() -> Experiment {
    let mut s = super::first::dam_bursts("dam-bursts-model", 0.1);
    s.judge = Box::new(|p, s, _, _| { let lake = |s: &Shot| volume(p, s, WATER, |x, _| x < 3.0) * 1e3; let crest = |s: &Shot| metres(column(p, s, 3.0, 2.0).h[SAND]) / 0.290; let v: Vec<f64> = s.iter().map(lake).collect();
        (format!("the lake held {} m3 when scaled up; {:.0}% of the bar still stands", show(&v, 0), crest(&s[3]) * 100.0), v[3] < 0.7 * v.iter().fold(0.0, |a: f64, &b| a.max(b))) });
    ask(s, "Cascades", "The same dam at a tenth of the size", "Water alone scales exactly (Froude). Sand does not: the shear that lifts a grain and the stickiness of damp sand stay the same, so the small bar should be much harder to break.", "water behind the bar, m3", |p, s| volume(p, s, WATER, |x, _| x < 3.0))
}

pub fn list() -> Vec<Experiment> { vec![small_dam(), waterfall(), rills(), many_waves(), delta(), bluff_and_waves(), lava_shield(), volcano(), valley(), megaflood()] }

//! The first eighteen: everyday interactions of the materials.

use super::*;

/// A cloudburst on bare hills with sandy hollows. Water finds its own streams and lakes.
pub fn rain_on_hills() -> Scene {
    let p = Params::new(256, 256, 0.25);
    let cols = build(&p, |x, y| { let r = 5.0 + 3.0 * bumps(x * 0.6, y * 0.6); (r, only(SAND, 0.4 - 0.25 * (r - 3.0)), 0) });
    let rain = || vec![edit(&p, everywhere, put(WATER, 1e-6))];
    Scene { name: "rain-on-hills", cols, first: vec![], things: vec![], stages: vec![feed(60, rain()), feed(300, rain()), wait(240)], row: 32.0, judge: Box::new(|_, s, _, _| {
        let l = &s[3]; let deep = l.c.iter().map(|c| metres(c.h[WATER])).fold(0.0, f64::max); let dry = l.c.iter().filter(|c| c.h[WATER] < 5000).count() as f64 / l.c.len() as f64;
        (format!("43 mm of rain gathered in lakes up to {deep:.2} m deep; {:.0}% of the land holds under 5 mm", dry * 100.0), deep > 0.3 && dry > 0.3)
    }), p }
}

/// A spring runs down a sandy valley into a lake.
pub fn river_cuts_sand() -> Scene {
    let p = Params::new(256, 160, 0.25);
    let mid = |x: f64| 20.0 + 4.0 * (x * 0.16).sin();
    let cols = build(&p, |x, y| {
        let bed = if x > 62.5 { 3.0 } else { 1.0 + 4.0 * (1.0 - ramp(x, 0.0, 52.0)) }; let d = (y - mid(x)).abs();
        let sand = if x > 62.5 { 0.0 } else { 1.3 * (1.0 - ramp(x, 42.0, 50.0)) + 0.1 * bumps(x * 2.0, y * 2.0) - 0.4 * (1.0 - ramp(d, 0.5, 3.0)) };
        let sand = sand.max(0.0); let mut h = only(SAND, sand); h[WATER] = if x > 42.0 { 3.0 - bed - sand } else { 0.0 };
        (bed + 0.25 * ramp(d, 6.0, 18.0) * (1.0 - ramp(x, 50.0, 60.0)) * 8.0, h, 0)
    });
    let flow = || vec![source(&p, |x, y| x < 1.0 && (y - mid(0.0)).abs() < 1.5, WATER, 1.5), outlet(&p)];
    Scene { name: "river-cuts-sand", cols, first: vec![], things: vec![], stages: vec![feed(120, flow()), feed(1080, flow())], row: 20.0, judge: Box::new(|p, s, _, _| {
        let up = |s: &Shot| volume(p, s, SAND, |x, _| x < 42.0); let lake = |s: &Shot| volume(p, s, SAND, |x, _| x >= 42.0);
        let (cut, grown) = (up(&s[0]) - up(&s[2]), lake(&s[2]) - lake(&s[0]));
        (format!("{cut:.0} m3 of sand left the valley, {grown:.0} m3 of it settled in the lake"), cut > 5.0 && grown > 0.5 * cut)
    }), p }
}

/// A sand bar closes a valley. The lake behind it rises until it finds a way through.
pub fn dam_bursts(name: &'static str, z: f64) -> Scene {
    let p = Params::new(256, 160, 0.25 * z as f32); let t = z.sqrt();
    let cols = build(&p, |x, y| { let (x, y) = (x / z, y / z);
        let rock = 1.0 + 0.05 * (64.0 - x) + 0.03 * (y - 20.0).powi(2);
        let bar = (3.2 - 0.45 * (x - 30.0).abs() + 0.05 * (64.0 - 30.0) + 1.0 - rock - 0.25 * (1.0 - ramp((y - 20.0).abs(), 0.5, 2.0))).max(0.0);
        (rock * z, only(SAND, bar * z), 0)
    });
    let flow = || vec![source(&p, |x, y| x < z && (y - 20.0 * z).abs() < 2.0 * z, WATER, 4.0 * z.powf(2.5)), outlet(&p)];
    Scene { name, cols, first: vec![], things: vec![], stages: vec![feed(200.0 * t, flow()), feed(60.0 * t, flow()), feed(240.0 * t, flow())], row: 20.0 * z, judge: Box::new(move |p, s, _, _| {
        let lake = |s: &Shot| volume(p, s, WATER, |x, _| x < 30.0 * z); let crest = |s: &Shot| column(p, s, 30.0 * z, 20.0 * z).h[SAND];
        let most = s.iter().map(lake).fold(0.0, f64::max);
        (format!("the lake reached {most:.3} m3 and fell to {:.3}; the bar went from {:.2} to {:.2} m", lake(&s[3]), metres(crest(&s[0])), metres(crest(&s[3]))), lake(&s[3]) < 0.7 * most && crest(&s[3]) < crest(&s[0]) / 2)
    }), p }
}

/// The same hillside of sand, too steep to stand once it is soaked. Rain falls on the lower half of the picture only.
pub fn rain_landslide() -> Scene {
    let p = Params::new(256, 160, 0.25);
    let cols = build(&p, |x, y| { let rock = 2.0 + 0.45 * (44.0 - x).max(0.0) + 0.15 * bumps(x, y); (rock, only(SAND, 0.6 * (1.0 - ramp(x, 40.0, 44.0))), 0) });
    let rain = || vec![edit(&p, |x, y| y > 20.0 && x < 44.0, put(WATER, 8e-6))];
    Scene { name: "rain-landslide", cols, first: vec![], things: vec![], stages: vec![feed(120, rain()), feed(240, rain())], row: 30.0, judge: Box::new(|p, s, _, _| {
        let low = |s: &Shot, wet: bool| volume(p, s, SAND, |x, y| x > 44.0 && (y > 20.0) == wet);
        (format!("sand past the foot of the hill: {:.1} m3 below the rain, {:.1} m3 on the dry side", low(&s[2], true), low(&s[2], false)), low(&s[2], true) > 10.0 && low(&s[2], false) < 0.2 * low(&s[2], true))
    }), p }
}

/// Snow falls on a bonded slab until the slope can no longer hold it.
pub fn avalanche() -> Scene {
    let mut p = Params::new(256, 160, 0.25); p.air_c = -5.0;
    let cols = build(&p, |x, y| {
        let rock = 2.0 + 0.7 * (40.0 - x).max(0.0);
        (rock, only(SNOW, if x < 40.0 { 0.75 + 0.4 * (1.0 - ramp((y - 20.0).abs(), 6.0, 12.0)) } else { 0.5 }), 0)
    });
    let first = edit(&p, everywhere, Edit { bond: bonded(254), ..Edit::new(0) });
    let snow = || vec![edit(&p, everywhere, put(SNOW, 2e-5))];
    let hut = |x: f32, y: f32| Thing::new([x, y], 2.5, [2.0, 2.0], 1500.0);
    Scene { name: "avalanche", cols, first, things: vec![hut(48.0, 20.0), hut(48.0, 4.0)], stages: vec![feed(60, snow()), feed(40, snow()), wait(20)], row: 20.0, judge: Box::new(|p, s, _, _| {
        let mid = |s: &Shot| metres(column(p, s, 15.0, 20.0).h[SNOW]); let side = |s: &Shot| metres(column(p, s, 15.0, 3.0).h[SNOW]);
        (format!("snow on the steep middle: {:.2} m, {:.2} m, then {:.2} m; on the thinner side {:.2} m", mid(&s[0]), mid(&s[1]), mid(&s[3]), side(&s[3])), mid(&s[1]) > 1.2 && mid(&s[3]) < 0.6 * mid(&s[1]) && side(&s[3]) > 0.7)
    }), p }
}

/// One 20 m cliff in three kinds of rock, strongest at the top of the picture, over a shallow sea.
pub fn cliffs() -> Scene {
    let p = Params::new(256, 240, 0.25);
    let cols = build(&p, |x, y| {
        let kind = 1 + ((y / 20.0) as u32).min(2); let high = x < 26.0 + 1.5 * bumps(3.0, y * 2.0);
        let rock = if high { 21.0 } else { 1.0 }; (rock, only(WATER, 2.0 - rock), kind)
    });
    Scene { name: "cliffs-of-three-rocks", cols, first: vec![], things: vec![], stages: vec![wait(3), wait(40)], row: 50.0, judge: Box::new(|p, s, _, _| {
        let r = |a: f64| volume(p, &s[2], RUBBLE, |_, y| y >= a && y < a + 20.0);
        (format!("rubble from the strong, medium and weak rock: {:.0}, {:.0}, {:.0} m3", r(0.0), r(20.0), r(40.0)), r(0.0) < r(20.0) && r(20.0) < r(40.0) && r(40.0) > 100.0)
    }), p }
}

/// A steep bank of rubble lets go above a lake and throws up a wave.
pub fn slide_into_lake() -> Scene {
    let p = Params::new(256, 160, 0.25);
    let cols = build(&p, |x, y| {
        let rock = 1.0 + 0.5 * (20.0 - x).max(0.0) + 6.0 * ramp(x, 52.0, 64.0);
        let mut h = only(RUBBLE, (6.0 - 0.09 * (x - 11.0).powi(2) - 0.12 * (y - 20.0).powi(2)).max(0.0)); h[WATER] = 4.0 - rock - h[RUBBLE];
        (rock, h, 0)
    });
    Scene { name: "slide-into-lake", cols, first: vec![], things: vec![], stages: vec![wait(3), wait(4), wait(60)], row: 20.0, judge: Box::new(|p, s, _, _| {
        let inside = volume(p, &s[3], RUBBLE, |x, _| x > 20.0);
        let run_up = |s: &Shot| (0..s.c.len()).filter(|&i| spot(p, i as u32).0 > 50.0 && s.c[i].h[WATER] > 20_000).map(|i| metres(s.c[i].rock)).fold(0.0, f64::max);
        let far = s[1..].iter().map(run_up).fold(0.0, f64::max);
        (format!("{inside:.0} m3 of rubble ended in the lake; water ran up the far shore to {far:.2} m, from 4.00"), inside > 20.0 && far > 4.1)
    }), p }
}

/// A big wave runs up a beach with dunes and loose crates.
pub fn wave_on_beach() -> Scene {
    let p = Params::new(256, 160, 0.25);
    let ground = |x: f64, y: f64| 1.0 + 3.2 * ramp(x, 14.0, 50.0) + 1.3 * (-((x - 46.0 - 1.5 * (y * 0.3).sin()) / 3.0).powi(2)).exp() * (0.75 + 0.25 * (y * 0.5).cos());
    let cols = build(&p, |x, y| { let g = ground(x, y); let rock = (g - 1.0).min(3.0); let mut h = only(SAND, g - rock); h[WATER] = (if x < 10.0 { 5.0 } else { 3.0 }) - g; (rock, h, 0) });
    let crate_at = |x: f32, y: f32, mass: f32| Thing::new([x, y], ground(x as f64, y as f64), [1.0, 1.0], mass);
    Scene { name: "wave-on-beach", cols, first: vec![], things: vec![crate_at(38.0, 8.0, 150.0), crate_at(38.0, 16.0, 150.0), crate_at(38.0, 24.0, 4000.0), crate_at(38.0, 32.0, 4000.0)],
        stages: vec![wait(5), wait(4), wait(60)], row: 16.0, judge: Box::new(|p, s, _, _| {
        let went: Vec<f32> = (0..4).map(|i| (s[3].things[i].at[0] - s[0].things[i].at[0]).hypot(s[3].things[i].at[1] - s[0].things[i].at[1])).collect();
        let moved = (0..s[0].c.len()).map(|i| metres((s[3].c[i].h[SAND] - s[0].c[i].h[SAND]).abs())).sum::<f64>() / 2.0 * (p.dx as f64).powi(2);
        (format!("the 150 kg crates went {:.1} and {:.1} m, the 4 t ones {:.1} and {:.1} m; {moved:.0} m3 of sand moved", went[0], went[1], went[2], went[3]), went[0].min(went[1]) > 2.0 * went[2].max(went[3]) && moved > 1.0)
    }) , p }
}

/// Crates stand on a frozen pond. It thaws. The heavy ones go to the bottom and the light ones float.
pub fn thaw() -> Scene {
    let mut p = Params::new(128, 128, 0.1); p.air_c = -5.0;
    let cols = build(&p, |x, y| { let r = 1.0 + 1.0 * ramp((x - 6.4).hypot(y - 6.4), 3.5, 6.0); (r, only(WATER, 1.6 - r), 0) });
    let first = (0..p.size[0] * p.size[1]).filter(|&i| cols[i as usize].h[WATER] > 0).map(|i| Edit { warm: full_ice(metres(cols[i as usize].h[WATER])), ..Edit::new(i) }).collect();
    let on = |x: f32, y: f32, mass: f32| Thing::new([x, y], 1.6, [1.0, 1.0], mass);
    Scene { name: "ice-thaws", cols, first, things: vec![on(4.6, 6.4, 1500.0), on(6.4, 6.4, 200.0), on(8.2, 6.4, 400.0)], stages: vec![wait(20), Stage { air: Some(50_000.0), ..wait(120) }, Stage { air: Some(5.0), ..wait(20) }], row: 6.4, judge: Box::new(|_, s, _, _| {
        let z = |j: usize| s[j].things.iter().map(|t| 1.6 - t.height()).collect::<Vec<_>>(); let (a, b) = (z(1), z(3));
        (format!("on ice the three sank {:.3}, {:.3}, {:.3} m; after the thaw {:.2}, {:.2}, {:.2} m", a[0], a[1], a[2], b[0], b[1], b[2]), a.iter().all(|z| *z < 0.01) && b[0] > 0.55 && (b[1] - 0.2).abs() < 0.05 && (b[2] - 0.4).abs() < 0.05)
    }), p }
}

/// Lava comes down a hillside and across a river.
pub fn lava_dams_river() -> Scene {
    let p = Params::new(256, 160, 0.25);
    // The river runs left to right in a trench; the lava comes from the top of the picture.
    let cols = build(&p, |x, y| { let d = (y - 26.0).abs(); (2.0 + 0.02 * (64.0 - x) + 2.2 * ramp(d, 2.0, 6.0) + 0.16 * (20.0 - y).max(0.0) + 0.1 * bumps(x, y), [0.0; 6], 0) });
    let river = || source(&p, |x, y| x < 1.0 && (y - 26.0).abs() < 1.5, WATER, 1.5);
    let vent = || source(&p, |x, y| (x - 34.0).abs() < 1.0 && (y - 3.0).abs() < 1.0, LAVA, 3.0);
    Scene { name: "lava-dams-river", cols, first: vec![], things: vec![], stages: vec![feed(40, vec![river(), outlet(&p)]), feed(60, vec![river(), outlet(&p), vent()]), feed(120, vec![river(), outlet(&p), vent()])], row: 26.0, judge: Box::new(|p, s, l, _| {
        let up = |s: &Shot| volume(p, s, WATER, |x, _| x < 28.0); let steam = l.steam as f64 * 1e-4 * (p.dx as f64).powi(2);
        (format!("water held upstream went from {:.0} to {:.0} m3; {steam:.1} m3 boiled away and {:.1} m3 of lava set", up(&s[1]), up(&s[3]), l.frozen as f64 * 1e-5 * (p.dx as f64).powi(2)), up(&s[3]) > 2.0 * up(&s[1]) && l.steam > 0 && l.frozen > 0)
    }), p }
}

/// Mud breaks loose high in a gully, runs out and blocks a stream.
pub fn mudflow() -> Scene {
    let p = Params::new(256, 160, 0.25);
    let cols = build(&p, |x, y| {
        let gully = 3.0 * ramp((y - 20.0).abs(), 2.0, 9.0) * (1.0 - ramp(x, 28.0, 38.0)); let trench = 1.0 - ramp((x - 48.0).abs(), 1.5, 3.5);
        (2.0 + 0.3 * (36.0 - x).max(0.0) + gully - 0.8 * trench + 0.01 * (40.0 - y), only(MUD, if x < 14.0 { 2.5 - gully } else { 0.0 }), 0)
    });
    let stream = || vec![source(&p, |x, y| (x - 48.0).abs() < 1.0 && y < 1.0, WATER, 0.5), edit(&p, |_, y| y > 39.7, put(WATER, -2.0))];
    Scene { name: "mudflow-blocks-stream", cols, first: vec![], things: vec![], stages: vec![feed(5, stream()), feed(115, stream())], row: 20.0, judge: Box::new(|p, s, _, _| {
        let there = volume(p, &s[2], MUD, |x, _| (x - 48.0).abs() < 3.0); let (up, down) = (volume(p, &s[2], WATER, |_, y| y < 20.0), volume(p, &s[2], WATER, |_, y| y >= 20.0));
        (format!("{there:.0} m3 of mud lies in the stream; {up:.0} m3 of water above it, {down:.0} below"), there > 5.0 && up > 1.5 * down)
    }), p }
}

/// The same 150 kg crate, pushed equally hard along seven troughs: rubble, dry, damp and soaked sand, mud, snow, water.
pub fn tracks() -> Scene {
    let mut p = Params::new(160, 160, 0.1); p.air_c = -1.0;
    let lane = |y: f64| ((y / 2.28) as usize).min(6); let off = |y: f64| (y - (lane(y) as f64 + 0.5) * 2.28).abs();
    let kinds = [RUBBLE, SAND, SAND, SAND, MUD, SNOW, WATER];
    let cols = build(&p, |_, y| if off(y) < 1.0 { (1.0, only(kinds[lane(y)], 0.5), 0) } else { (1.6, [0.0; 6], 0) });
    let mut first = edit(&p, |_, y| lane(y) == 2 && off(y) < 1.0, Edit { soak: units(0.03), ..Edit::new(0) });
    first.extend(edit(&p, |_, y| lane(y) == 3 && off(y) < 1.0, Edit { soak: units(0.2), ..Edit::new(0) }));
    let things = (0..7).map(|i| Thing::new([1.5, (i as f32 + 0.5) * 2.28], 1.5, [0.5, 0.5], 150.0)).collect();
    Scene { name: "same-push-seven-grounds", cols, first, things, stages: vec![wait(3), Stage { push: Some([950.0, 0.0, 0.0]), ..wait(3) }], row: 10.3, judge: Box::new(|_, s, _, _| {
        let v = |f: &dyn Fn(usize) -> f64| (0..7).map(|i| format!("{:.2}", f(i))).collect::<Vec<_>>().join(", ");
        let sunk = |i: usize| 1.5 - s[1].things[i].height(); let went = |i: usize| (s[2].things[i].at[0] - s[1].things[i].at[0]) as f64;
        (format!("rubble, dry, damp, soaked sand, mud, snow, water: sank {} m; then went {} m", v(&sunk), v(&went)), sunk(0).abs() < 0.01 && sunk(1).abs() < 0.01 && sunk(4) > 0.1 && sunk(6) > 0.3)
    }), p }
}

/// Four boulders slide down one hill of slope 0.5, on to rock, sand, mud and water.
pub fn boulders() -> Scene {
    let p = Params::new(256, 160, 0.25);
    let cols = build(&p, |x, y| {
        let hill = 2.0 + 0.5 * (30.0 - x).max(0.0); let k = [N_ROCK, SAND, MUD, WATER][((y / 10.0) as usize).min(3)];
        if x > 30.5 && (y % 10.0 - 5.0).abs() < 4.5 && k < LAYERS { (0.5, only(k, 1.5), 0) } else { (hill, [0.0; 6], 0) }
    });
    let things = (0..4).map(|i| Thing { grip: 0.3, ..Thing::new([8.0, i as f32 * 10.0 + 5.0], 2.0 + 0.5 * (30.0 - 7.0), [2.0, 2.0], 5000.0) }).collect();
    Scene { name: "boulders-downhill", cols, first: vec![], things, stages: vec![wait(3), wait(3), wait(15)], row: 25.0, judge: Box::new(|_, s, _, _| {
        let far: Vec<f32> = s[3].things.iter().map(|t| t.at[0] - 30.0).collect(); let deep: Vec<f64> = s[3].things.iter().map(|t| 2.0 - t.height()).collect();
        (format!("past the foot of the hill on rock, sand, mud, water: {:.1}, {:.1}, {:.1}, {:.1} m; sunk {:.2}, {:.2}, {:.2}, {:.2} m", far[0], far[1], far[2], far[3], deep[0], deep[1], deep[2], deep[3]), far.iter().all(|f| *f > 0.0) && far[2] < far[0] && deep[0].abs() < 0.05)
    }), p }
}
const N_ROCK: usize = LAYERS;

/// A pond behind a sand bank. Nothing flows over it; the water creeps through.
pub fn seepage() -> Scene {
    let mut p = Params::new(96, 32, 0.1); p.mats[SAND].seep = 1e-2;
    let cols = build(&p, |x, _| { let mut h = only(SAND, (1.2 - 0.5 * ((x - 5.0).abs() - 0.3).max(0.0)).max(0.0)); if x < 5.0 { h[WATER] = 0.9 - h[SAND]; } (0.5, h, 0) });
    Scene { name: "seepage-through-bank", cols, first: vec![], things: vec![], stages: vec![wait(60), wait(840)], row: 1.6, judge: Box::new(|p, s, _, _| {
        let past = |s: &Shot| volume(p, s, WATER, |x, _| x > 7.5); let crest = metres(column(p, &s[2], 5.0, 1.6).h[SAND]);
        (format!("water beyond the bank: {:.2} m3 after 1 minute, {:.2} m3 after 15; the crest still stands {crest:.2} m high", past(&s[1]), past(&s[2])), past(&s[1]) < 0.01 && past(&s[2]) > 0.05 && crest > 1.0)
    }), p }
}

/// A salty pond on sand dries in the sun and leaves a crust that binds the sand.
pub fn salt_pond() -> Scene {
    let mut p = Params::new(128, 128, 0.1); p.sun_w = 1e6;
    let cols = build(&p, |x, y| { let r = 1.0 + 0.6 * ramp((x - 6.4).hypot(y - 6.4) + 0.5 * bumps(x * 2.0, y * 2.0), 1.0, 6.0); let mut h = only(SAND, 0.2); h[WATER] = 1.4 - r - 0.2; (r, h, 0) });
    let first = (0..p.size[0] * p.size[1]).filter(|&i| cols[i as usize].h[WATER] > 0).map(|i| Edit { salt: cols[i as usize].h[WATER] / 10, ..Edit::new(i) }).collect();
    Scene { name: "salt-pond-dries", cols, first, things: vec![], stages: vec![wait(300), wait(1200)], row: 6.4, judge: Box::new(|p, s, _, _| {
        let sum = |s: &Shot, j: usize| s.q.iter().map(|q| metres(q[j])).sum::<f64>() * (p.dx as f64).powi(2) * 1e3; let l = &s[2];
        (format!("{:.1} litres of dissolved rock went in; {:.1} are now cement and {:.2} still dissolved", sum(&s[0], SALT), sum(l, CEMENT), sum(l, SALT) + sum(l, BRINE)), sum(l, CEMENT) > 0.95 * sum(&s[0], SALT))
    }), p }
}

/// A bluff of cemented sand. Rain on the lower half of the picture washes the cement out.
pub fn cemented_bluff(name: &'static str, walled: bool) -> Scene {
    let mut p = Params::new(128, 128, 0.1); (p.mats[SAND].cement_pa, p.wet) = (4e4, [0.0, 0.36, 0.5, 5e-2]);
    let bluff = |x: f64, y: f64| x < 5.5 + 0.8 * (y * 1.1).sin();
    let cols = build(&p, |x, y| if walled && (y - 6.4).abs() < 0.3 { (1.7, [0.0; 6], 0) } else { (0.5, only(SAND, if bluff(x, y) { 1.2 } else { 0.0 }), 0) });
    let first = edit(&p, |x, y| bluff(x, y) && !(walled && (y - 6.4).abs() < 0.3), Edit { cement: units(0.048), bond: bonded(254), ..Edit::new(0) });
    let rain = || vec![edit(&p, |x, y| bluff(x, y) && y > 6.7, put(WATER, 8e-6))];
    Scene { name, cols, first, things: vec![], stages: vec![feed(60, rain()), feed(180, rain())], row: 9.6, judge: Box::new(move |p, s, _, _| {
        let out = |s: &Shot, wet: bool| volume(p, s, SAND, |x, y| !bluff(x, y) && (y > 6.4) == wet);
        (format!("sand fallen from the rained half {:.2} m3, from the dry half {:.2} m3", out(&s[2], true), out(&s[2], false)), out(&s[2], true) > 1.0 && out(&s[2], false) < 0.2 * out(&s[2], true))
    }), p }
}

/// Strong sun on a snowy mountain feeds streams and a lake.
pub fn snowmelt() -> Scene {
    let mut p = Params::new(256, 256, 0.25); (p.sun_w, p.air_c) = (3e5, 5.0);
    let cols = build(&p, |x, y| {
        let r = (x - 32.0).hypot(y - 32.0); let a = (y - 32.0).atan2(x - 32.0);
        let rock = 1.0 + 10.0 * (-(r / 13.0).powi(2)).exp() * (1.0 + 0.12 * (a * 5.0).sin()) + 0.3 * bumps(x, y) + 1.5 * ramp(r, 24.0, 32.0);
        let mut h = [0.0; LAYERS]; h[SNOW] = 0.8 * ramp(rock, 3.0, 5.0); h[SAND] = 0.4 * ramp(r, 17.0, 20.0); (rock, h, 0)
    });
    Scene { name: "snowmelt", cols, first: vec![], things: vec![], stages: vec![wait(120), wait(600)], row: 32.0, judge: Box::new(|p, s, l, _| {
        let v = |j: usize, k: usize| volume(p, &s[j], k, everywhere); let a = (p.dx as f64).powi(2);
        (format!("snow {:.0}, {:.0}, {:.0} m3; it made {:.0} m3 of water, of which {:.0} dried up", v(0, SNOW), v(1, SNOW), v(2, SNOW), l.melted as f64 * 3e-5 * a, l.steam as f64 * 1e-4 * a), v(1, SNOW) < v(0, SNOW) && v(2, SNOW) < 0.1 * v(0, SNOW) && v(1, WATER) > 1.0)
    }), p }
}

/// Nine equal columns let go at once.
pub fn heaps() -> Scene {
    let mut p = Params::new(240, 240, 0.1); p.air_c = -1.0;
    let which = |x: f64, y: f64| (y / 8.0) as usize * 3 + (x / 8.0) as usize; let near = |x: f64, y: f64| (x % 8.0 - 4.0).hypot(y % 8.0 - 4.0) < 1.2;
    let kinds = [RUBBLE, SAND, SAND, SAND, MUD, LAVA, WATER, SNOW, SNOW];
    let cols = build(&p, |x, y| (1.0, if near(x, y) { only(kinds[which(x, y)], 1.5) } else { [0.0; 6] }, 0));
    let give = |n: usize, e: Edit| edit(&p, |x, y| which(x, y) == n && near(x, y), e);
    let mut first = give(2, Edit { soak: units(0.1), ..Edit::new(0) }); first.extend(give(3, Edit { soak: units(0.6), ..Edit::new(0) })); first.extend(give(8, Edit { bond: bonded(254), ..Edit::new(0) }));
    Scene { name: "nine-heaps", cols, first, things: vec![], stages: vec![wait(1), wait(20)], row: 4.0, judge: Box::new(move |p, s, _, _| {
        let high: Vec<f64> = (0..9).map(|n| (0..s[2].c.len()).filter(|&i| { let (x, y) = spot(p, i as u32); which(x, y) == n }).map(|i| metres(s[2].c[i].h[kinds[n]])).fold(0.0, f64::max)).collect();
        (format!("heights left of 1.5 m: rubble {:.2}, dry sand {:.2}, damp {:.2}, soaked {:.2}, mud {:.2}, lava {:.2}, water {:.2}, loose snow {:.2}, bonded snow {:.2}", high[0], high[1], high[2], high[3], high[4], high[5], high[6], high[7], high[8]),
            high[2] > high[1] && high[1] > high[3] && high[8] > high[7] && high[6] < 0.1)
    }), p }
}

pub fn list() -> Vec<Experiment> {
    let all = everywhere as fn(f64, f64) -> bool;
    vec![
        ask(rain_on_hills(), "Water", "Cloudburst on bare hills", "Rain runs off the rock and gathers in streams and hollows. No stream is drawn in advance.", "water on the land, m3", move |p, s| volume(p, s, WATER, all)),
        ask(river_cuts_sand(), "Erosion", "A river cuts a sandy valley", "The stream cuts into the sand and drops it where the lake slows it: a delta.", "sand in the lake, m3", |p, s| volume(p, s, SAND, |x, _| x >= 42.0)),
        ask(dam_bursts("dam-bursts", 1.0), "Cascades", "A natural dam overtops and bursts", "The lake rises to the lowest point of the bar, spills, cuts it deeper and drains fast.", "water behind the bar, m3", |p, s| volume(p, s, WATER, |x, _| x < 30.0)),
        ask(rain_landslide(), "Ground", "Rain brings down half a hillside", "Soaked sand holds about half the slope of dry sand, so only the rained half slides.", "sand past the foot of the hill, m3", |p, s| volume(p, s, SAND, |x, _| x > 44.0)),
        ask(avalanche(), "Snow and ice", "Snowfall releases a slab avalanche", "The slab holds until its weight beats its bonds, first in the middle, where it is thickest.", "snow on the valley floor, m3", |p, s| volume(p, s, SNOW, |x, _| x > 40.0)),
        ask(cliffs(), "Rock", "One cliff in three rocks", "Rock stands to 4 tan(45 + angle/2) x strength / weight. At 20 m the strong rock stands, the medium sheds a little and the weak falls.", "rubble, m3", move |p, s| volume(p, s, RUBBLE, all)),
        ask(slide_into_lake(), "Cascades", "A slide throws a wave across a lake", "Rubble runs into the lake and pushes a wave up the far shore.", "rubble in the lake, m3", |p, s| volume(p, s, RUBBLE, |x, _| x > 20.0)),
        ask(wave_on_beach(), "Water", "A big wave on a beach with crates", "The wave carries the light crates off, leaves the heavy ones and reworks the dunes.", "water past the dunes, m3", |p, s| volume(p, s, WATER, |x, _| x > 46.0)),
        ask(thaw(), "Solid things", "Crates on ice that thaws", "Ice carries all three. After the thaw each floats at its own weight of water or stands on the bottom.", "mean depth sunk, m", |_, s| s.things.iter().map(|t| 1.6 - t.height()).sum::<f64>() / 3.0),
        ask(lava_dams_river(), "Heat", "Lava runs into a river", "Lava fills the bed, some water boils, and the river backs up behind it.", "water upstream, m3", |p, s| volume(p, s, WATER, |x, _| x < 28.0)),
        ask(mudflow(), "Cascades", "A mudflow blocks a stream", "Mud runs down the gully, stops in the trench and holds water back.", "mud in the stream bed, m3", |p, s| volume(p, s, MUD, |x, _| (x - 48.0).abs() < 3.0)),
        ask(tracks(), "Solid things", "The same push on seven grounds", "Grip holds the crate on grains; it sinks into mud and snow and drifts away on water.", "mean distance gone, m", |_, s| s.things.iter().map(|t| t.at[0] as f64 - 1.5).sum::<f64>() / 7.0),
        ask(boulders(), "Solid things", "Boulders sliding on to rock, sand, mud and water", "All leave the hill at the same speed; softer ground stops them sooner and swallows more of them.", "mean distance gone, m", |_, s| s.things.iter().map(|t| t.at[0] as f64 - 8.0).sum::<f64>() / 4.0),
        ask(seepage(), "Ground", "Water creeps through a sand bank", "Nothing flows over. The sand is coarse (1 cm/s), so by Darcy's law the front needs some minutes to cross 4 m.", "water beyond the bank, m3", |p, s| volume(p, s, WATER, |x, _| x > 7.5)),
        ask(salt_pond(), "Rock", "A salt pond dries to a crust", "All dissolved rock ends up as cement between the grains, most of it where the pond stood longest. Sun is 1000 times stronger than real.", "cement, litres", |p, s| s.q.iter().map(|q| metres(q[CEMENT])).sum::<f64>() * (p.dx as f64).powi(2) * 1e3),
        ask(cemented_bluff("cemented-bluff", false), "Rock", "Rain washes the cement out of a bluff", "The dry half stands on its cement. In the rained half the cement dissolves and the face falls. Dissolving is 50 times the default.", "sand past the bluff, m3", |p, s| volume(p, s, SAND, |x, y| x >= 5.5 + 0.8 * (y * 1.1).sin())),
        ask(cemented_bluff("cemented-bluff-walled", true), "Rock", "The same bluff with a rock wall between the halves", "If the dry half fell only because its neighbour did, a wall between them must save it.", "sand past the bluff, m3", |p, s| volume(p, s, SAND, |x, y| x >= 5.5 + 0.8 * (y * 1.1).sin())),
        ask(snowmelt(), "Snow and ice", "A snowy mountain melts", "Meltwater gathers in gullies and a ring lake. Sun is 300 times stronger than real.", "water, m3", move |p, s| volume(p, s, WATER, all)),
        ask(heaps(), "Grains", "Nine equal columns let go", "Damp sand stands highest, then dry grains at their angle, then soaked sand, mud and lava; water goes flat; bonded snow outlasts loose snow.", "tallest heap, m", |_, s| s.c.iter().map(|c| c.h.iter().map(|&h| metres(h)).fold(0.0, f64::max)).fold(0.0, f64::max)),
    ]
}

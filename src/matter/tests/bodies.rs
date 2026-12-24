//! A body in matter, not on it. Nothing here or in the engine names a way of moving: only weight, room, strength and speed.

use matter::*;
use std::sync::OnceLock;

fn gpu() -> &'static Gpu { static G: OnceLock<Gpu> = OnceLock::new(); G.get_or_init(Gpu::new) }
fn deep(k: usize, m: f64) -> World {
    let mut p = Params::new(128, 128, 0.25); p.rest[0] = u32::MAX; p.mats[WATER].manning = 0.0; let mut h = [0; LAYERS]; h[k] = units(m);
    World::new(gpu(), p, &vec![Column { rock: units(1.0), h, kind: 0 }; 128 * 128])
}
fn slope(grade: f64, k: usize, m: f64) -> World {
    let cols: Vec<Column> = (0..128 * 128).map(|i| { let mut h = [0; LAYERS]; h[k] = units(m); Column { rock: units(1.0 + grade * (32.0 - ((i % 128) as f64 + 0.5) * 0.25)), h, kind: 0 } }).collect();
    World::new(gpu(), Params::new(128, 128, 0.25), &cols)
}
fn man(at: [f32; 2], z: f64, mass: f32) -> Thing { Thing { tall: 1.8, ..Thing::new(at, z, [0.2124, 0.2124], mass) } }

/// Archimedes for a boat, a raft and a block that is too heavy, to 2 cm. No water may be lost or made.
#[test]
fn floats_by_the_room_it_takes() {
    for (name, size, tall, mass) in [("boat", [1.1f32, 1.1f32], 1.0f32, 500.0f32), ("raft", [2.0, 1.5], 1.2, 1500.0), ("too heavy", [1.0, 1.0], 1.0, 1500.0)] {
        let mut w = deep(WATER, 3.0); let m = w.mass(gpu()); w.place(gpu(), &[Thing { tall, ..Thing::new([16.03, 16.07], 3.9, size, mass) }]);
        w.run(gpu(), &[], &[], 2400); let z = (0..100).map(|_| { w.run(gpu(), &[], &[], 7); w.things(gpu())[0].height() }).sum::<f64>() / 100.0;
        let area = (size[0] * size[1]) as f64; let draft = mass as f64 / 1000.0 / area;
        let want = if draft < tall as f64 { 4.0 + mass as f64 / 1000.0 / 1024.0 - draft } else { 1.0 };
        println!("{name}: underside at {z:.4} m, exact {want:.4}"); assert!((z - want).abs() < 0.02 && w.mass(gpu()) == m);
    }
}

/// What a swimmer gains the sea loses.
#[test]
fn strokes_push_the_water_back() {
    let mut w = deep(WATER, 3.0); w.place(gpu(), &[Thing { stride: [1.4, 0.0], ..man([16.03, 16.07], 2.0, 81.2) }]); w.run(gpu(), &[], &[], 60);
    let (c, v, t) = (w.columns(gpu()), w.speeds(gpu()), w.things(gpu())[0]); let mut sea = 0.0;
    for y in 0..128 { for x in 0..127 { let i = y * 128 + x; sea += 0.5 * metres(c[i].h[WATER] + c[i + 1].h[WATER]) * 62.5 * v[i][0][WATER] as f64; } }
    let own = (81.2 + 40.6) * t.speed[0] as f64;      // with the water it takes along
    println!("body {own:.2}, sea {sea:.2} kg m/s"); assert!(own > 50.0 && (own + sea).abs() < 0.03 * own);
}

/// The same body in three liquids. It lies as deep as their weight says, less what their strength holds, and mud does not let go of it.
#[test]
fn mud_holds_what_water_lets_swim() {
    let go = |k: usize| { let mut w = deep(k, 3.0); w.place(gpu(), &[man([16.03, 16.07], 4.0, 80.0)]); w.run(gpu(), &[], &[], 1440); let a = w.things(gpu())[0];
        w.place(gpu(), &[Thing { stride: [1.4, 0.0], ..a }]); w.run(gpu(), &[], &[], 360); (4.0 - a.height(), (w.things(gpu())[0].at[0] - a.at[0]) as f64) };
    let (water, mud, lava) = (go(WATER), go(MUD), go(LAVA));
    println!("sinks and then gets, m: water {water:.2?}, mud {mud:.2?}, lava {lava:.2?}");
    assert!(water.1 > 2.0 && mud.1 < 0.1 && (mud.0 - 0.99).abs() < 0.1 && (lava.0 - 0.66).abs() < 0.05);
}

/// Six centimetres of snow on a lake are no floor. They used to lift a swimmer out of the water and on top of them.
#[test]
fn snow_afloat_is_no_floor() {
    let go = |snow: f64| { let mut p = Params::new(128, 128, 0.25); p.air_c = -1.0; let mut h = [0; LAYERS]; h[WATER] = units(3.0); h[SNOW] = units(snow);
        let mut w = World::new(gpu(), p, &vec![Column { rock: units(1.0), h, kind: 0 }; 128 * 128]); w.place(gpu(), &[man([16.03, 16.07], 2.3, 80.0)]); w.run(gpu(), &[], &[], 240);
        (0..100).map(|_| { w.run(gpu(), &[], &[], 12); w.things(gpu())[0].height() }).sum::<f64>() / 100.0 };     // it bobs every four seconds or so
    let (open, snow) = (go(0.0), go(0.06)); println!("feet at {open:.2} m in open water, {snow:.2} m with snow on it"); 
    // Snow of 1.05 kPa grips its skin with 107 N, so it may be held 107 / 442 = 0.24 m off the depth at which it floats.
    assert!((snow - open).abs() < 0.24);
}

/// Under water, height changes as smoothly as the body moves. It used to jump by up to a metre in one step.
#[test]
fn swimming_is_smooth() {
    let mut w = deep(WATER, 3.0); w.place(gpu(), &[man([8.0, 16.03], 2.5, 80.0)]); w.run(gpu(), &[], &[], 240);
    let mut worst = 0.0f64;
    for (stride, up) in [(1.4f32, 0.0f32), (1.0, -150.0), (1.4, 150.0)] {
        let t = w.things(gpu())[0]; w.place(gpu(), &[Thing { stride: [stride, 0.0], push: [0.0, 0.0, up], ..t }]); let mut was = t.height();
        for _ in 0..180 { w.run(gpu(), &[], &[], 1); let t = w.things(gpu())[0]; worst = worst.max((t.height() - was).abs() - t.speed[2].abs() as f64 / 120.0); was = t.height(); }
    }
    println!("most that height jumps past its speed in a step: {:.1} mm", worst * 1e3); assert!(worst < 0.03);
}

/// Grip against slope: a body stands on rock while its grip beats the slope, and slides when it does not. Steep rock is no wall.
#[test]
fn rock_holds_by_grip_not_by_steps() {
    for (grade, holds) in [(0.55, true), (0.65, true), (0.75, true), (0.9, false)] {
        let mut w = slope(grade, SAND, 0.0); w.place(gpu(), &[Thing::new([12.0, 16.03], 1.0 + grade * 20.0, [0.4, 0.4], 80.0)]); w.run(gpu(), &[], &[], 480);
        let far = w.things(gpu())[0].at[0] - 12.0; println!("grip 0.8 on a slope of {grade}: {far:.2} m in 4 s"); assert!(if holds { far.abs() < 0.05 } else { far > 3.0 });
    }
}

/// A slope of loose stone holds a body where the stone itself would hold, and carries it down where it would not.
#[test]
fn loose_stone_slides_with_what_stands_on_it() {
    let go = |grade: f64| { let mut w = slope(grade, RUBBLE, 0.4); w.place(gpu(), &[Thing::new([12.0, 16.03], 1.4 + grade * 20.0, [0.4, 0.4], 80.0)]); w.run(gpu(), &[], &[], 480); w.things(gpu())[0].at[0] - 12.0 };
    let (gentle, steep) = (go(0.4), go(0.75)); println!("on stone with friction 0.7: {gentle:.2} m on a slope of 0.4, {steep:.2} m on 0.75"); assert!(gentle.abs() < 0.2 && steep > 2.0);
}

/// Dry sand holds a crate up to its grip, 883 N, and not past it. Beyond, it goes as far as friction says, less the little it ploughs.
#[test]
fn a_push_that_beats_grip_moves_it() {
    let go = |push: f32| { let mut p = Params::new(256, 128, 0.1); p.air_c = -1.0; let mut h = [0; LAYERS]; h[SAND] = units(0.5);
        let mut w = World::new(gpu(), p, &vec![Column { rock: units(1.0), h, kind: 0 }; 256 * 128]); w.place(gpu(), &[Thing::new([3.0, 6.4], 1.5, [0.5, 0.5], 150.0)]);
        w.run(gpu(), &[], &[], 360); let a = w.things(gpu())[0].at[0]; w.push(gpu(), 0, [push, 0.0, 0.0]); w.run(gpu(), &[], &[], 240); (w.things(gpu())[0].at[0] - a) as f64 };
    let want = |push: f64| (0.5 * (push / 150.0 - 0.6 * 9.81) * 4.0).max(0.0);
    for (push, most) in [(850.0, 0.01), (1200.0, 0.2), (2000.0, 0.05)] { let (far, want) = (go(push as f32), want(push)); println!("{push} N: {far:.2} m, by friction alone {want:.2}"); assert!((far - want).abs() <= most * want.max(1.0) && far < want + 0.01); }
}

/// 4 m of water on half a metre of sand.
fn sea_on_sand() -> World {
    let mut p = Params::new(64, 64, 0.25); p.erode = 0.0; let mut h = [0; LAYERS]; h[SAND] = units(0.5); h[WATER] = units(4.0);
    World::new(gpu(), p, &vec![Column { rock: units(1.0), h, kind: 0 }; 64 * 64])
}

/// Let go under water a light box comes up, one as heavy as water hangs, and a heavy one lies on the sand and not on the rock below it.
#[test]
fn under_water_it_rises_hangs_or_sinks_by_its_weight() {
    let end = |kg: f32| { let mut w = sea_on_sand(); w.place(gpu(), &[Thing::new([8.0, 8.0], 2.6, [0.5, 0.5], kg).tall(0.8)]); w.run(gpu(), &[], &[], 1200);
        (0..48).map(|_| { w.run(gpu(), &[], &[], 10); w.things(gpu())[0].height() }).sum::<f64>() / 48.0 };     // the mean, as a light one bobs for long
    let (light, same, heavy) = (end(100.0), end(200.0), end(400.0)); println!("100 kg at {light:.3}, exact 5.100; 200 kg at {same:.3}, let go at 2.600; 400 kg at {heavy:.3}, sand at 1.5");
    assert!((light - 5.1).abs() < 0.03 && (same - 2.6).abs() < 0.05 && (heavy - 1.5).abs() < 0.03);
}

/// Known fault: when the ice under a tall body fails, the anchor jumps by the whole hidden sag at once
/// (2.7 m in 10 steps for 400 kg here: z 0.33 to 3.03 while falling), then the spring winds to metres
/// holding the weight with the anchor buried, so the reported height freezes while the anchor creeps.
/// The (z, give) split drifts; only their sum is solved. Do not loosen; the contact must stop keeping
/// the sag first (docs/current/13-canonical-contact-gauge.md, P3).
#[test]
#[ignore = "known fault: breakthrough releases the hidden sag as an anchor teleport"]
fn known_fault_breakthrough_teleports_by_hidden_sag() {
    let mut p = Params::new(64, 64, 0.25);
    p.air_c = -5.0;
    let mut h = [0; LAYERS];
    h[WATER] = units(2.0);
    let cols = vec![Column { rock: units(0.0), h, kind: 0 }; 64 * 64];
    let mut w = World::new(gpu(), p, &cols);
    let freeze: Vec<Edit> = (0..64 * 64)
        .map(|c| {
            let mut e = Edit::new(c);
            e.warm = -(3.34 * units(2.0) as f64) as i32; // full freeze: ICE heat per unit water, matter.wgsl
            e
        })
        .collect();
    w.run(gpu(), &[&w.edits(gpu(), &freeze)], &[], 60);
    w.place(gpu(), &[Thing::new([8.0, 8.0], 2.02, [0.4, 0.4], 400.0).tall(1.0)]);
    w.run(gpu(), &[], &[], 600);
    let (mut worst_jump, mut worst_give) = (0.0f64, 0.0f32);
    let mut was = w.things(gpu())[0].height();
    for _ in 0..120 {
        w.run(gpu(), &[], &[], 1);
        let t = w.things(gpu())[0];
        worst_jump = worst_jump.max((t.height() - was).abs() - t.speed[2].abs() as f64 / 120.0);
        worst_give = worst_give.max(t.give);
        was = t.height();
    }
    let t = w.things(gpu())[0];
    println!("jump past speed {worst_jump:.3} m, sag {worst_give:.3} m, end height {:.3} m, anchor {:.3} m", t.height(), metres(t.z));
    assert!(worst_jump < 0.05 && worst_give < 0.5, "support loss must not teleport the anchor");
}
/// Known fault: pressed on the bed and then lifted by more than it weighs, a body goes on rubbing there for one or two seconds.
#[test]
#[ignore = "known fault: the contact spring keeps a hidden sag and lets go of it slowly"]
fn known_fault_the_bed_lets_go_late() {
    let go = |press: f32| { let mut w = sea_on_sand(); w.place(gpu(), &[Thing::new([4.0, 8.0], 1.5, [0.5, 0.5], 433.5).tall(1.7)]); w.push(gpu(), 0, [0.0, 0.0, press]); w.run(gpu(), &[], &[], 360);
        let a = w.things(gpu())[0].at[0]; w.push(gpu(), 0, [200.0, 0.0, 85.0]); w.run(gpu(), &[], &[], 360); w.things(gpu())[0].at[0] - a };
    let (free, pressed) = (go(85.0), go(-300.0)); println!("gets {free:.2} m, after being pressed down {pressed:.2} m"); assert!((pressed - free).abs() < 0.1 * free);
}

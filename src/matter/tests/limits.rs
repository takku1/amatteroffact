//! Where the engine could be quietly wrong: number ranges, sleeping ground, layers dragging each other.

use matter::*;
use std::sync::OnceLock;

fn gpu() -> &'static Gpu { static G: OnceLock<Gpu> = OnceLock::new(); G.get_or_init(Gpu::new) }
fn slab(p: &Params, slope: f64, h: [f64; LAYERS]) -> Vec<Column> {
    (0..p.size[0] * p.size[1]).map(|i| Column { rock: units(20.0 - slope * ((i % p.size[0]) as f64 + 0.5) * p.dx as f64), h: h.map(units), kind: 0 }).collect()
}

/// Every material at once, near sea level and 3 km up with a different floor under every tile: the same bits.
#[test]
fn high_land_behaves_exactly_like_low_land() {
    let mut p = Params::new(128, 128, 0.1);
    (p.sun_w, p.dissolve) = (5000.0, [1e-4; 4]);
    let low: Vec<Column> = (0..128 * 128).map(|i| { let (x, y) = ((i % 128) as f64 * 0.1, (i / 128) as f64 * 0.1);
        Column { rock: units(500.0 + 0.5 * (x * 1.7).sin() * (y * 1.3).cos() + if x > 10.0 { 4.0 } else { 0.0 }), kind: 3,
            h: [0.0, if y < 7.0 { 0.3 } else { 0.0 }, if y > 9.0 { 0.4 } else { 0.0 }, if (x - 3.0).hypot(y - 3.0) < 1.5 { 1.0 } else { 0.0 }, if y > 6.0 && y < 8.0 { 1.0 } else { 0.0 }, if x < 6.0 { 0.2 } else { 0.0 }].map(units) } }).collect();
    // The low world has its floor at 0 and rock near 500 m; the high one is 3000 m further up.
    let floors: Vec<i32> = (0..64).map(|t| 3000 + (t * 37 % 11) * 40).collect();
    let floor = |i: usize| floors[i / 128 / 16 * 8 + i % 128 / 16];
    let high: Vec<Column> = low.iter().enumerate().map(|(i, c)| Column { rock: c.rock - (floor(i) - 3000) * 1_000_000, ..*c }).collect();
    let (a, b) = (World::new(gpu(), p, &low), World::raised(gpu(), p, &floors, &high));
    let m = b.mass(gpu());
    for w in [&a, &b] { w.run(gpu(), &[], &[], 3000); }
    let (ca, cb) = (a.columns(gpu()), b.columns(gpu()));
    assert!(ca != low, "nothing happened");
    assert!(ca.iter().zip(&cb).enumerate().all(|(i, (a, b))| a.h == b.h && a.rock == b.rock + (floor(i) - 3000) * 1_000_000), "columns differ");
    assert!(a.held(gpu()) == b.held(gpu()), "heat or cargo differ");
    assert_eq!(b.mass(gpu()), m);
    assert_eq!(b.ledger(gpu()).strained, 0);
}

#[test]
#[should_panic(expected = "does not fit")]
fn heights_that_do_not_fit_are_refused() { units(3000.0); }

/// 100 m of lava used to start at 663 C, because its heat did not fit, and froze at once.
#[test]
fn deep_lava_keeps_its_heat() {
    for deep in [1.0, 60.0, 100.0, 380.0] {
        let p = Params::new(16, 16, 1.0);
        let w = World::new(gpu(), p, &[Column { rock: units(1.0), h: [0, 0, 0, units(deep), 0, 0], kind: 0 }; 256]);
        let book = w.heat_book(gpu());
        w.run(gpu(), &[], &[], 640);
        let (c, q) = (w.columns(gpu())[0], w.held(gpu())[0]);
        // It radiates for ten looks; the sky takes the same from any depth.
        let k = 1150.0f64 + 273.0; let lost = 0.6 * 5.67e-8 * (k.powi(4) - 283.0f64.powi(4)) * 640.0 / 120.0;
        let want = 1150.0 - lost / (2700.0 * 1200.0 * deep);
        println!("lava {deep} m deep after 5 s: {:.4} C, exact {want:.4}", lava_c(&p, c.h[LAVA], q[HOT]));
        assert!(c.h[LAVA] == units(deep) && (lava_c(&p, c.h[LAVA], q[HOT]) - want).abs() < 0.01);
        assert_eq!(w.heat_book(gpu()), book);
    }
}

#[test]
#[should_panic(expected = "more heat than a column can count")]
fn lava_too_deep_to_count_is_refused() {
    World::new(gpu(), Params::new(16, 16, 1.0), &[Column { rock: units(1.0), h: [0, 0, 0, units(500.0), 0, 0], kind: 0 }; 256]);
}

/// Lava that piles up while running cannot be refused, so it is reported before the count wraps round.
#[test]
fn lava_that_grows_too_deep_is_reported() {
    let w = World::new(gpu(), Params::new(16, 16, 1.0), &[Column { rock: units(1.0), h: [0, 0, 0, units(385.0), 0, 0], kind: 0 }; 256]);
    let pour = w.edits(gpu(), &(0..256).map(|i| Edit::new(i).with(LAVA, 0.1)).collect::<Vec<_>>());
    w.run(gpu(), &[], &[&pour], 20);
    assert_eq!(w.ledger(gpu()).strained, 0);
    w.run(gpu(), &[], &[&pour], 55);
    assert!(w.ledger(gpu()).strained > 0 && w.held(gpu()).iter().all(|q| q[HOT] > 0));
}

/// Three ways to fool a sleeping tile. Nothing touches the ground after it falls asleep.
#[test]
fn sleeping_ground_cannot_be_fooled() {
    let first_motion = |rest: u32, case: &str| -> Option<u32> {
        let mut p = Params::new(128, 16, 0.1);
        (p.air_c, p.wet[0], p.rest[0]) = (0.0, 0.0, rest);
        let (cols, first) = if case == "friction falls" { (slab(&p, 0.5, [0.0, 0.5, 0.0, 0.0, 0.0, 0.0]), Edit::new(0)) } else {
            // Cement in the sand dissolves. When masked, the mud on top grows stronger faster than the sand grows weak.
            (p.wet[3], p.mats[SAND].cement_pa, p.mats[MUD].bond_pa) = (0.1, 1e5, 4000.0);
            p.mats[MUD].heal = if case == "masked by healing" { 0.1 } else { 0.0 };
            (slab(&p, 0.65, [0.0, 0.5, 0.01, 0.0, 0.0, 0.0]), Edit { cement: units(0.004), soak: units(0.035), bond: i32::from_le_bytes([254, 254, 0, 0]), ..Edit::new(0) })
        };
        let mut w = World::new(gpu(), p, &cols);
        w.run(gpu(), &[&w.edits(gpu(), &(0..2048).map(|i| Edit { cell: i, ..first }).collect::<Vec<_>>())], &[], 128);
        if rest < 128 { assert_eq!(w.awake(gpu()), 0, "{case}: should be asleep"); }
        if case == "friction falls" { p.mats[SAND].mu = 0.3; w.set(gpu(), p); }
        (1..400).find(|_| { w.run(gpu(), &[], &[], 64); w.speeds(gpu())[128 * 8 + 64][0][SAND] > 1e-3 })
    };
    for case in ["friction falls", "weakening alone", "masked by healing"] {
        let (awake, asleep) = (first_motion(u32::MAX, case).unwrap(), first_motion(20, case).expect(case));
        println!("{case}: never-sleeping ground moves at visit {awake}, sleeping ground at {asleep}");
        assert!(asleep.abs_diff(awake) <= 2, "{case}");
    }
}

/// Snow on sliding sand rides with it: its friction could speed it up at 4.4 m/s2 and the sand only gains 1.9.
#[test]
fn snow_rides_on_sliding_sand() {
    let mut p = Params::new(256, 16, 0.1);
    p.air_c = -5.0;
    p.mats[SAND].mu = 0.1;
    let w = World::new(gpu(), p, &slab(&p, 0.3, [0.0, 0.5, 0.0, 0.0, 0.0, 0.2]));
    w.run(gpu(), &[], &[], 120);
    let v = w.speeds(gpu())[256 * 8 + 128][0];
    println!("after 1 s: sand {:.3} m/s, snow lying on it {:.3} m/s", v[SAND], v[SNOW]);
    assert!((v[SNOW] / v[SAND] - 1.0).abs() < 0.05);
}

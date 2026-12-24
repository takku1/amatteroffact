//! One solid thing on every ground. Nothing here or in the engine names a surface: only weight, area, grip and the matter below.

use matter::*;
use std::sync::OnceLock;

fn gpu() -> &'static Gpu { static G: OnceLock<Gpu> = OnceLock::new(); G.get_or_init(Gpu::new) }
fn calm() -> Params { let mut p = Params::new(64, 64, 0.1); p.air_c = -5.0; p }
fn flat(p: Params, h: [f64; LAYERS]) -> World { World::new(gpu(), p, &vec![Column { rock: units(1.0), h: h.map(units), kind: 0 }; (p.size[0] * p.size[1]) as usize]) }
fn change(w: &World, e: Edit) { let l: Vec<Edit> = (0..w.params.size[0] * w.params.size[1]).map(|i| Edit { cell: i, ..e }).collect(); w.run(gpu(), &[&w.edits(gpu(), &l)], &[], 0); }
fn frozen(m: f64) -> i32 { -(units(m) as f64 * 3.4) as i32 }
const ON: [f64; 2] = [3.2, 3.2];

/// How far a 0.3 m box of `mass` has sunk after `steps`. Mass and heat must balance to the last unit.
fn sinks(name: &str, h: [f64; LAYERS], e: Edit, mass: f32, steps: u32) -> f64 {
    let mut w = flat(calm(), h); change(&w, e);
    let top = 1.0 + h.iter().sum::<f64>(); let books = (w.mass(gpu()), w.heat_book(gpu()));
    w.place(gpu(), &[Thing::new(ON.map(|a| a as f32), top, [0.3, 0.3], mass)]);
    w.run(gpu(), &[], &[], steps);
    assert_eq!((w.mass(gpu()), w.heat_book(gpu())), books, "{name}");
    // Liquids still rock, so take the mean of the next four seconds.
    let d = top - (0..40).map(|_| { w.run(gpu(), &[], &[], 12); w.things(gpu())[0].height() }).sum::<f64>() / 40.0;
    println!("120 kg on {name}: sinks {d:.3} m"); d
}

/// The same 120 kg on eight grounds. It stands, sinks or floats by what each can bear.
#[test]
fn one_weight_on_every_ground() {
    let e = Edit::new(0); let on = |k: usize, m: f64| { let mut h = [0.0; LAYERS]; h[k] = m; h };
    let s = |name, h, e| sinks(name, h, e, 120.0, 720);
    assert!(s("rock", [0.0; 6], e).abs() < 1e-3);
    assert!(s("ice", on(WATER, 0.5), Edit { warm: frozen(0.5), ..e }).abs() < 5e-3);
    assert!(s("dry sand", on(SAND, 0.5), e).abs() < 5e-3);
    assert!(s("rubble", on(RUBBLE, 0.5), e).abs() < 5e-3);
    assert!(s("soaked sand", on(SAND, 0.5), Edit { soak: units(0.2), ..e }) > 0.1);
    assert!(s("mud", on(MUD, 0.5), e) > 0.3);
    assert!(s("snow", on(SNOW, 0.5), e) > 0.3);
    // 120 kg over 0.09 m2 is as heavy as 0.494 m of lava.
    let d = s("lava", on(LAVA, 0.8), e); assert!((d - 0.494).abs() < 0.03);
}

/// Archimedes, for three weights: afloat, a thing pushes aside its own weight of water.
#[test]
fn floats_at_its_own_weight_of_water() {
    for mass in [100.0f32, 250.0, 500.0] {
        let mut p = Params::new(128, 128, 0.1); p.rest[0] = u32::MAX;
        let mut w = flat(p, [0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
        let draft = mass as f64 / 1000.0;
        w.place(gpu(), &[Thing::new([6.4, 6.4], 2.0 - draft, [1.0, 1.0], mass)]);
        w.run(gpu(), &[], &[], 240);
        // The surface still rocks, so average. The basin has risen by what was pushed aside.
        let (mut d, mut n) = (0.0, 0.0);
        for _ in 0..120 { w.run(gpu(), &[], &[], 7); d += 2.0 - w.things(gpu())[0].height(); n += 1.0; }
        let (got, want) = (d / n, draft - draft / 163.84);
        println!("{mass} kg afloat: {got:.4} m deep, exact {want:.4}");
        assert!((got - want).abs() < 0.05 * want);
    }
}

/// On a slope it slides if its grip is less than the slope, at exactly the speed that leaves.
#[test]
fn slides_when_the_slope_beats_its_grip() {
    let p = calm();
    for (grip, want) in [(0.2f32, (0.3 - 0.2) * 9.81 * 0.5 / (1.0 + 0.3 * 0.3)), (0.4, 0.0)] {
        let cols: Vec<Column> = (0..4096).map(|i| Column { rock: units(5.0 - 0.3 * ((i % 64) as f64 + 0.5) * 0.1), h: [0; 6], kind: 0 }).collect();
        let mut w = World::new(gpu(), p, &cols);
        w.place(gpu(), &[Thing { grip, ..Thing::new([2.0, 3.2], 5.0 - 0.3 * 1.85, [0.3, 0.3], 80.0) }]);
        w.run(gpu(), &[], &[], 60);
        let t = w.things(gpu())[0];
        println!("grip {grip} on a slope of 0.3: {:.4} m/s after half a second, exact {want:.4}", t.speed[0]);
        assert!((t.speed[0] as f64 - want).abs() < 0.01 && t.speed[1].abs() < 1e-3);
    }
}

/// Pushed along on snow that floats, so that nothing touches the ground: what the push gives, thing, snow and water keep.
/// Short, because the flow of matter itself does not keep momentum exactly once waves form.
#[test]
fn what_it_pushes_pushes_back() {
    for (mass, force, steps) in [(4.0f32, 6.0f32, 60), (40.0, 60.0, 15)] {
        let mut p = Params::new(256, 256, 0.1); (p.rest[0], p.air_c, p.mats[WATER].manning) = (u32::MAX, -5.0, 0.0);
        let mut w = flat(p, [0.0, 0.0, 0.0, 0.0, 0.5, 0.4]);
        w.place(gpu(), &[Thing { push: [force, 0.0, 0.0], ..Thing::new([12.8, 12.8], 1.9, [0.6, 0.6], mass) }]);
        w.run(gpu(), &[], &[], steps);
        let (c, v, t) = (w.columns(gpu()), w.speeds(gpu()), w.things(gpu())[0]);
        let own = t.mass as f64 * t.speed[0] as f64; let mut matter = 0.0;
        for y in 0..256 { for x in 0..255 { let i = y * 256 + x; for k in [WATER, SNOW] { matter += 0.5 * metres(c[i].h[k] + c[i + 1].h[k]) * 0.01 * p.mats[k].rho as f64 * v[i][0][k] as f64; } } }
        let want = force as f64 * steps as f64 / 120.0;
        println!("{force} N on {mass} kg: thing {own:.3} + matter {matter:.3} = {:.3} kg m/s, exact {want:.3}", own + matter);
        assert!((own + matter - want).abs() < 0.01 * want && matter > 0.3 * want);
    }
}

/// Afloat or bogged down with nothing pushing it, it comes to rest. It cannot live off the matter it stands on.
#[test]
fn nothing_moves_by_itself() {
    for (name, k, mass) in [("lava", LAVA, 300.0f32), ("mud", MUD, 200.0), ("snow", SNOW, 40.0)] {
        let mut h = [0.0; LAYERS]; h[k] = 0.8; let mut w = flat(Params { rest: [u32::MAX, 1000, 100, 0], ..calm() }, h);
        w.place(gpu(), &[Thing { speed: [0.1, 0.0, 0.0], ..Thing::new([3.2, 3.2], 1.8, [0.6, 0.6], mass) }]);
        w.run(gpu(), &[], &[], 1200);
        let t = w.things(gpu())[0]; let v = t.speed[0].hypot(t.speed[1]); let far = (t.at[0] - 3.2).hypot(t.at[1] - 3.2);
        println!("left alone on {name} for 10 s: {v:.4} m/s, {far:.3} m from where it was");
        assert!(v < 0.02 && far < 0.15);
    }
}

/// Nothing is told that the ground changed. Ice that bore a weight lets it through when it melts; damp sand when it is soaked.
#[test]
fn the_same_spot_gives_way_when_it_changes() {
    let e = Edit::new(0);
    for (name, h, first, then) in [("ice, then water", [0.0, 0.0, 0.0, 0.0, 0.5, 0.0], Edit { warm: frozen(0.5), ..e }, Edit { warm: -frozen(0.5), ..e }),
        ("damp sand, then soaked", [0.0, 0.5, 0.0, 0.0, 0.0, 0.0], Edit { soak: units(0.02), ..e }, Edit { soak: units(0.18), ..e })] {
        let mut w = flat(calm(), h); change(&w, first);
        w.place(gpu(), &[Thing::new([3.2, 3.2], 1.5, [0.3, 0.3], 120.0)]);
        w.run(gpu(), &[], &[], 600);
        let (held, asleep) = (1.5 - w.things(gpu())[0].height(), w.awake(gpu()));
        change(&w, then); w.run(gpu(), &[], &[], 600);
        let gave = 1.5 - w.things(gpu())[0].height();
        println!("{name}: sinks {held:.3} m, {asleep} tiles awake; after the change {gave:.3} m");
        assert!(held < 5e-3 && asleep == 0 && gave > 0.1);
    }
}

/// A pick breaks rock by its energy: volume = energy / strength. Set down gently, the same pick breaks nothing.
#[test]
fn a_pick_chips_rock_by_its_energy() {
    let chipped = |kind: u32, speed: f32| {
        let p = calm(); let mut w = World::new(gpu(), p, &vec![Column { rock: units(1.0), h: [0; 6], kind }; 4096]); let m = w.mass(gpu());
        w.place(gpu(), &[Thing { speed: [0.0, 0.0, -speed], ..Thing::new([3.25, 3.25], 1.0, [0.02, 0.02], 2.0) }]);
        w.run(gpu(), &[], &[], 60);
        assert_eq!(w.mass(gpu()), m);
        2.0 * w.ledger(gpu()).cracked as f64 * 1e-6 * 0.01 * 1e6
    };
    let strength = |pa: f64| 4.0 * (0.84 + (1.0f64 + 0.84 * 0.84).sqrt()) * pa;
    for (kind, pa) in [(0, 1e7), (1, 3e5)] {
        let (hit, set) = (chipped(kind, 10.0), chipped(kind, 0.0)); let want = 100.0 / strength(pa) * 1e6;
        println!("rock of {pa:.0e} Pa: 100 J breaks {hit:.2} cm3, exact {want:.2}; set down gently {set:.2}");
        assert!((hit - want).abs() < 0.25 * want && set == 0.0);
    }
}

/// Lifted away, it leaves its print in damp sand and none in water, and no weight behind.
#[test]
fn footprints_stay_where_the_ground_can_hold_them() {
    let left = |k: usize, soak: f64, mass: f32| {
        let mut h = [0.0; LAYERS]; h[k] = 0.5; let mut w = flat(Params { air_c: 5.0, ..calm() }, h); change(&w, Edit { soak: units(soak), ..Edit::new(0) });
        w.place(gpu(), &[Thing::new([3.2, 3.2], 1.5, [0.5, 0.5], mass)]); w.run(gpu(), &[], &[], 240);
        let pressed = 1.5 - w.things(gpu())[0].height();
        w.place(gpu(), &[]); w.run(gpu(), &[], &[], 7200);
        assert!(w.things(gpu()).is_empty());
        let c = w.columns(gpu()); (pressed, metres(c[8 * 64 + 8].h[k] - c[32 * 64 + 32].h[k]))
    };
    let (sand, water) = (left(SAND, 0.02, 3000.0), left(WATER, 0.0, 80.0));
    println!("pressed {:.1} cm into damp sand, a minute after lifting {:.1} cm are left; in water {:.1} cm, then {:.1} cm", sand.0 * 100.0, sand.1 * 100.0, water.0 * 100.0, water.1 * 100.0);
    assert!(sand.1 > 0.5 * sand.0 && sand.0 > 0.05 && water.1.abs() < 0.01);
}

/// Tracked failing regression for STATUS open problem #13. A crate resting on snow must never leave the ground:
/// no spontaneous launches in passive resting configurations. A single 150 kg crate set down on half a metre of
/// snow currently hops metres high when the snow sloshes (metres seen; full scene exp 59 reached 22 m).
/// Magnitudes varied across investigation builds while back-to-back reruns are bit-identical, so bounds—not
/// trajectories—are asserted. Ignored until the unified contact-state investigation (P1b+P3) lands it;
/// un-ignore when it passes. Do not weaken the physics. (Dec 2026: a body-side viscous damper made it
/// pass by voiding legitimate drop energy too — sand press 38cm -> 7cm — so it was reverted; dissipation
/// must live in the matter response with a ledger entry. Residual: 239 J peak on a contact-placed crate.)
#[ignore]
#[test]
fn resting_crate_never_leaves_loose_snow() {
    let mut p = Params::new(192, 64, 0.1); p.air_c = -5.0;
    let cols: Vec<Column> = (0..192 * 64).map(|_| Column { rock: units(0.5), h: { let mut h = [0; LAYERS]; h[SNOW] = units(0.5); h }, kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    w.place(gpu(), &[Thing::new([11.2, 3.2], 1.0, [0.5, 0.5], 150.0)]);
    let books = (w.mass(gpu()), w.heat_book(gpu()));
    // Sampled every 5 steps: a hop lasts dozens of steps, so no excursion above the rise bound escapes.
    // Single-step spikes would need GPU-side max-tracking; that instrumentation is queued, not this test.
    let (mut max_up, mut max_e) = (0.0f64, 0.0f64);
    for _ in 0..240 {
        w.run(gpu(), &[], &[], 5);
        let t = w.things(gpu())[0].clone();
        max_up = max_up.max(t.height() - 1.0);
        max_e = max_e.max(0.5 * t.mass as f64 * t.speed.map(|v| (v as f64).powi(2)).iter().sum::<f64>() + t.mass as f64 * 9.81 * (t.height() - 1.0));
    }
    let end = w.things(gpu())[0].clone();
    println!("150 kg crate on 0.5 m snow for 10 s: highest rise {max_up:.3} m, peak crate energy {max_e:.0} J, resting {:.3} m at {:.2} m/s (set down at 1.00 m)",
        end.height(), end.speed[2].abs());
    assert_eq!((w.mass(gpu()), w.heat_book(gpu())), books, "books must still balance exactly");
    // Spring sag is millimetric and the crate was set down at contact: any rise past 10 cm is unjustified
    // (30x below the smallest observed launch, 10x above any spring scale).
    assert!(max_up < 0.10, "crate rose without justification: {max_up:.2} m");
    // At rest the crate holds no kinetic energy and sits in the snow, not above its start or inside the rock.
    assert!(max_e < 200.0, "crate gained unjustified energy: {max_e:.0} J (a 3 m launch is 4400 J)");
    assert!((0.50..0.95).contains(&end.height()), "crate did not come to rest in the snow: {:.3} m", end.height());
    assert!(end.speed[2].abs() < 0.5, "crate did not settle: {:.2} m/s", end.speed[2]);
}

/// A pit in bare rock is no trap: the crate falls in and rests on the floor with no gauge drift and no launch.
/// Guards the solver core while P1b reworks loose-layer bearing and support (doc 10, H1 discriminator).
#[test]
fn a_bare_rock_pit_holds_it() {
    let mut p = Params::new(64, 64, 0.1);
    let cols: Vec<Column> = (0..64 * 64).map(|_| Column { rock: units(1.0), h: [0; LAYERS], kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    let l: Vec<Edit> = (0..64 * 64).filter(|&i| { let (x, y) = (((i % 64) as f64 + 0.5) * 0.1, ((i / 64) as f64 + 0.5) * 0.1); x > 2.7 && x < 3.7 && y > 2.7 && y < 3.7 })
        .map(|cell| Edit { cell: cell as u32, rock: -units(0.3), ..Edit::new(0) }).collect();
    w.run(gpu(), &[&w.edits(gpu(), &l)], &[], 0);
    w.place(gpu(), &[Thing::new([3.2, 3.2], 1.0, [0.5, 0.5], 150.0)]);
    for _ in 0..20 { w.run(gpu(), &[], &[], 30); }
    let t = w.things(gpu())[0].clone();
    println!("150 kg crate over a 0.3 m rock pit: resting {:.3} m (floor 0.70), underside at {:.3} m, vz {:.2}", t.height(), metres(t.z), t.speed[2]);
    assert!((t.height() - 0.70).abs() < 0.02, "crate did not come to rest on the pit floor: {:.3}", t.height());
    assert!((metres(t.z) - 0.70).abs() < 0.02, "gauge drifted while the height rode: {:.3}", metres(t.z));
    assert!(t.speed[2].abs() < 0.5, "crate did not settle: {:.2}", t.speed[2]);
}

/// A step in the rock stops it.
#[test]
fn a_wall_stops_it() {
    let cols: Vec<Column> = (0..4096).map(|i| Column { rock: units(if i % 64 >= 40 { 2.0 } else { 1.0 }), h: [0; 6], kind: 0 }).collect();
    let mut w = World::new(gpu(), calm(), &cols);
    w.place(gpu(), &[Thing { push: [400.0, 0.0, 0.0], grip: 0.3, ..Thing::new([2.0, 3.2], 1.0, [0.3, 0.3], 80.0) }]);
    w.run(gpu(), &[], &[], 360);
    let t = w.things(gpu())[0];
    println!("pushed at a wall at 4.0 m: its front stops at {:.3} m, height {:.3}", t.at[0] + t.half[0], t.height());
    assert!((t.at[0] + t.half[0] - 4.0).abs() < 0.06 && (t.height() - 1.0).abs() < 1e-3);
}

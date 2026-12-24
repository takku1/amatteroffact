//! TEMPORARY contact-state probes for the P1b+P3 matrix. Deleted before merge.
use matter::*;

fn gpu() -> &'static Gpu {
    static G: std::sync::OnceLock<Gpu> = std::sync::OnceLock::new();
    G.get_or_init(Gpu::new)
}

/// Exp 1: 120 kg box resting on flat rigid rock, 20 sim-seconds. Expectation: settles within a second,
/// stays within 1 mm, gauge (z vs height) does not walk, vz decays to ~0 and stays there.
/// Exp 2: 120 kg box on half a metre of dry sand, 20 sim-seconds. Expectation: sinks centimetres as the sand
/// compacts, then rests; z tracks the compacting ground (give stays penetration-scale); vz decays, no walkaway.
#[test]
fn exp2_rest_on_deformable_sand() {
    let p = Params::new(64, 64, 0.1);
    let cols: Vec<Column> = (0..64 * 64).map(|_| Column { rock: units(1.0), h: { let mut h = [0; LAYERS]; h[SAND] = units(0.5); h }, kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    w.place(gpu(), &[Thing::new([3.2, 3.2], 1.5, [0.3, 0.3], 120.0)]);
    println!("t,height,z,give,vz,bears,ground,sand");
    for chunk in 0..40 {
        w.run(gpu(), &[], &[], 30);
        let t = w.things(gpu())[0].clone();
        let c = w.columns(gpu());
        let ci = 32 * 64 + 32;
        let top = metres(c[ci].rock) + c[ci].h.iter().map(|&h| metres(h)).sum::<f64>();
        println!("{:.2},{:.5},{:.5},{:.5},{:.4},{:.1},{:.5},{:.4}", (chunk + 1) as f64 * 0.25, t.height(), metres(t.z), t.give, t.speed[2], t.bears, top, metres(c[ci].h[SAND]));
    }
}

/// Exp 7 (footprint half): 3000 kg plate on damp sand, press only. Profiles matter pit vs reported sink.
/// Expectation to test: does the matter pit match the reported sink, or does give absorb it?
#[test]
fn exp7_footprint_press_profile() {
    let mut p = Params::new(64, 64, 0.1); p.air_c = 5.0;
    let cols: Vec<Column> = (0..64 * 64).map(|_| Column { rock: units(1.0), h: { let mut h = [0; LAYERS]; h[SAND] = units(0.5); h }, kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    let all = Edit { soak: units(0.02), ..Edit::new(0) };
    let l: Vec<Edit> = (0..4096).map(|i| Edit { cell: i, ..all }).collect();
    w.run(gpu(), &[&w.edits(gpu(), &l)], &[], 0);
    w.place(gpu(), &[Thing::new([3.2, 3.2], 1.5, [0.5, 0.5], 3000.0)]);
    println!("t,height,z,give,vz,bears,center_sand,strained,refused,paused,steps");
    for chunk in 0..16 {
        w.run(gpu(), &[], &[], 30);
        let t = w.things(gpu())[0].clone();
        let c = w.columns(gpu());
        let l = w.ledger(gpu());
        let u = w.usage(gpu());
        let ci = 32 * 64 + 32;
        let at = |x: f64, y: f64| (y / 0.1) as usize * 64 + (x / 0.1) as usize;
        println!("{:.2},{:.4},{:.4},{:.4},{:.3},{:.0},{:.4},{:.4},{},{},{},{}", (chunk + 1) as f64 * 0.25, t.height(), metres(t.z), t.give, t.speed[2], t.bears, metres(c[ci].h[SAND]), metres(c[at(2.6, 3.2)].h[SAND]), l.strained, l.refused, u.paused, u.steps);
    }
}

/// H1 pair (rim blindness): A = crate sunk 10 cm into flat snow (uniform penetration, must be supported back
/// up or rest); B = crate at grade over a 30 cm pit (floor 30 cm below, rim at grade; must fall 0.3 and rest on
/// the floor). Column tops under the crate evolve similarly; the high-point rule blinds B's floor to the rim.
/// Pre-stated: A rests near grade; B rests on the pit floor (~0.7). If B falls through the floor while its
/// reported height rides, support is driven by rim ranking, not local contact.
/// Exp 8: single crate on snow, Δv-damper tree. Is the residual vz oscillation forced by snow slosh
/// (snow moves with the crate) or a self-sustained gauge cycle (snow static, crate buzzes)?
#[test]
fn exp8_snow_slash_correlation() {
    let mut p = Params::new(192, 64, 0.1); p.air_c = -5.0;
    let cols: Vec<Column> = (0..192 * 64).map(|_| Column { rock: units(0.5), h: { let mut h = [0; LAYERS]; h[SNOW] = units(0.5); h }, kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    w.place(gpu(), &[Thing::new([11.2, 3.2], 1.0, [0.5, 0.5], 150.0)]);
    println!("t,height,z,vz,snow_c,snow_rim,bears");
    for chunk in 0..40 {
        w.run(gpu(), &[], &[], 30);
        let t = w.things(gpu())[0].clone();
        let c = w.columns(gpu());
        let at = |x: f64, y: f64| (y / 0.1) as usize * 192 + (x / 0.1) as usize;
        println!("{:.2},{:.4},{:.4},{:.3},{:.4},{:.4},{:.0}", (chunk + 1) as f64 * 0.25, t.height(), metres(t.z), t.speed[2], metres(c[at(11.2, 3.2)].h[SNOW]), metres(c[at(11.2, 2.5)].h[SNOW]), t.bears);
    }
}

/// H1 discriminator: pit in BARE rock (no loose layers). Floor cells have k==N, so rock bears with its own
/// strength and the top-layer rule cannot blind anything. Pre-stated: the crate falls 0.3 and rests on the pit
/// floor (~0.7). If it falls through bare rock, the dive is in the solver core, not the snow/strata law.
#[test]
fn h1_rock_pit() {
    let mut p = Params::new(64, 64, 0.1);
    let cols: Vec<Column> = (0..64 * 64).map(|_| Column { rock: units(1.0), h: [0; LAYERS], kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    let l: Vec<Edit> = (0..64 * 64).filter(|&i| { let (x, y) = (((i % 64) as f64 + 0.5) * 0.1, ((i / 64) as f64 + 0.5) * 0.1); x > 2.7 && x < 3.7 && y > 2.7 && y < 3.7 })
        .map(|cell| Edit { cell: cell as u32, rock: -units(0.3), ..Edit::new(0) }).collect();
    w.run(gpu(), &[&w.edits(gpu(), &l)], &[], 0);
    w.place(gpu(), &[Thing::new([3.2, 3.2], 1.0, [0.5, 0.5], 150.0)]);
    let (mut min_z, mut max_h) = (9.0f64, 0.0f64);
    for _ in 0..20 {
        w.run(gpu(), &[], &[], 30);
        let t = w.things(gpu())[0].clone();
        min_z = min_z.min(metres(t.z)); max_h = max_h.max(t.height());
    }
    let t = w.things(gpu())[0].clone();
    println!("rock-pit: min_z={min_z:.3} max_h={max_h:.3} final_h={:.3} final_z={:.3} give={:.3} vz={:.2} bears={:.0}",
        t.height(), metres(t.z), t.give, t.speed[2], t.bears);
}

/// Who drives the slosh: pit infill in snow with NO crate present. If the pit fills monotonically and stays,
/// matter is stable and the crate contact drives the oscillation (coupled). If it rings or heaves on its own,
/// the matter law itself oscillates and contact only rides it.
#[test]
fn exp9_pit_infill_no_crate() {
    let p = Params::new(64, 64, 0.1);
    let cols: Vec<Column> = (0..64 * 64).map(|_| Column { rock: units(1.0), h: { let mut h = [0; LAYERS]; h[SNOW] = units(0.5); h }, kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    let l: Vec<Edit> = (0..64 * 64).filter(|&i| { let (x, y) = (((i % 64) as f64 + 0.5) * 0.1, ((i / 64) as f64 + 0.5) * 0.1); x > 2.7 && x < 3.7 && y > 2.7 && y < 3.7 })
        .map(|cell| { let mut e = Edit::new(cell as u32); e.h[SNOW] = -units(0.4); e }).collect();
    w.run(gpu(), &[&w.edits(gpu(), &l)], &[], 0);
    println!("t,center,rim,far");
    for chunk in 0..20 {
        w.run(gpu(), &[], &[], 30);
        let c = w.columns(gpu());
        let at = |x: f64, y: f64| (y / 0.1) as usize * 64 + (x / 0.1) as usize;
        println!("{:.2},{:.4},{:.4},{:.4}", (chunk + 1) as f64 * 0.25, metres(c[at(3.2, 3.2)].h[SNOW]), metres(c[at(2.6, 3.2)].h[SNOW]), metres(c[at(0.5, 0.5)].h[SNOW]));
    }
}

/// Cohesion lever: the SAME single crate as the sinking cases, but the snow is laid down fully
/// sintered (bond 254, ~0.996) instead of fresh. Cohesive strength should carry the load with little
/// slosh. Pre-stated: max height stays under ~1.6 and the centre snow barely moves. If it still dives
/// or launches, the instability is in the contact geometry, not the snow's lack of cohesion.
#[test]
fn exp10_sintered_snow_single_crate() {
    let mut p = Params::new(64, 64, 0.1); p.air_c = -5.0;
    let cols: Vec<Column> = (0..64 * 64).map(|_| Column { rock: units(1.0), h: { let mut h = [0; LAYERS]; h[SNOW] = units(0.5); h }, kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    let l: Vec<Edit> = (0..64 * 64).map(|cell| Edit { cell: cell as u32, bond: bonded(254), ..Edit::new(0) }).collect();
    w.run(gpu(), &[&w.edits(gpu(), &l)], &[], 0);
    w.place(gpu(), &[Thing::new([3.2, 3.2], 1.0, [0.5, 0.5], 150.0)]);
    let (mut min_z, mut max_h) = (9.0f64, 0.0f64);
    let at = |x: f64, y: f64| (y / 0.1) as usize * 64 + (x / 0.1) as usize;
    println!("t,height,z,give,vz,bears,rock_c,snow_c");
    for chunk in 0..20 {
        w.run(gpu(), &[], &[], 30);
        let t = w.things(gpu())[0].clone();
        let c = w.columns(gpu());
        min_z = min_z.min(metres(t.z)); max_h = max_h.max(t.height());
        println!("{:.2},{:.3},{:.3},{:.3},{:.2},{:.0},{:.3},{:.4}", (chunk + 1) as f64 * 0.25, t.height(), metres(t.z), t.give, t.speed[2], t.bears, metres(c[at(3.2, 3.2)].rock), metres(c[at(3.2, 3.2)].h[SNOW]));
    }
    println!("sintered: min_z={min_z:.3} max_h={max_h:.3}");
}

/// Footprint retention vs timestep: replicates things.rs `left(SAND, 0.02, 3000)` press + lift +
/// relax at full and half dt. If retention is matter-rest physics, half dt changes it under ANY touch rule;
/// if it is touch setup, the rules differ at the same dt. Prints (dt_scale, pressed, left).
#[test]
fn exp11_footprint_dt_sweep() {
    for dt_scale in [1.0f32, 0.5f32] {
        let mut h = [0.0; LAYERS]; h[SAND] = 0.5;
        let mut p = Params::new(64, 64, 0.1); p.air_c = 5.0; p.dt *= dt_scale;
        let cols: Vec<Column> = (0..64 * 64).map(|_| Column { rock: units(1.0), h: h.map(units), kind: 0 }).collect();
        let mut w = World::new(gpu(), p, &cols);
        let l: Vec<Edit> = (0..64 * 64).map(|cell| Edit { cell: cell as u32, soak: units(0.02), ..Edit::new(0) }).collect();
        w.run(gpu(), &[&w.edits(gpu(), &l)], &[], 0);
        w.place(gpu(), &[Thing::new([3.2, 3.2], 1.5, [0.5, 0.5], 3000.0)]);
        let press = (240.0 / dt_scale) as u32;
        w.run(gpu(), &[], &[], press);
        let pressed = 1.5 - w.things(gpu())[0].height();
        w.place(gpu(), &[]);
        let relax = (7200.0 / dt_scale) as u32;
        w.run(gpu(), &[], &[], relax);
        let c = w.columns(gpu());
        let left = metres(c[8 * 64 + 8].h[SAND] - c[32 * 64 + 32].h[SAND]);
        println!("footprint dt/{dt_scale}: pressed={pressed:.4} left={left:.4}");
    }
}

/// Crater state at lift: radial sand profile, sand bond byte and face speeds after the 3000 kg
/// Floor-build press trace: why does the 3000 kg plate rest after 6 mm? Prints height/z/vz/bears.
#[test]
fn exp13_floor_press_trace() {
    let mut h = [0.0; LAYERS]; h[SAND] = 0.5;
    let mut p = Params::new(64, 64, 0.1); p.air_c = 5.0;
    let cols: Vec<Column> = (0..64 * 64).map(|_| Column { rock: units(1.0), h: h.map(units), kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    let l: Vec<Edit> = (0..64 * 64).map(|cell| Edit { cell: cell as u32, soak: units(0.02), ..Edit::new(0) }).collect();
    w.run(gpu(), &[&w.edits(gpu(), &l)], &[], 0);
    w.place(gpu(), &[Thing::new([3.2, 3.2], 1.5, [0.5, 0.5], 3000.0)]);
    println!("t,height,z,give,vz,bears");
    for chunk in 0..8 {
        w.run(gpu(), &[], &[], 30);
        let t = w.things(gpu())[0].clone();
        println!("{:.2},{:.4},{:.4},{:.4},{:.3},{:.0}", (chunk + 1) as f64 * 0.25, t.height(), metres(t.z), t.give, t.speed[2], t.bears);
    }
}

/// Exact replica of the ignored launch regression (150 kg crate, 192x64, rock 0.5 + fresh snow 0.5,
/// placed at the surface) with a per-chunk trace, to see the dive mechanism under the current build.
#[test]
fn exp14_launch_trace() {
    let mut p = Params::new(192, 64, 0.1); p.air_c = -5.0;
    let cols: Vec<Column> = (0..192 * 64).map(|_| Column { rock: units(0.5), h: { let mut h = [0; LAYERS]; h[SNOW] = units(0.5); h }, kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    w.place(gpu(), &[Thing::new([11.2, 3.2], 1.0, [0.5, 0.5], 150.0)]);
    println!("t,height,z,give,vz,bears,snow_c,x,y,vh");
    let mut peak = 0.0f32; let mut peakt = 0.0f64;
    for chunk in 0..40 {
        w.run(gpu(), &[], &[], 30);
        let t = w.things(gpu())[0].clone();
        let c = w.columns(gpu());
        let at = (3.0f64 / 0.1) as usize * 192 + (11.2f64 / 0.1) as usize;
        let e = 0.5f32 * 150.0 * (t.speed[0].powi(2) + t.speed[1].powi(2) + t.speed[2].powi(2)) + 150.0 * 9.81 * 0.0f32.max(t.height() as f32 - 1.0);
        if e > peak { peak = e; peakt = (chunk + 1) as f64 * 0.25; }
        println!("{:.2},{:.3},{:.3},{:.3},{:.2},{:.0},{:.4},{:.2},{:.2},{:.2}", (chunk + 1) as f64 * 0.25, t.height(), metres(t.z), t.give, t.speed[2], t.bears, metres(c[at].h[SNOW]), t.at[0], t.at[1], t.speed[0].hypot(t.speed[1]));
    }
    println!("peak={peak:.0} at t={peakt:.2}");
}

/// press, before relaxation. Run under both touch rules at full dt: identical profiles + different
/// relaxation = invisible state (velocity/bonds); different profiles = different setup.
#[test]
fn exp12_crater_state_at_lift() {
    let mut h = [0.0; LAYERS]; h[SAND] = 0.5;
    let mut p = Params::new(64, 64, 0.1); p.air_c = 5.0;
    let cols: Vec<Column> = (0..64 * 64).map(|_| Column { rock: units(1.0), h: h.map(units), kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    let l: Vec<Edit> = (0..64 * 64).map(|cell| Edit { cell: cell as u32, soak: units(0.02), ..Edit::new(0) }).collect();
    w.run(gpu(), &[&w.edits(gpu(), &l)], &[], 0);
    w.place(gpu(), &[Thing::new([3.2, 3.2], 1.5, [0.5, 0.5], 3000.0)]);
    w.run(gpu(), &[], &[], 240);
    let pressed = 1.5 - w.things(gpu())[0].height();
    let c = w.columns(gpu()); let q = w.held(gpu()); let v = w.speeds(gpu());
    let at = |dx: i32| (32 * 64 + (32 + dx) as usize);
    let mut prof = String::new();
    for dx in 0..7 {
        let i = at(dx);
        let bond = ((q[i][BOND] as u32 >> 8) & 255) as u32;
        prof.push_str(&format!(" d{dx}:h={:.4},b={bond},vx={:.2}", metres(c[i].h[SAND]), v[i][0][SAND]));
    }
    println!("at-lift pressed={pressed:.4}{prof}");
}

#[test]
fn h1_pit_vs_flat() {
    for (name, pit, z0) in [("flat-sunk", false, 0.9), ("over-pit", true, 1.0)] {
        let mut p = Params::new(64, 64, 0.1); p.air_c = -5.0;
        let cols: Vec<Column> = (0..64 * 64).map(|_| Column { rock: units(1.0), h: { let mut h = [0; LAYERS]; h[SNOW] = units(0.5); h }, kind: 0 }).collect();
        let mut w = World::new(gpu(), p, &cols);
        if pit {
            let l: Vec<Edit> = (0..64 * 64).filter(|&i| { let (x, y) = (((i % 64) as f64 + 0.5) * 0.1, ((i / 64) as f64 + 0.5) * 0.1); x > 2.7 && x < 3.7 && y > 2.7 && y < 3.7 })
                .map(|cell| Edit { cell: cell as u32, rock: -units(0.3), ..Edit::new(0) }).collect();
            w.run(gpu(), &[&w.edits(gpu(), &l)], &[], 0);
        }
        w.place(gpu(), &[Thing::new([3.2, 3.2], z0, [0.5, 0.5], 150.0)]);
        let (mut min_z, mut max_h) = (9.0f64, 0.0f64);
        for _ in 0..20 {
            w.run(gpu(), &[], &[], 30);
            let t = w.things(gpu())[0].clone();
            min_z = min_z.min(metres(t.z)); max_h = max_h.max(t.height());
        }
        let t = w.things(gpu())[0].clone();
        println!("{name}: min_z={min_z:.3} max_h={max_h:.3} final_h={:.3} final_z={:.3} give={:.3} vz={:.2}",
            t.height(), metres(t.z), t.give, t.speed[2]);
    }
}

#[test]
fn exp1_rest_on_rigid_flat() {
    let p = Params::new(64, 64, 0.1);
    let cols: Vec<Column> = (0..64 * 64).map(|_| Column { rock: units(1.0), h: [0; LAYERS], kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    w.place(gpu(), &[Thing::new([3.2, 3.2], 1.0, [0.3, 0.3], 120.0)]);
    println!("t,height,z,give,vz,bears,stiff");
    for chunk in 0..40 {
        w.run(gpu(), &[], &[], 30);
        let t = w.things(gpu())[0].clone();
        println!("{:.2},{:.5},{:.5},{:.5},{:.4},{:.1},{:.3e}", (chunk + 1) as f64 * 0.25, t.height(), metres(t.z), t.give, t.speed[2], t.bears, t.stiff);
    }
}

/// Exp 15: gauge audit of the launch residual. Same scene as the ignored regression (150 kg crate,
/// contact-placed on 0.5 m snow), sampled every 2 steps for the first 2.5 s. Prints anchor z, underside
/// height, spring give and anchor vz, so energy can be booked on one gauge (anchor: 1/2 m vz^2 + m g (z-z0))
/// versus the mixed gauge the test uses (anchor vz with underside height). If the mixed-gauge energy goes
/// positive while the anchor-gauge energy does not, the residual is gauge artifact (P3), not creation.
#[test]
fn exp15_gauge_energy_audit() {
    let mut p = Params::new(192, 64, 0.1); p.air_c = -5.0;
    let cols: Vec<Column> = (0..192 * 64).map(|_| Column { rock: units(0.5), h: { let mut h = [0; LAYERS]; h[SNOW] = units(0.5); h }, kind: 0 }).collect();
    let mut w = World::new(gpu(), p, &cols);
    w.place(gpu(), &[Thing::new([11.2, 3.2], 1.0, [0.5, 0.5], 150.0)]);
    println!("t,z,height,give,vz,bears,stiff");
    for i in 0..600 {
        w.run(gpu(), &[], &[], 2);
        let t = w.things(gpu())[0].clone();
        println!("{:.4},{:.5},{:.5},{:.5},{:.4},{:.1},{:.4e}", (i + 1) as f64 * 2.0 * p.dt as f64, metres(t.z), t.height(), t.give, t.speed[2], t.bears, t.stiff);
    }
}

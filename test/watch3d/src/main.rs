//! watch3d: non-interactive watch loops on live matter, engine only.
//!
//! Each scene is a short self-contained loop: a builder makes a fresh
//! `matter::World` from `Params` + `Column`s (+ optional `Thing` + per-step
//! `Edit` feed), the viewer steps it, draws `world.columns()` in 3D, then
//! rebuilds the same world when the loop ends. Rain, vent feed and the dam
//! release are `Edit` lists; floating is the engine's own `press` contact on
//! a `Thing` with no push. Nothing here moves matter except the engine.

use matter::*;
use std::sync::Arc;

mod catalog;
use catalog::{COLUMN_CAPS, SPECS};
use winit::event::{ElementState, Event, KeyEvent, WindowEvent};
use winit::event_loop::ControlFlow;
use winit::keyboard::{KeyCode, PhysicalKey};

const N: u32 = 64; // multiple of 16; world is N*DX metres across
const DX: f64 = 0.5; // 32 m world: big enough to read, small enough to step fast
const STEP: f32 = 1.0 / 120.0;
const STEPS_PER_FRAME: u32 = 4;
const LOOP_SECS: f32 = 24.0; // short loop, then rebuild
const LOOP_STEPS: u32 = (LOOP_SECS / STEP) as u32 / STEPS_PER_FRAME * STEPS_PER_FRAME;

/// Every live-loop scene. The first ten have digit keys; the rest are
/// reached with `N`, `--scene <id>`, or `--video <id>`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Scene {
    Dam, Heap, Seiche, Lava, Rain,
    Tsunami, Waterfall, Hourglass, DensitySweep, ZeroG,
    DrainVortex, UnderwaterJet, HydraulicJump, Sandcastle, BuriedExtract,
    CliffCollapse, Landslide, Sinkhole, SinkingShip, RollingBoulder,
    MuddyRiver, FreezingLake, MeltingIce, Meander, Coastal,
    WetSandDrying, ThinFilm, LunarG, BigDam,
}

impl Scene {
    fn all() -> [Scene; 29] {
        [Scene::Dam, Scene::Heap, Scene::Seiche, Scene::Lava, Scene::Rain,
         Scene::Tsunami, Scene::Waterfall, Scene::Hourglass, Scene::DensitySweep, Scene::ZeroG,
         Scene::DrainVortex, Scene::UnderwaterJet, Scene::HydraulicJump, Scene::Sandcastle, Scene::BuriedExtract,
         Scene::CliffCollapse, Scene::Landslide, Scene::Sinkhole, Scene::SinkingShip, Scene::RollingBoulder,
         Scene::MuddyRiver, Scene::FreezingLake, Scene::MeltingIce, Scene::Meander, Scene::Coastal,
         Scene::WetSandDrying, Scene::ThinFilm, Scene::LunarG, Scene::BigDam]
    }
    fn name(&self) -> &'static str {
        match self {
            Scene::Dam => "dam", Scene::Heap => "heap", Scene::Seiche => "seiche",
            Scene::Lava => "lava", Scene::Rain => "rain",
            Scene::Tsunami => "tsunami", Scene::Waterfall => "waterfall",
            Scene::Hourglass => "hourglass", Scene::DensitySweep => "density-sweep",
            Scene::ZeroG => "zero-g", Scene::DrainVortex => "drain-vortex",
            Scene::UnderwaterJet => "underwater-jet", Scene::HydraulicJump => "hydraulic-jump",
            Scene::Sandcastle => "sandcastle", Scene::BuriedExtract => "buried-extract",
            Scene::CliffCollapse => "cliff-collapse", Scene::Landslide => "landslide",
            Scene::Sinkhole => "sinkhole", Scene::SinkingShip => "sinking-ship",
            Scene::RollingBoulder => "rolling-boulder", Scene::MuddyRiver => "muddy-river",
            Scene::FreezingLake => "freezing-lake", Scene::MeltingIce => "melting-ice",
            Scene::Meander => "meander", Scene::Coastal => "coastal",
            Scene::WetSandDrying => "wet-sand-drying", Scene::ThinFilm => "thin-film",
            Scene::LunarG => "lunar-g", Scene::BigDam => "big-dam",
        }
    }
    fn by_id(id: &str) -> Option<Scene> {
        Scene::all().iter().find(|s| s.name() == id).copied()
    }
    fn key(&self) -> Option<KeyCode> {
        match self {
            Scene::Dam => Some(KeyCode::Digit1), Scene::Heap => Some(KeyCode::Digit2),
            Scene::Seiche => Some(KeyCode::Digit3), Scene::Lava => Some(KeyCode::Digit4),
            Scene::Rain => Some(KeyCode::Digit5), Scene::Tsunami => Some(KeyCode::Digit6),
            Scene::Waterfall => Some(KeyCode::Digit7), Scene::Hourglass => Some(KeyCode::Digit8),
            Scene::DensitySweep => Some(KeyCode::Digit9), Scene::ZeroG => Some(KeyCode::Digit0),
            _ => None,
        }
    }
}

/// What a builder returns: params, columns, floors, things placed once,
/// an optional one-shot edit list applied before step 0 (bonding, dig-out,
/// pre-chill), and an optional per-step feed (rain, lava vent).
/// `n`/`dx` are this scene's world size: most use N/DX, stress scenes more.
struct Built {
    params: Params,
    cols: Vec<Column>,
    floors: Vec<i32>,
    things: Vec<Thing>,
    once: Option<Vec<Edit>>,
    feed_each_step: Option<Vec<Edit>>,
    blurb: &'static str,
    n: u32,
    dx: f64,
}

fn floors(n: u32) -> Vec<i32> {
    vec![0; (n / SIDE) as usize * (n / SIDE) as usize]
}

fn idxn(n: u32, x: u32, y: u32) -> usize {
    (y * n + x) as usize
}

fn idx(x: u32, y: u32) -> usize {
    (y * N + x) as usize
}

fn build_dam() -> Built {
    let p = Params::new(N, N, DX as f32);
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            let mut rock = 1.0;
            // Gentle downstream fall so the bore has somewhere to go.
            rock -= (wx / (N as f64 * DX)) * 1.2;
            let mut h = [0.0; LAYERS];
            // Reservoir on the west third, 4 m deep.
            if wx < 10.0 {
                h[WATER] = 4.0;
            }
            // Sand-ridge dam at x in [10, 12]: the release removes it at step 0.
            if (10.0..12.0).contains(&wx) {
                h[SAND] = 2.0;
            }
            // Downstream sand bed to carry silt.
            if wx >= 12.0 {
                h[SAND] = 0.4;
            }
            let _ = y;
            cols.push(Column { rock: units(rock.max(0.0)), h: h.map(units), kind: 0 });
        }
    }
    // The ridge is the dam: 4 m of water behind 2 m of sand. The solver
    // overtops and washes it out; nothing removes it by hand.
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: None, blurb: "dam break over sand", n: N, dx: DX }
}

fn build_heap() -> Built {
    let p = Params::new(N, N, DX as f32);
    let cx = N as f64 * DX / 2.0;
    let cy = N as f64 * DX / 2.0;
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let (wx, wy) = (x as f64 * DX, y as f64 * DX);
            let r = ((wx - cx).hypot(wy - cy)).max(0.0);
            let h = (4.0 - r * 0.8).max(0.0); // poured cone, steeper than rest
            cols.push(Column { rock: units(0.5), h: [units(h), 0, 0, 0, 0, 0], kind: 0 });
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: None, blurb: "sand heap slumps to rest", n: N, dx: DX }
}

fn build_seiche() -> Built {
    let p = Params::new(N, N, DX as f32);
    let mut cols = Vec::with_capacity((N * N) as usize);
    for _y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            let mut water = 2.0;
            // Lift one end 0.4 m: the slosh that follows is the solver's.
            if wx < 6.0 {
                water += 0.4;
            }
            cols.push(Column { rock: units(0.0), h: [0, 0, 0, 0, units(water), 0], kind: 0 });
        }
    }
    // 40 kg crate, 0.6 m tall box: floats on contact alone, never pushed.
    let at = [N as f32 * DX as f32 / 2.0, N as f32 * DX as f32 / 2.0];
    let t = Thing::new(at, 1.6, [0.5, 0.5], 40.0).tall(0.6);
    Built { params: p, cols, floors: floors(N), things: vec![t], once: None, feed_each_step: None, blurb: "seiche + floating crate", n: N, dx: DX }
}

fn build_lava() -> Built {
    let p = Params::new(N, N, DX as f32);
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let (wx, wy) = (x as f64 * DX, y as f64 * DX);
            let cx = N as f64 * DX / 2.0;
            let cy = N as f64 * DX / 2.0;
            let r = (wx - cx).hypot(wy - cy);
            let mut h = [0.0; LAYERS];
            if wx < cx - 2.0 {
                // Cold pool on the west side.
                h[WATER] = 1.2;
            } else if r < 3.0 {
                h[LAVA] = 0.8;
            } else {
                h[SAND] = 0.3;
            }
            let _ = cy;
            cols.push(Column { rock: units(0.5), h: h.map(units), kind: 0 });
        }
    }
    // Vent: keep feeding a little lava each step through the edit path.
    let mut feed = vec![];
    let (vx, vy) = (N / 2 + 6, N / 2);
    feed.push(Edit::new(idx(vx, vy) as u32).with(LAVA, 0.0005));
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: Some(feed), blurb: "lava tongue into water", n: N, dx: DX }
}

fn build_rain() -> Built {
    let p = Params::new(N, N, DX as f32);
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for _x in 0..N {
            let wy = y as f64 * DX;
            // East-rising slope: sand over mud, rock below.
            let rock = 1.0 + wy * 0.45;
            let mut h = [0.0; LAYERS];
            h[SAND] = 0.5;
            h[MUD] = 0.4;
            cols.push(Column { rock: units(rock), h: h.map(units), kind: 0 });
        }
    }
    // Rain film every step, west half only so runoff crosses the slope.
    let mut rain = vec![];
    for y in 0..N {
        for x in 0..N / 2 {
            rain.push(Edit::new(idx(x, y) as u32).with(WATER, 0.0004));
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: Some(rain), blurb: "rain soaks a slope", n: N, dx: DX }
}

fn build_tsunami() -> Built {
    let p = Params::new(N, N, DX as f32);
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            let mut water = 3.0;
            if wx < 8.0 {
                water += 2.0; // displaced mound: the wave that follows is the solver's
            }
            cols.push(Column { rock: units(0.0), h: [0, 0, 0, 0, units(water), 0], kind: 0 });
        }
        let _ = y;
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: None, blurb: "long wave from a mound", n: N, dx: DX }
}

fn build_waterfall() -> Built {
    let p = Params::new(N, N, DX as f32);
    let c = N as f64 * DX / 2.0;
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            let (rock, water) = if wx >= c { (4.0, 0.0) } else { (0.0, 1.5) };
            let _ = y;
            cols.push(Column { rock: units(rock), h: [0, 0, 0, 0, units(water), 0], kind: 0 });
        }
    }
    // Pour onto the plateau lip; the fall and plunge pool are the engine's.
    let mut feed = vec![];
    for y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            if (c..c + 2.0).contains(&wx) {
                feed.push(Edit::new(idx(x, y) as u32).with(WATER, 0.001));
            }
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: Some(feed), blurb: "poured lip, falling sheet", n: N, dx: DX }
}

fn build_drain_vortex() -> Built {
    let p = Params::new(N, N, DX as f32);
    let cols: Vec<Column> = (0..N * N)
        .map(|_| Column { rock: units(0.0), h: [0, 0, 0, 0, units(2.5), 0], kind: 0 })
        .collect();
    // Bottom outlet: prescribed drain, response is the engine's.
    let mut feed = vec![];
    for dy in -1..=1i32 {
        for dx in -1..=1i32 {
            let (cx, cy) = ((N as i32 / 2 + dx) as u32, (N as i32 / 2 + dy) as u32);
            let mut e = Edit::new(idxn(N, cx, cy) as u32);
            // Hard drain: outruns gentle refill, so the crater (or the
            // refusal count) shows who wins the race.
            e.h[WATER] = -units(0.1);
            feed.push(e);
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: Some(feed), blurb: "pool draining out the middle", n: N, dx: DX }
}

fn build_underwater_jet() -> Built {
    let p = Params::new(N, N, DX as f32);
    let cols: Vec<Column> = (0..N * N)
        .map(|_| Column { rock: units(0.0), h: [0, 0, 0, 0, units(2.0), 0], kind: 0 })
        .collect();
    // Submerged source: prescribed inflow, plume is the engine's.
    let mut feed = vec![];
    for dy in 0..2 {
        for dx in 0..2 {
            feed.push(Edit::new(idxn(N, N / 2 + dx, N / 2 + dy) as u32).with(WATER, 0.003));
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: Some(feed), blurb: "jet into still water", n: N, dx: DX }
}

fn build_hydraulic_jump() -> Built {
    let p = Params::new(N, N, DX as f32);
    let w = N as f64 * DX;
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            let rock = 3.0 * (1.0 - wx / w);
            let water = if wx > w - 8.0 { 1.2 } else { 0.0 };
            let _ = y;
            cols.push(Column { rock: units(rock.max(0.0)), h: [0, 0, 0, 0, units(water), 0], kind: 0 });
        }
    }
    // Thin fast feed at the flume head.
    let mut feed = vec![];
    for y in 0..N {
        for x in 0..4 {
            feed.push(Edit::new(idx(x, y) as u32).with(WATER, 0.002));
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: Some(feed), blurb: "flume into a pool", n: N, dx: DX }
}

fn build_hourglass() -> Built {
    let p = Params::new(N, N, DX as f32);
    let c = N as f64 * DX / 2.0;
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let (wx, wy) = (x as f64 * DX, y as f64 * DX);
            let r = (wx - c).hypot(wy - c);
            let rock = if r <= 2.0 { 0.5 } else { (0.5 + (r - 2.0) * 0.8).min(4.0) };
            let sand = if (2.0..6.0).contains(&r) { 2.5 } else { 0.0 };
            cols.push(Column { rock: units(rock), h: [units(sand), 0, 0, 0, 0, 0], kind: 0 });
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: None, blurb: "sand through a rock neck", n: N, dx: DX }
}

fn build_sandcastle() -> Built {
    let p = Params::new(N, N, DX as f32);
    let (cx, cy) = (N / 2, N / 2);
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let in_tower = x.abs_diff(cx) <= 2 && y.abs_diff(cy) <= 2;
            let sand = if in_tower { 2.0 } else if (x as f64 * DX) < 6.0 { 0.3 } else { 0.0 };
            let water = if (x as f64 * DX) < 6.0 { 0.4 } else { 0.0 };
            cols.push(Column { rock: units(0.5), h: [units(sand), 0, 0, 0, units(water), 0], kind: 0 });
        }
    }
    // Bond the tower once; wash at its base every step. Hold or fall: engine's call.
    let mut once = vec![];
    for y in cy - 2..=cy + 2 {
        for x in cx - 2..=cx + 2 {
            let mut e = Edit::new(idx(x, y) as u32);
            e.bond = bonded(200);
            once.push(e);
        }
    }
    let mut feed = vec![];
    for y in cy - 4..=cy + 4 {
        for x in [cx - 4, cx + 4] {
            feed.push(Edit::new(idx(x, y) as u32).with(WATER, 0.0006));
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: Some(once), feed_each_step: Some(feed), blurb: "bonded tower, washed base", n: N, dx: DX }
}

fn build_buried_extract() -> Built {
    let p = Params::new(N, N, DX as f32);
    let cols: Vec<Column> = (0..N * N)
        .map(|_| Column { rock: units(0.5), h: [units(1.5), 0, 0, 0, 0, 0], kind: 0 })
        .collect();
    // Crate buried a metre down, pulled up with a steady prescribed force.
    let at = [N as f32 * DX as f32 / 2.0, N as f32 * DX as f32 / 2.0];
    let t = Thing::new(at, 1.0, [0.5, 0.5], 40.0).tall(0.6);
    let t = Thing { push: [0.0, 0.0, 800.0], ..t };
    Built { params: p, cols, floors: floors(N), things: vec![t], once: None, feed_each_step: None, blurb: "buried crate pulled out", n: N, dx: DX }
}

fn build_cliff_collapse() -> Built {
    let p = Params::new(N, N, DX as f32);
    let c = N as f64 * DX / 2.0;
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            // Vertical 5 m mud face on a 1 m rock base, sand cap: slump or stand.
            let (rock, mud, sand) = if wx >= c { (1.0, 5.0, 0.5) } else { (1.0, 0.0, 0.0) };
            let _ = y;
            cols.push(Column { rock: units(rock), h: [units(sand), units(mud), 0, 0, 0, 0], kind: 0 });
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: None, blurb: "over-steepened face", n: N, dx: DX }
}

fn build_landslide() -> Built {
    let mut p = Params::new(N, N, DX as f32);
    p.air_c = 18.0;
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for _x in 0..N {
            let wy = y as f64 * DX;
            // Steeper than rain: mud over sand on a 0.8 grade.
            let rock = 1.0 + wy * 0.8;
            cols.push(Column { rock: units(rock), h: [units(0.5), units(0.8), 0, 0, 0, 0], kind: 0 });
        }
    }
    let mut rain = vec![];
    for y in 0..N {
        for x in 0..N / 2 {
            rain.push(Edit::new(idx(x, y) as u32).with(WATER, 0.001));
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: Some(rain), blurb: "steep mud slope in storm", n: N, dx: DX }
}

fn build_sinkhole() -> Built {
    let p = Params::new(N, N, DX as f32);
    let (cx, cy) = (N / 2, N / 2);
    let cols: Vec<Column> = (0..N * N)
        .map(|_| Column { rock: units(2.0), h: [units(0.8), units(0.4), 0, 0, 0, 0], kind: 0 })
        .collect();
    // Prescribed dig-out at depth; whether the soil roof holds is the engine's.
    let mut once = vec![];
    for y in cy - 3..=cy + 3 {
        for x in cx - 3..=cx + 3 {
            let mut e = Edit::new(idx(x, y) as u32);
            e.rock = -units(1.5);
            once.push(e);
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: Some(once), feed_each_step: None, blurb: "roof over a dug void", n: N, dx: DX }
}

fn build_density_sweep() -> Built {
    let p = Params::new(N, N, DX as f32);
    let cols: Vec<Column> = (0..N * N)
        .map(|_| Column { rock: units(0.0), h: [0, 0, 0, 0, units(2.5), 0], kind: 0 })
        .collect();
    // Same box, five densities: 10/60/120/145/400 kg on 0.25 m2 displacing 0.15 m3.
    let masses = [10.0, 60.0, 120.0, 145.0, 400.0];
    let things: Vec<Thing> = masses
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let x = 8.0 + i as f32 * 4.0;
            Thing::new([x, 16.0], 2.0, [0.5, 0.5], *m).tall(0.6)
        })
        .collect();
    Built { params: p, cols, floors: floors(N), things, once: None, feed_each_step: None, blurb: "five crates, five fates", n: N, dx: DX }
}

fn build_sinking_ship() -> Built {
    let p = Params::new(N, N, DX as f32);
    let cols: Vec<Column> = (0..N * N)
        .map(|_| Column { rock: units(0.0), h: [0, 0, 0, 0, units(3.0), 0], kind: 0 })
        .collect();
    // 1 m3 box at 1500 kg: denser than water, goes down by the engine's books.
    let at = [N as f32 * DX as f32 / 2.0, N as f32 * DX as f32 / 2.0];
    let t = Thing::new(at, 2.2, [1.0, 1.0], 1500.0).tall(1.0);
    Built { params: p, cols, floors: floors(N), things: vec![t], once: None, feed_each_step: None, blurb: "overloaded hull goes down", n: N, dx: DX }
}

fn build_rolling_boulder() -> Built {
    let p = Params::new(N, N, DX as f32);
    let w = N as f64 * DX;
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            let rock = 1.0 + wx * 0.35;
            let _ = y;
            cols.push(Column { rock: units(rock), h: [0, 0, 0, 0, 0, 0], kind: 0 });
        }
    }
    // Dense crate high on the slope with a hard downhill shove: grip, slide
    // or tumble is the ground's answer, not the push's.
    let wtop = 1.0 + (w - 6.0) * 0.35;
    let t = Thing::new([(w - 6.0) as f32, 16.0], wtop, [0.6, 0.6], 300.0).tall(0.6);
    let t = Thing { push: [-2500.0, 0.0, 0.0], ..t };
    Built { params: p, cols, floors: floors(N), things: vec![t], once: None, feed_each_step: None, blurb: "dense crate down a slope", n: N, dx: DX }
}

fn build_muddy_river() -> Built {
    let p = Params::new(N, N, DX as f32);
    let w = N as f64 * DX;
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            let rock = 2.0 * (1.0 - wx / w);
            let sand = if wx < w - 6.0 { 0.3 } else { 0.0 };
            let water = if wx > w - 6.0 { 1.0 } else { 0.0 };
            let _ = y;
            cols.push(Column { rock: units(rock.max(0.0)), h: [units(sand), 0, 0, 0, units(water), 0], kind: 0 });
        }
    }
    // Laden headwaters; the fan at the flat is deposition, not staging.
    let mut feed = vec![];
    for y in 0..N {
        for x in 0..4 {
            feed.push(Edit::new(idx(x, y) as u32).with(WATER, 0.001));
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: Some(feed), blurb: "laden inflow builds a fan", n: N, dx: DX }
}

fn build_freezing_lake() -> Built {
    let mut p = Params::new(N, N, DX as f32);
    p.air_c = -15.0;
    p.sun_w = 0.0;
    let cols: Vec<Column> = (0..N * N)
        .map(|_| Column { rock: units(0.0), h: [0, 0, 0, 0, units(2.0), 0], kind: 0 })
        .collect();
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: None, blurb: "lake under a cold snap", n: N, dx: DX }
}

fn build_melting_ice() -> Built {
    let mut p = Params::new(N, N, DX as f32);
    p.air_c = 25.0;
    p.sun_w = 300.0;
    let cols: Vec<Column> = (0..N * N)
        .map(|_| Column { rock: units(0.0), h: [0, 0, 0, 0, units(2.0), 0], kind: 0 })
        .collect();
    // Pre-chill the whole lake hard below freezing in heat units, then let
    // warm air at it. Whatever melts (or doesn't) is the heat law's answer.
    let mut once = vec![];
    for i in 0..N * N {
        let mut e = Edit::new(i);
        e.warm = -7_500_000;
        once.push(e);
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: Some(once), feed_each_step: None, blurb: "ice cover under warm air", n: N, dx: DX }
}

fn build_meander() -> Built {
    let p = Params::new(N, N, DX as f32);
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for _x in 0..N {
            let wy = y as f64 * DX;
            let rock = wy * 0.15;
            cols.push(Column { rock: units(rock), h: [units(0.4), 0, 0, 0, 0, 0], kind: 0 });
        }
    }
    // Rain only on the north half; the channels it finds are the engine's.
    let mut rain = vec![];
    for y in 0..N / 2 {
        for x in 0..N {
            rain.push(Edit::new(idx(x, y) as u32).with(WATER, 0.0006));
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: Some(rain), blurb: "rain finds its channels", n: N, dx: DX }
}

fn build_coastal() -> Built {
    let p = Params::new(N, N, DX as f32);
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            let (rock, sand, water) = if wx < 16.0 {
                ((2.0 - wx * 0.15).max(0.0), 0.5, 0.0)
            } else {
                (0.0, 0.0, if wx > 24.0 { 3.3 } else { 3.0 })
            };
            let _ = y;
            cols.push(Column { rock: units(rock), h: [units(sand), 0, 0, 0, units(water), 0], kind: 0 });
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: None, blurb: "slosh against a sand beach", n: N, dx: DX }
}

fn build_wet_sand_drying() -> Built {
    let mut p = Params::new(N, N, DX as f32);
    p.air_c = 30.0;
    p.sun_w = 800.0;
    let cols: Vec<Column> = (0..N * N)
        .map(|_| Column { rock: units(0.5), h: [units(0.5), 0, 0, 0, units(0.15), 0], kind: 0 })
        .collect();
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: None, blurb: "soaked sand under hard sun", n: N, dx: DX }
}

fn build_thin_film() -> Built {
    let p = Params::new(N, N, DX as f32);
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            let _ = y;
            cols.push(Column { rock: units(wx * 0.05), h: [0, 0, 0, 0, 0, 0], kind: 0 });
        }
    }
    // A trickle at the high edge; the film's run-off is the engine's.
    let mut feed = vec![];
    for y in 0..N {
        for x in 0..2 {
            feed.push(Edit::new(idx(x, y) as u32).with(WATER, 0.0002));
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: Some(feed), blurb: "film running off a slab", n: N, dx: DX }
}

fn build_zero_g() -> Built {
    let mut p = Params::new(N, N, DX as f32);
    p.g = 0.0;
    let c = N as f64 * DX / 2.0;
    let mut cols = Vec::with_capacity((N * N) as usize);
    for y in 0..N {
        for x in 0..N {
            let wx = x as f64 * DX;
            let (rock, sand, water) = if wx < c {
                (0.0, 0.0, 2.0) // pond, west
            } else {
                let r = (wx - c - 8.0).hypot(y as f64 * DX - c);
                (0.5, (2.5 - r * 0.5).max(0.0), 0.0) // heap, east
            };
            cols.push(Column { rock: units(rock), h: [units(sand), 0, 0, 0, units(water), 0], kind: 0 });
        }
    }
    Built { params: p, cols, floors: floors(N), things: vec![], once: None, feed_each_step: None, blurb: "pond and heap, gravity off", n: N, dx: DX }
}

fn build_lunar_g() -> Built {
    let mut b = build_heap();
    b.params.g = 1.62;
    b.blurb = "same heap under lunar gravity";
    b
}

fn build_big_dam() -> Built {
    const BN: u32 = 128;
    const BDX: f64 = 0.5;
    let p = Params::new(BN, BN, BDX as f32);
    let mut cols = Vec::with_capacity((BN * BN) as usize);
    for y in 0..BN {
        for x in 0..BN {
            let wx = x as f64 * BDX;
            let rock = 1.0 - (wx / (BN as f64 * BDX)) * 1.2;
            let mut h = [0.0; LAYERS];
            if wx < 20.0 {
                h[WATER] = 4.0;
            }
            if (20.0..24.0).contains(&wx) {
                h[SAND] = 2.0;
            }
            if wx >= 24.0 {
                h[SAND] = 0.4;
            }
            let _ = y;
            cols.push(Column { rock: units(rock.max(0.0)), h: h.map(units), kind: 0 });
        }
    }
    Built { params: p, cols, floors: floors(BN), things: vec![], once: None, feed_each_step: None, blurb: "dam break, 128 wide", n: BN, dx: BDX }
}

fn build(s: Scene) -> Built {
    match s {
        Scene::Dam => build_dam(),
        Scene::Heap => build_heap(),
        Scene::Seiche => build_seiche(),
        Scene::Lava => build_lava(),
        Scene::Rain => build_rain(),
        Scene::Tsunami => build_tsunami(),
        Scene::Waterfall => build_waterfall(),
        Scene::Hourglass => build_hourglass(),
        Scene::DensitySweep => build_density_sweep(),
        Scene::ZeroG => build_zero_g(),
        Scene::DrainVortex => build_drain_vortex(),
        Scene::UnderwaterJet => build_underwater_jet(),
        Scene::HydraulicJump => build_hydraulic_jump(),
        Scene::Sandcastle => build_sandcastle(),
        Scene::BuriedExtract => build_buried_extract(),
        Scene::CliffCollapse => build_cliff_collapse(),
        Scene::Landslide => build_landslide(),
        Scene::Sinkhole => build_sinkhole(),
        Scene::SinkingShip => build_sinking_ship(),
        Scene::RollingBoulder => build_rolling_boulder(),
        Scene::MuddyRiver => build_muddy_river(),
        Scene::FreezingLake => build_freezing_lake(),
        Scene::MeltingIce => build_melting_ice(),
        Scene::Meander => build_meander(),
        Scene::Coastal => build_coastal(),
        Scene::WetSandDrying => build_wet_sand_drying(),
        Scene::ThinFilm => build_thin_film(),
        Scene::LunarG => build_lunar_g(),
        Scene::BigDam => build_big_dam(),
    }
}

/// Fresh world for a scene: one-shot edits first (bonding, dig-out,
/// pre-chill), then things, then the per-step feed list.
fn start_world(gpu: &Gpu, b: &Built) -> (World, Option<Edits>) {
    let mut w = World::raised(gpu, b.params, &b.floors, &b.cols);
    if let Some(o) = &b.once {
        let e = w.edits(gpu, o);
        w.run(gpu, &[&e], &[], 1);
    }
    if !b.things.is_empty() {
        w.place(gpu, &b.things);
    }
    let feed = b.feed_each_step.as_ref().map(|f| w.edits(gpu, f));
    (w, feed)
}

// ---- run folders: runs/<scene>/run-<n>/record.json + series.csv ----

fn next_run_dir(scene: Scene) -> std::path::PathBuf {
    let base = std::path::PathBuf::from(format!("runs/{}", scene.name()));
    std::fs::create_dir_all(&base).ok();
    let n = std::fs::read_dir(&base).map(|r| r.count()).unwrap_or(0);
    let dir = base.join(format!("run-{}", n + 1));
    std::fs::create_dir_all(&dir).ok();
    dir
}

fn write_record(dir: &std::path::Path, scene: Scene, blurb: &str, m0: i128, m1: i128, steps: u32, refused: i64) {
    let json = format!(
        "{{\n  \"scene\": \"{}\",\n  \"blurb\": \"{}\",\n  \"world\": \"N={} DX={}\",\n  \"steps\": {},\n  \"mass_start\": {},\n  \"mass_end\": {},\n  \"refused_edits\": {},\n  \"engine\": \"matter::World only\"\n}}\n",
        scene.name(), blurb, N, DX, steps, m0, m1, refused
    );
    std::fs::write(dir.join("record.json"), json).ok();
    if std::fs::metadata(dir.join("series.csv")).is_err() {
        std::fs::write(dir.join("series.csv"), "step,awake,mass,warm,hot\n").ok();
    }
}

fn log_series(dir: &std::path::Path, step: u32, awake: u32, mass: i128, warm: i64, hot: i64) {
    use std::fmt::Write as _;
    let mut s = String::new();
    let _ = writeln!(s, "{},{},{},{},{}", step, awake, mass, warm, hot);
    use std::io::Write as _;
    std::fs::OpenOptions::new().create(true).append(true).open(dir.join("series.csv")).map(|mut f| f.write_all(s.as_bytes())).ok();
}

// ---- minimal 3D: terrain + water from columns, nothing else ----

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vert {
    pos: [f32; 3],
    nrm: [f32; 3],
    col: [f32; 3],
}

const SHADER: &str = r#"
struct U { vp: mat4x4<f32>, eye: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VIn { @location(0) pos: vec3<f32>, @location(1) nrm: vec3<f32>, @location(2) col: vec3<f32> };
struct VOut { @builtin(position) p: vec4<f32>, @location(0) c: vec3<f32>, @location(1) n: vec3<f32>, @location(2) at: vec3<f32>, @location(3) far: f32 };
const DEEP = vec3<f32>(0.03, 0.17, 0.24);
const SKY = vec3<f32>(0.45, 0.62, 0.78);
const ABSORB = vec3<f32>(0.33, 0.068, 0.042);
@vertex fn vs(v: VIn) -> VOut {
    var o: VOut;
    o.p = u.vp * vec4<f32>(v.pos, 1.0);
    o.c = v.col; o.n = v.nrm; o.at = v.pos; o.far = o.p.w;
    return o;
}
fn through(c: vec3<f32>, far: f32) -> vec3<f32> { return c * exp(-ABSORB * far) + DEEP * (1.0 - exp(-0.12 * far)); }
@fragment fn fs(v: VOut) -> @location(0) vec4<f32> {
    let l = normalize(vec3<f32>(0.5, 0.75, 0.35));
    let d = clamp(dot(normalize(v.n), l), 0.35, 1.05);
    return vec4<f32>(select(v.c * d, through(v.c * d, v.far), u.eye.w > 0.5), 1.0);
}
@fragment fn water(v: VOut) -> @location(0) vec4<f32> {
    if v.c.x < 0.01 { discard; }
    let look = normalize(v.at - u.eye.xyz); var n = normalize(v.n);
    if u.eye.w > 0.5 {
        let up = clamp(dot(look, n), 0.0, 1.0); let bend = 1.33 * 1.33 * (1.0 - up * up);
        let sky = smoothstep(1.05, 0.85, bend);
        return vec4<f32>(through(mix(DEEP * 1.3, SKY, sky), v.far), mix(0.95, 0.6, sky));
    }
    let up = clamp(-dot(look, n), 0.02, 1.0); let mirror = 0.02 + 0.98 * pow(1.0 - up, 5.0);
    let slant = v.c.x / sqrt(1.0 - (1.0 - up * up) / 1.77);
    let murk = 1.0 - exp(-0.35 * slant);
    let sun = normalize(vec3<f32>(0.5, 0.75, 0.35)); let glint = pow(clamp(dot(reflect(look, n), sun), 0.0, 1.0), 200.0);
    let a = mix(murk, 1.0, mirror);
    return vec4<f32>(mix(DEEP * 1.6, SKY, mirror / max(a, 0.01)) + glint, clamp(a + glint, 0.0, 1.0));
}
"#;

fn norm3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
    [v[0] / l, v[1] / l, v[2] / l]
}

fn mat_mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut o = [0.0; 16];
    for i in 0..4 {
        for j in 0..4 {
            o[i + j * 4] = (0..4).map(|k| a[i + k * 4] * b[k + j * 4]).sum();
        }
    }
    o
}

fn perspective(fovy: f32, aspect: f32, near: f32, far: f32) -> [f32; 16] {
    let f = 1.0 / (fovy / 2.0).tan();
    [f / aspect, 0.0, 0.0, 0.0, 0.0, f, 0.0, 0.0, 0.0, 0.0, far / (near - far), -1.0, 0.0, 0.0, near * far / (near - far), 0.0]
}

fn look_at(eye: [f32; 3], target: [f32; 3], up: [f32; 3]) -> [f32; 16] {
    let z = norm3([eye[0] - target[0], eye[1] - target[1], eye[2] - target[2]]);
    let x = norm3([up[1] * z[2] - up[2] * z[1], up[2] * z[0] - up[0] * z[2], up[0] * z[1] - up[1] * z[0]]);
    let y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
    [x[0], y[0], z[0], 0.0, x[1], y[1], z[1], 0.0, x[2], y[2], z[2], 0.0,
     -(x[0] * eye[0] + x[1] * eye[1] + x[2] * eye[2]),
     -(y[0] * eye[0] + y[1] * eye[1] + y[2] * eye[2]),
     -(z[0] * eye[0] + z[1] * eye[1] + z[2] * eye[2]), 1.0]
}

fn paint(c: &Column) -> [f32; 3] {
    let m = |u: i32| metres(u) as f32;
    let mut rgb = (95.0, 92.0, 95.0);
    let over = |rgb: &mut (f32, f32, f32), ink: [f32; 3], a: f32| {
        rgb.0 += (ink[0] - rgb.0) * a;
        rgb.1 += (ink[1] - rgb.1) * a;
        rgb.2 += (ink[2] - rgb.2) * a;
    };
    over(&mut rgb, [135.0, 120.0, 110.0], (m(c.h[RUBBLE]) / 0.05).min(1.0));
    over(&mut rgb, [222.0, 196.0, 135.0], (m(c.h[SAND]) / 0.03).min(1.0));
    over(&mut rgb, [98.0, 70.0, 45.0], (m(c.h[MUD]) / 0.03).min(1.0));
    over(&mut rgb, [230.0, 90.0, 25.0], (m(c.h[LAVA]) / 0.02).min(1.0));
    over(&mut rgb, [245.0, 248.0, 255.0], (m(c.h[SNOW]) / 0.05).min(1.0));
    [rgb.0 / 255.0, rgb.1 / 255.0, rgb.2 / 255.0]
}

fn terrain_verts(cols: &[Column], n: u32, dx: f64) -> Vec<Vert> {
    let w = n as usize;
    let top = |x: usize, y: usize| {
        let c = &cols[y.min(w - 1) * w + x.min(w - 1)];
        metres(c.rock + c.h.iter().sum::<i32>() - c.h[WATER]) as f32
    };
    let mut v = Vec::with_capacity((w + 1) * (w + 1));
    for y in 0..=w {
        for x in 0..=w {
            let h = (top(x, y) + top(x.saturating_sub(1), y) + top(x, y.saturating_sub(1)) + top(x.saturating_sub(1), y.saturating_sub(1))) / 4.0;
            let ddx = top(x.min(w - 1), y.min(w - 1)) - top(x.saturating_sub(1), y.min(w - 1));
            let ddy = top(x.min(w - 1), y.min(w - 1)) - top(x.min(w - 1), y.saturating_sub(1));
            let n = norm3([-ddx / dx as f32, 1.0, -ddy / dx as f32]);
            let c = &cols[y.min(w - 1) * w + x.min(w - 1)];
            let base = paint(c);
            let steep = ((0.72 - n[1]) / 0.3).clamp(0.0, 1.0) * 0.85;
            let col = [base[0] * (1.0 - steep) + 0.36 * steep, base[1] * (1.0 - steep) + 0.31 * steep, base[2] * (1.0 - steep) + 0.27 * steep];
            v.push(Vert { pos: [x as f32 * dx as f32, h, y as f32 * dx as f32], nrm: [n[0], n[1], n[2]], col });
        }
    }
    v
}

fn water_verts(cols: &[Column], n: u32, dx: f64) -> Vec<Vert> {
    let w = n as usize;
    let mut v = Vec::with_capacity((w + 1) * (w + 1));
    for y in 0..=w {
        for x in 0..=w {
            let (mut n, mut level, mut deep) = (0.0f32, 0.0f32, 0.0f32);
            let mut ground = 0.0f32;
            for (a, b) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1)] {
                let c = &cols[(y + b).saturating_sub(1).min(w - 1) * w + (x + a).saturating_sub(1).min(w - 1)];
                let d = metres(c.h[WATER]) as f32;
                let top = metres(c.rock + c.h.iter().sum::<i32>()) as f32;
                ground = ground.max(top - d);
                if d > 0.01 {
                    n += 1.0;
                    level += top;
                    deep += d;
                }
            }
            let h = if n > 0.0 { level / n } else { ground };
            v.push(Vert { pos: [x as f32 * dx as f32, h, y as f32 * dx as f32], nrm: [0.0, 1.0, 0.0], col: [deep / 4.0, 0.0, 0.0] });
        }
    }
    v
}

/// One axis-aligned box as a mesh (y-up), no culling. Draws a `Thing` crate.
fn push_box(v: &mut Vec<Vert>, idx: &mut Vec<u32>, x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32, col: [f32; 3]) {
    let c = [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]];
    let faces: [([usize; 4], [f32; 3]); 6] = [
        ([0, 1, 5, 4], [0.0, -1.0, 0.0]), ([3, 7, 6, 2], [0.0, 1.0, 0.0]),
        ([0, 4, 7, 3], [-1.0, 0.0, 0.0]), ([1, 2, 6, 5], [1.0, 0.0, 0.0]),
        ([0, 3, 2, 1], [0.0, 0.0, -1.0]), ([4, 5, 6, 7], [0.0, 0.0, 1.0]),
    ];
    for (q, n) in faces {
        let b = v.len() as u32;
        for &ci in &q {
            v.push(Vert { pos: c[ci], nrm: n, col });
        }
        idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
}

/// Mesh for one floating crate: box from its underside up by its height.
fn crate_verts(t: &Thing) -> (Vec<Vert>, Vec<u32>) {
    let (x0, x1) = (t.at[0] - t.half[0], t.at[0] + t.half[0]);
    let (z0, z1) = (t.at[1] - t.half[1], t.at[1] + t.half[1]);
    let (y0, y1) = (t.height() as f32, t.height() as f32 + t.tall);
    let mut v = Vec::with_capacity(24);
    let mut idx = Vec::with_capacity(36);
    push_box(&mut v, &mut idx, x0, x1, y0, y1, z0, z1, [0.72, 0.55, 0.3]);
    (v, idx)
}

fn grid_indices(n: u32) -> Vec<u32> {
    let w = n as usize;
    let mut idx = Vec::with_capacity(w * w * 6);
    for y in 0..w {
        for x in 0..w {
            let a = (y * (w + 1) + x) as u32;
            let b = a + 1;
            let c = a + (w + 1) as u32;
            let d = c + 1;
            idx.extend([a, c, b, b, c, d]);
        }
    }
    idx
}

/// Best fixed camera per scene, tuned for the video path: (eye, target).
/// `c` is the world centre; heights are metres.
fn best_view(scene: Scene, n: u32, dx: f64) -> ([f32; 3], [f32; 3]) {
    let c = n as f32 * dx as f32 / 2.0;
    match scene {
        // Dam runs west->east: three-quarter view of the ridge from the southwest.
        Scene::Dam => ([4.0, 8.5, -7.0], [12.0, 0.5, 13.0]),
        // Heap: three-quarter view to read the cone profile.
        Scene::Heap => ([c + 13.0, 9.0, c + 13.0], [c, 0.5, c]),
        // Seiche: elevated three-quarter view so the slosh and crate read.
        Scene::Seiche => ([c - 10.0, 9.0, c - 10.0], [c, 1.0, c]),
        // Lava meets water at centre-west: overhead three-quarter.
        Scene::Lava => ([c - 4.0, 14.0, c + 12.0], [c - 2.0, 0.5, c]),
        // Rain slope falls north->south: high three-quarter view of slope + pond.
        Scene::Rain => ([c, 17.0, -9.0], [c, 4.0, 15.0]),
        Scene::Tsunami => ([c - 12.0, 8.0, c], [c, 1.0, c]),
        Scene::Waterfall => ([c - 10.0, 10.0, c - 12.0], [c + 2.0, 2.0, c]),
        Scene::DrainVortex => ([c - 14.0, 4.5, c], [c, 1.5, c]),
        Scene::UnderwaterJet => ([c - 12.0, 5.0, c - 6.0], [c, 1.0, c]),
        Scene::HydraulicJump => ([c, 7.0, c - 12.0], [c + 2.0, 0.5, c]),
        Scene::Hourglass => ([c + 10.0, 8.0, c + 10.0], [c, 1.0, c]),
        Scene::Sandcastle => ([c + 9.0, 7.0, c + 9.0], [c, 0.5, c]),
        Scene::BuriedExtract => ([c + 8.0, 7.0, c + 8.0], [c, 0.5, c]),
        Scene::CliffCollapse => ([c - 14.0, 12.0, c - 10.0], [c + 4.0, 1.0, c + 2.0]),
        Scene::Landslide => ([c, 17.0, -9.0], [c, 4.0, 15.0]),
        Scene::Sinkhole => ([c, 15.0, c + 7.0], [c, 0.0, c]),
        Scene::DensitySweep => ([c - 10.0, 9.0, c - 10.0], [c, 1.0, c]),
        Scene::SinkingShip => ([c - 9.0, 8.0, c + 9.0], [c, 1.0, c]),
        Scene::RollingBoulder => ([c, 10.0, c - 16.0], [c, 2.0, c]),
        Scene::MuddyRiver => ([c, 14.0, c - 12.0], [c, 1.0, c + 4.0]),
        Scene::FreezingLake => ([c - 9.0, 8.0, c - 9.0], [c, 1.0, c]),
        Scene::MeltingIce => ([c - 9.0, 8.0, c - 9.0], [c, 1.0, c]),
        Scene::Meander => ([c, 16.0, c - 10.0], [c, 2.0, c + 4.0]),
        Scene::Coastal => ([c - 10.0, 10.0, c - 10.0], [c + 2.0, 1.5, c]),
        Scene::WetSandDrying => ([c + 9.0, 8.0, c + 9.0], [c, 0.3, c]),
        Scene::ThinFilm => ([c - 8.0, 4.0, c - 8.0], [c, 0.2, c]),
        Scene::LunarG => ([c + 13.0, 9.0, c + 13.0], [c, 0.5, c]),
        Scene::BigDam => ([c - 20.0, 14.0, c - 16.0], [c + 4.0, 1.0, c]),
        Scene::ZeroG => ([c - 10.0, 10.0, c - 10.0], [c, 1.0, c]),
    }
}

/// The full lab catalog: every experiment grouped by category, with the
/// column backend's verdict. Unsupported entries name what is missing.
fn list_catalog() {
    let mut cat = "";
    let (mut run, mut held) = (0, 0);
    for spec in SPECS {
        if spec.cat != cat {
            cat = spec.cat;
            println!("\n## {cat}");
        }
        if catalog::supported(spec) {
            run += 1;
            println!("  [run] {:16} {}", spec.watch.unwrap_or("?"), spec.name);
        } else {
            held += 1;
            let why: Vec<String> = catalog::missing(spec).iter().map(|c| format!("{c:?}")).collect();
            println!("  [---] {:16} {}   (needs {})", spec.id, spec.name, why.join("+"));
        }
    }
    println!("\n{run} runnable on columns, {held} specified-but-unsupported");
    let _ = COLUMN_CAPS;
}

fn smoke() {
    let gpu = Gpu::new();
    println!("gpu: {}", gpu.name);
    let mut queue: Vec<Scene> = vec![];
    let mut held_back = 0;
    for spec in SPECS {
        match spec.watch.and_then(Scene::by_id) {
            Some(s) if !queue.contains(&s) => queue.push(s),
            None => held_back += 1,
            _ => {}
        }
    }
    let mut ran = 0;
    for s in queue {
        ran += 1;
        let b = build(s);
        let (w, feed) = start_world(&gpu, &b);
        let m0 = w.mass(&gpu);
        let t0 = std::time::Instant::now();
        match &feed {
            Some(f) => w.run(&gpu, &[], &[f], 240),
            None => w.run(&gpu, &[], &[], 240),
        }
        let ms = t0.elapsed().as_secs_f64() * 1e3 / 240.0;
        let l = w.ledger(&gpu);
        println!(
            "{:6} 2 s headless: step {ms:.3} ms, awake {}, mass {} (was {m0}), refused {}",
            s.name(), w.awake(&gpu), w.mass(&gpu), l.refused
        );
    }
    println!("watch3d smoke: {ran} ran, {held_back} specified-but-unsupported (see --list)");
}

/// Headless video frames: one PNG sequence per scene from its best angle.
/// `runs/<scene>/run-<n>/shots/frame-XXXX.png` + record.json + series.csv.
/// Stitch with: ffmpeg -framerate 30 -i frame-%04d.png -c:v libx264 out.mp4
fn video(frames: u32, every: u32) {
    use wgpu::util::DeviceExt;
    const W: u32 = 960;
    const H: u32 = 600;
    let only = std::env::args().skip_while(|a| a != "--video").nth(1);
    let list: Vec<Scene> = match only.as_deref() {
        Some(id) => Scene::by_id(id).map(|s| vec![s]).unwrap_or_else(|| { eprintln!("unknown scene '{id}'; see --list"); vec![] }),
        None => Scene::all().to_vec(),
    };
    let gpu = Gpu::new();
    let (d, q) = (&gpu.device, &gpu.queue);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let module = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("watch3d"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
    let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        }],
    });
    let pipe_layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&layout], push_constant_ranges: &[] });
    let vlayout = wgpu::VertexBufferLayout {
        array_stride: 36, step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 12, shader_location: 1 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 24, shader_location: 2 },
        ],
    };
    let pipe = |fs: &str, solid: bool| d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None, layout: Some(&pipe_layout),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), buffers: &[vlayout.clone()], compilation_options: Default::default() },
        primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth24Plus, depth_write_enabled: solid,
            depth_compare: wgpu::CompareFunction::Less, stencil: Default::default(), bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module, entry_point: Some(fs), compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format, blend: Some(if solid { wgpu::BlendState::REPLACE } else { wgpu::BlendState::ALPHA_BLENDING }), write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview: None, cache: None,
    });
    let (solid, water) = (pipe("fs", true), pipe("water", false));
    for s in list {
        let b = build(s);
        let (wn, wdx) = (b.n, b.dx);
        let ti = grid_indices(wn);
        let terrain_i = d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&ti), usage: wgpu::BufferUsages::INDEX });
        let (world, feed) = start_world(&gpu, &b);
        let dir = next_run_dir(s);
        std::fs::create_dir_all(dir.join("shots")).ok();
        // Header first: the frame loop below only appends.
        std::fs::write(dir.join("series.csv"), "step,awake,mass\n").ok();
        if !b.things.is_empty() {
            std::fs::write(dir.join("things.csv"), "step,thing,at_x,at_y,z,bears\n").ok();
        }
        // Header first: the frame loop below only appends.
        std::fs::write(dir.join("series.csv"), "step,awake,mass,warm,hot\n").ok();
        let m0 = world.mass(&gpu);
        let (eye, target) = best_view(s, wn, wdx);
        let aspect = W as f32 / H as f32;
        let vp = mat_mul(&perspective(1.0, aspect, 0.05, 300.0), &look_at(eye, target, [0.0, 1.0, 0.0]));
        for f in 0..frames {
            match &feed {
                Some(e) => world.run(&gpu, &[], &[e], every),
                None => world.run(&gpu, &[], &[], every),
            }
            let cols = world.columns(&gpu);
            let held = world.held(&gpu);
            let (mut warm, mut hot) = (0i64, 0i64);
            for h in &held {
                warm += h[WARM] as i64;
                hot += h[HOT] as i64;
            }
            let n = held.len().max(1) as i64;
            log_series(&dir, f * every, world.awake(&gpu), world.mass(&gpu), warm / n, hot / n);
            if !b.things.is_empty() {
                use std::io::Write as _;
                if let Ok(mut tf) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("things.csv")) {
                    for (ti, t) in world.things(&gpu).iter().enumerate() {
                        let _ = writeln!(tf, "{},{},{:.3},{:.3},{:.3},{:.0}", f * every, ti, t.at[0], t.at[1], t.height(), t.bears);
                    }
                }
            }
            let tv = terrain_verts(&cols, wn, wdx);
            let wv = water_verts(&cols, wn, wdx);
            let terrain_v = d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&tv), usage: wgpu::BufferUsages::VERTEX });
            let water_v = d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&wv), usage: wgpu::BufferUsages::VERTEX });
            let mut u = vp.to_vec();
            u.extend([eye[0], eye[1], eye[2], 0.0]);
            let ub = d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&u), usage: wgpu::BufferUsages::UNIFORM });
            let bind = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: ub.as_entire_binding() }] });
            let size = wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 };
            let make = |fmt, usage| d.create_texture(&wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: fmt, usage, view_formats: &[] });
            let pic = make(format, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
            let depth = make(wgpu::TextureFormat::Depth24Plus, wgpu::TextureUsages::RENDER_ATTACHMENT);
            let (pv, dv) = (pic.create_view(&Default::default()), depth.create_view(&Default::default()));
            // The crate, if the scene has one: drawn from the engine's own
            // `Thing` position, read back after the steps above.
            let crate_mesh: Option<(wgpu::Buffer, wgpu::Buffer)> = world.things(&gpu).first().map(|t| {
                let (cv, ci) = crate_verts(t);
                (
                    d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&cv), usage: wgpu::BufferUsages::VERTEX }),
                    d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&ci), usage: wgpu::BufferUsages::INDEX }),
                )
            });
            let mut e = d.create_command_encoder(&Default::default());
            {
                let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &pv, resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.02, g: 0.03, b: 0.05, a: 1.0 }), store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &dv,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None, occlusion_query_set: None,
                });
                pass.set_pipeline(&solid);
                pass.set_bind_group(0, &bind, &[]);
                pass.set_vertex_buffer(0, terrain_v.slice(..));
                pass.set_index_buffer(terrain_i.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..ti.len() as u32, 0, 0..1);
                if let Some((cv, ci)) = &crate_mesh {
                    pass.set_vertex_buffer(0, cv.slice(..));
                    pass.set_index_buffer(ci.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..36, 0, 0..1);
                }
            }
            {
                let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &pv, resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &dv,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None, occlusion_query_set: None,
                });
                pass.set_pipeline(&water);
                pass.set_bind_group(0, &bind, &[]);
                pass.set_vertex_buffer(0, water_v.slice(..));
                pass.set_index_buffer(terrain_i.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..ti.len() as u32, 0, 0..1);
            }
            let row = (W * 4).next_multiple_of(256);
            let out = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * H) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
            e.copy_texture_to_buffer(pic.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &out, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, size);
            q.submit([e.finish()]);
            out.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
            d.poll(wgpu::Maintain::Wait);
            let data = out.slice(..).get_mapped_range();
            let px: Vec<u8> = data.chunks(row as usize).flat_map(|r| r[..W as usize * 4].to_vec()).collect();
            drop(data);
            image::RgbaImage::from_raw(W, H, px).unwrap().save(dir.join(format!("shots/frame-{f:04}.png"))).unwrap();
        }
        let m1 = world.mass(&gpu);
        let refused = world.ledger(&gpu).refused;
        write_record(&dir, s, b.blurb, m0, m1, frames * every, refused);
        // Which numerical clamps acted, and how much matter they held back.
        {
            use std::fmt::Write as _;
            let mut t = String::from("limit | times | held_back\n");
            for l in world.limits(&gpu) {
                let _ = writeln!(t, "{} | {} | {:.6} {}", l.name, l.times, l.amount, l.unit);
            }
            std::fs::write(dir.join("limits.txt"), t).ok();
        }
        println!("{}: {} frames in {}/shots (mass {} -> {})", s.name(), frames, dir.display(), m0, m1);
    }
}

fn main() {
    if std::env::args().any(|a| a == "--list") {
        return list_catalog();
    }
    if std::env::args().any(|a| a == "--smoke") {
        return smoke();
    }
    if std::env::args().any(|a| a == "--video") {
        return video(240, 8); // 240 frames x 8 steps = 16 s of matter per scene
    }
    let arg_scene = std::env::args().skip_while(|a| a != "--scene").nth(1);
    let mut scene = arg_scene.as_deref().and_then(Scene::by_id).unwrap_or(Scene::Dam);
    let event_loop = winit::event_loop::EventLoop::new().expect("event loop");
    let window = Arc::new(
        winit::window::WindowBuilder::new()
            .with_title("watch3d — live matter loops")
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0))
            .build(&event_loop)
            .expect("window"),
    );
    let gpu = Gpu::new();
    let mut built = build(scene);
    let (mut world, mut feed) = start_world(&gpu, &built);
    let mut dir = next_run_dir(scene);
    let m0 = world.mass(&gpu);
    write_record(&dir, scene, built.blurb, m0, m0, 0, 0);

    // Minimal live viewer: same terrain+water picture, slow auto-orbit.
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
    let surface = instance.create_surface(window.clone()).expect("surface");
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: Some(&surface), force_fallback_adapter: false,
    }))
    .expect("adapter");
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default(), None)).expect("device");
    let caps = surface.get_capabilities(&adapter);
    let mut config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT, format: caps.formats[0],
        width: 1280, height: 800, present_mode: wgpu::PresentMode::AutoVsync,
        alpha_mode: caps.alpha_modes[0], view_formats: vec![], desired_maximum_frame_latency: 2,
    };
    surface.configure(&device, &config);
    let depth_fmt = wgpu::TextureFormat::Depth24Plus;
    let mut depth = device.create_texture(&wgpu::TextureDescriptor {
        label: None, size: wgpu::Extent3d { width: config.width, height: config.height, depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: depth_fmt, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[],
    }).create_view(&Default::default());
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        }],
    });
    let pipe_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&layout], push_constant_ranges: &[] });
    let vlayout = wgpu::VertexBufferLayout {
        array_stride: 36, step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 12, shader_location: 1 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 24, shader_location: 2 },
        ],
    };
    let mkpipe = |fs: &str, solid: bool| device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None, layout: Some(&pipe_layout),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), buffers: &[vlayout.clone()], compilation_options: Default::default() },
        primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
        depth_stencil: Some(wgpu::DepthStencilState { format: depth_fmt, depth_write_enabled: solid, depth_compare: wgpu::CompareFunction::Less, stencil: Default::default(), bias: Default::default() }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module, entry_point: Some(fs), compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format: config.format, blend: Some(if solid { wgpu::BlendState::REPLACE } else { wgpu::BlendState::ALPHA_BLENDING }), write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview: None, cache: None,
    });
    let (solid_pipe, water_pipe) = (mkpipe("fs", true), mkpipe("water", false));
    let uniform = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 80, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }] });
    let usage = wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST;
    let terrain_v = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (129 * 129 * 36) as u64, usage, mapped_at_creation: false });
    let water_v = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (129 * 129 * 36) as u64, usage, mapped_at_creation: false });
    let crate_v = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (24 * 36) as u64, usage, mapped_at_creation: false });
    let crate_i = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 36 * 4, usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let mut gi = grid_indices(built.n);
    use wgpu::util::DeviceExt;
    let mut terrain_i = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&gi), usage: wgpu::BufferUsages::INDEX });
    let mut step: u32 = 0;
    let mut yaw = 0.0f32;
    let mut frame: u64 = 0;
    let _ = event_loop.run(move |event, elwt| {
        match event {
            Event::Resumed => elwt.set_control_flow(ControlFlow::Poll),
            Event::NewEvents(_) => window.request_redraw(),
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => elwt.exit(),
                WindowEvent::Resized(s) => {
                    config.width = s.width.max(1);
                    config.height = s.height.max(1);
                    surface.configure(&device, &config);
                    depth = device.create_texture(&wgpu::TextureDescriptor {
                        label: None, size: wgpu::Extent3d { width: config.width, height: config.height, depth_or_array_layers: 1 },
                        mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: depth_fmt, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[],
                    }).create_view(&Default::default());
                }
                WindowEvent::KeyboardInput { event: KeyEvent { physical_key: PhysicalKey::Code(code), state: ElementState::Pressed, .. }, .. } => {
                    let next = if code == KeyCode::KeyN {
                        Some(Scene::all()[(Scene::all().iter().position(|&s| s == scene).unwrap() + 1) % Scene::all().len()])
                    } else {
                        Scene::all().iter().find(|s| s.key() == Some(code)).copied()
                    };
                    if let Some(ns) = next {
                        scene = ns;
                        built = build(scene);
                        (world, feed) = start_world(&gpu, &built);
                        gi = grid_indices(built.n);
                        terrain_i = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&gi), usage: wgpu::BufferUsages::INDEX });
                        dir = next_run_dir(scene);
                        let m = world.mass(&gpu);
                        write_record(&dir, scene, built.blurb, m, m, 0, 0);
                        step = 0;
                    }
                    if code == KeyCode::Escape {
                        elwt.exit();
                    }
                }
                WindowEvent::RedrawRequested => {
                    frame += 1;
                    // Short loop: rebuild the same world when the loop ends.
                    if step >= LOOP_STEPS {
                        built = build(scene);
                        (world, feed) = start_world(&gpu, &built);
                        gi = grid_indices(built.n);
                        terrain_i = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&gi), usage: wgpu::BufferUsages::INDEX });
                        dir = next_run_dir(scene);
                        let m = world.mass(&gpu);
                        write_record(&dir, scene, built.blurb, m, m, 0, 0);
                        step = 0;
                    }
                    match &feed {
                        Some(f) => world.run(&gpu, &[], &[f], STEPS_PER_FRAME),
                        None => world.run(&gpu, &[], &[], STEPS_PER_FRAME),
                    }
                    step += STEPS_PER_FRAME;
                    if frame % 30 == 0 {
                        let held = world.held(&gpu);
                        let (mut warm, mut hot) = (0i64, 0i64);
                        for h in &held {
                            warm += h[WARM] as i64;
                            hot += h[HOT] as i64;
                        }
                        let n = held.len().max(1) as i64;
                        log_series(&dir, step, world.awake(&gpu), world.mass(&gpu), warm / n, hot / n);
                    }
                    let cols = world.columns(&gpu);
                    queue.write_buffer(&terrain_v, 0, bytemuck::cast_slice(&terrain_verts(&cols, built.n, built.dx)));
                    queue.write_buffer(&water_v, 0, bytemuck::cast_slice(&water_verts(&cols, built.n, built.dx)));
                    let has_crate = match world.things(&gpu).first() {
                        Some(t) => {
                            let (cv, ci) = crate_verts(t);
                            queue.write_buffer(&crate_v, 0, bytemuck::cast_slice(&cv));
                            queue.write_buffer(&crate_i, 0, bytemuck::cast_slice(&ci));
                            true
                        }
                        None => false,
                    };
                    // Slow drift orbit around the best angle: watch, don't steer.
                    yaw += 0.0016;
                    let (be, bt) = best_view(scene, built.n, built.dx);
                    let r = ((be[0] - bt[0]).hypot(be[2] - bt[2])).max(6.0);
                    let eye = [bt[0] + r * (yaw.cos() * 0.9 + 0.35), be[1], bt[2] + r * yaw.sin() * 0.9 - 2.0];
                    let vp = mat_mul(&perspective(1.0, config.width as f32 / config.height as f32, 0.05, 300.0), &look_at(eye, bt, [0.0, 1.0, 0.0]));
                    queue.write_buffer(&uniform, 0, bytemuck::cast_slice(&vp));
                    queue.write_buffer(&uniform, 64, bytemuck::cast_slice(&[eye[0], eye[1], eye[2], 0.0f32]));
                    let frame_tex = match surface.get_current_texture() {
                        Ok(f) => f,
                        Err(_) => return,
                    };
                    let view = frame_tex.texture.create_view(&Default::default());
                    // Ground (+ crate), then water: one encoder per pass, since
                    // queue writes must land between the submits.
                    let mut e = device.create_command_encoder(&Default::default());
                    {
                        let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: None,
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: &view, resolve_target: None,
                                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.02, g: 0.03, b: 0.05, a: 1.0 }), store: wgpu::StoreOp::Store },
                            })],
                            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                                view: &depth,
                                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                                stencil_ops: None,
                            }),
                            timestamp_writes: None, occlusion_query_set: None,
                        });
                        pass.set_pipeline(&solid_pipe);
                        pass.set_bind_group(0, &bind, &[]);
                        pass.set_vertex_buffer(0, terrain_v.slice(..));
                        pass.set_index_buffer(terrain_i.slice(..), wgpu::IndexFormat::Uint32);
                        pass.draw_indexed(0..gi.len() as u32, 0, 0..1);
                        if has_crate {
                            pass.set_vertex_buffer(0, crate_v.slice(..));
                            pass.set_index_buffer(crate_i.slice(..), wgpu::IndexFormat::Uint32);
                            pass.draw_indexed(0..36, 0, 0..1);
                        }
                    }
                    queue.submit([e.finish()]);
                    let mut e = device.create_command_encoder(&Default::default());
                    {
                        let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: None,
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: &view, resolve_target: None,
                                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                            })],
                            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                                view: &depth,
                                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                                stencil_ops: None,
                            }),
                            timestamp_writes: None, occlusion_query_set: None,
                        });
                        pass.set_pipeline(&water_pipe);
                        pass.set_bind_group(0, &bind, &[]);
                        pass.set_vertex_buffer(0, water_v.slice(..));
                        pass.set_index_buffer(terrain_i.slice(..), wgpu::IndexFormat::Uint32);
                        pass.draw_indexed(0..gi.len() as u32, 0, 0..1);
                    }
                    queue.submit([e.finish()]);
                    frame_tex.present();
                    if frame % 60 == 0 {
                        window.set_title(&format!("watch3d {} — {} (step {}/{})", scene.name(), built.blurb, step, LOOP_STEPS));
                    }
                }
                _ => {}
            },
            _ => {}
        }
    });
}

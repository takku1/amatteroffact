//! Memory is given out only for matter that exists. Running short of it must never change or lose anything.
use matter::*;

/// A bank of sand above a pond, mud on one side, a pool of lava on another, and snow.
fn scene(n: u32) -> Vec<Column> {
    (0..n * n).map(|i| {
        let (x, y) = ((i % n) as f64, (i / n) as f64); let m = n as f64;
        let mut h = [0.0; LAYERS]; let rock = 1.0 + 1.5 * y / m;
        if x < 0.4 * m { h[SAND] = if y > 0.3 * m { 1.5 } else { 0.2 }; }
        if x > 0.7 * m && y > 0.6 * m { h[MUD] = 0.8; }
        if (x - 0.55 * m).hypot(y - 0.8 * m) < 0.08 * m { h[LAVA] = 1.0; }
        if x > 0.85 * m && y < 0.3 * m { h[SNOW] = 0.7; }
        h[WATER] = (1.4f64 - rock - h.iter().sum::<f64>()).max(0.0);
        Column { rock: units(rock), h: h.map(units), kind: 0 }
    }).collect()
}
fn world(gpu: &Gpu, n: u32, room: Room) -> World {
    let mut p = Params::new(n, n, 0.25); p.sun_w = 600.0;
    World::within(gpu, p, &vec![0; (n * n / 256) as usize], &scene(n), room)
}

#[test]
fn a_world_that_runs_out_of_room_pauses_and_goes_on_the_same() {
    let gpu = Gpu::new(); let n = 128; let steps = 900;
    let free = world(&gpu, n, Room::full([n, n])); free.run(&gpu, &[], &[], steps);
    let mut room = Room::enough([n, n], &scene(n), 24); let mut tight = world(&gpu, n, room); let (mass, heat) = (tight.mass(&gpu), tight.heat_book(&gpu)); let mut pauses = 0;
    loop {
        let u = tight.usage(&gpu); if u.steps == steps { break; }
        if u.paused {
            pauses += 1; assert!(pauses < 40, "still short: {u:?} of {room:?}");
            assert_eq!((tight.mass(&gpu), tight.heat_book(&gpu)), (mass, heat), "a pause lost something");
            let more = |a: u32| a + a / 8 + 8;
            room = Room { layers: more(room.layers), goods: more(room.goods), running: more(room.running), loads: more(room.loads), tiles: more(room.tiles) }; tight.grow(&gpu, room);
        }
        tight.run(&gpu, &[], &[], (steps - u.steps).min(50));
    }
    assert!(pauses > 0, "it never ran short, so this proves nothing"); println!("paused {pauses} times, ended with {room:?}");
    assert_eq!(free.usage(&gpu).steps, steps);
    assert!(free.columns(&gpu) == tight.columns(&gpu), "columns differ"); assert!(free.held(&gpu) == tight.held(&gpu), "heat or goods differ"); assert!(free.speeds(&gpu) == tight.speeds(&gpu), "speeds differ");
    assert_eq!((tight.mass(&gpu), tight.heat_book(&gpu)), (mass, heat));
}

#[test]
fn a_plain_edit_list_may_go_in_partly_and_says_so() {
    let gpu = Gpu::new(); let n = 64; let size = [n, n]; let p = Params::new(n, n, 0.25);
    let bare = vec![Column { rock: units(1.0), ..Default::default() }; (n * n) as usize];
    // Room for sand in a few tiles, but not for all sixteen.
    let room = Room { layers: 4, ..Room::full(size) }; let w = World::within(&gpu, p, &[0; 16], &bare, room); let mass = w.mass(&gpu);
    let pour = w.edits(&gpu, &(0..n * n).map(|i| Edit::new(i).with(SAND, 0.5)).collect::<Vec<_>>()); w.run(&gpu, &[&pour], &[], 1);
    let (l, c) = (w.ledger(&gpu), w.columns(&gpu)); let filled = c.iter().filter(|c| c.h[SAND] > 0).count() as i64;
    assert_eq!(filled, 4 * 256, "one page is one tile"); assert_eq!(l.refused, (n * n) as i64 - filled); assert_eq!(l.added[SAND], filled * units(0.5) as i64);
    assert_eq!(w.mass(&gpu), mass);
}

#[test]
fn a_whole_edit_list_goes_in_whole_or_not_at_all() {
    let gpu = Gpu::new(); let n = 64; let size = [n, n]; let p = Params::new(n, n, 0.25);
    let bare = vec![Column { rock: units(1.0), ..Default::default() }; (n * n) as usize]; let list: Vec<_> = (0..n * n).map(|i| Edit::new(i).with(SAND, 0.5)).collect();
    // Too little for sixteen tiles, but enough to go on running.
    let room = Room { layers: 10, ..Room::full(size) }; let mut w = World::within(&gpu, p, &[0; 16], &bare, room); let (mass, before) = (w.mass(&gpu), w.columns(&gpu));
    w.run(&gpu, &[&w.edits_whole(&gpu, &list)], &[], 1); let l = w.ledger(&gpu);
    assert_eq!((l.refused, l.added), ((n * n) as i64, [0; 7]), "nothing may be booked"); assert!(w.columns(&gpu) == before && w.mass(&gpu) == mass, "nothing may change");
    // The refusal does not stick to later lists, and the pages it had fetched can be used again.
    w.run(&gpu, &[&w.edits(&gpu, &list[..16])], &[], 100); assert_eq!(w.ledger(&gpu).added[SAND], 16 * units(0.5) as i64);
    // A paused world takes no edits until the step it is stuck in has gone through.
    w.grow(&gpu, Room::full(size)); w.run(&gpu, &[], &[], 1); assert!(!w.usage(&gpu).paused);
    w.run(&gpu, &[&w.edits_whole(&gpu, &list)], &[], 1); let l = w.ledger(&gpu);
    assert_eq!((l.refused, l.added[SAND]), ((n * n) as i64, (n * n + 16) as i64 * units(0.5) as i64)); assert_eq!(w.mass(&gpu), mass);
}

#[test]
fn memory_follows_matter() {
    let gpu = Gpu::new(); let n = 1024u32; let size = [n, n]; let tiles = (n * n / 256) as usize;
    let land: Vec<Column> = (0..n * n).map(|i| { let mut h = [0; LAYERS]; h[SAND] = units(1.0); if i % n < n / 2 { h[MUD] = units(0.2); } Column { rock: units(5.0), h, kind: 0 } }).collect();
    let p = Params::new(n, n, 0.25); let full = World::new(&gpu, p, &land).bytes(); let w = World::within(&gpu, p, &vec![0; tiles], &land, Room::enough(size, &land, 256));
    let per = |b: u64| b as f64 / (n * n) as f64; println!("{:.0} bytes a column with room for everything, {:.0} with room for what is there", per(full), per(w.bytes()));
    assert!(per(w.bytes()) < 85.0);
    let mass = w.mass(&gpu); w.run(&gpu, &[], &[], 200); let u = w.usage(&gpu); assert!(!u.paused && u.used.tiles <= 256, "only the edge of the mud should creep: {u:?}"); assert_eq!(w.mass(&gpu), mass);
}

#[test]
fn a_sleeping_start_wakes_what_cannot_stand() {
    let gpu = Gpu::new(); let n = 64; let size = [n, n];
    let step: Vec<Column> = (0..n * n).map(|i| { let mut h = [0; LAYERS]; h[SAND] = units(if i % n < 24 { 2.0 } else { 0.2 }); Column { rock: units(1.0), h, kind: 0 } }).collect();
    let w = World::within(&gpu, Params::new(n, n, 0.25), &[0; 16], &step, Room::full(size)); w.run(&gpu, &[], &[], 1200);
    let c = w.columns(&gpu); let drop = (0..n as usize - 1).map(|x| metres(c[32 * n as usize + x].h[SAND] - c[32 * n as usize + x + 1].h[SAND])).fold(0.0, f64::max);
    assert!(drop < 0.25, "a cliff of loose sand is still {drop:.2} m high");
}

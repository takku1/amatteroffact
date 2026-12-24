//! Materials are data: the ones that come with the engine are the numbers it had, and a new one needs no line of code.
use matter::{ask::Place, materials::{Basis, Materials}, *};
/// With one kind of line ends, whatever the checkout made of them.
static TEXT: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| include_str!("../materials/earth.toml").replace("\r\n", "\n"));
macro_rules! earth { () => { TEXT.as_str() } }
/// All parameters as they were on 24 December 2026, when the numbers still stood in the code, bit for bit.
const BEFORE: &[u32] = &[0x10,0x10,0x3f000000,0x3c088889,0x411cf5c3,0x41200000,0x0,0x3727c5ac,0x4b189680,0x48927c00,0x47435000,0x458fc000,0x44e10000,0x3f333333,0x0,0x0,0x0,0x3c23d70a,0x0,0x0,0x0,0x3d4ccccd,0x0,0x4a989680,0x0,0x0,0x0,0x0,0x44c80000,0x3f19999a,0x0,0x0,0x0,0x3a83126f,0x3f4ccccd,0x3dcccccd,0x0,0x3d4ccccd,0x0,0x4a989680,0x0,0x0,0x0,0x0,0x44e10000,0x0,0x43480000,0x42480000,0x0,0x0,0x0,0x0,0x43c80000,0x3e4ccccd,0x3b03126f,0x0,0x0,0x0,0x0,0x0,0x4528c000,0x0,0x41a00000,0x42c80000,0x0,0x0,0x0,0x0,0x0,0x3d4ccccd,0x0,0x0,0x3d3c6a7f,0x3f19999a,0x0,0x0,0x447a0000,0x0,0x0,0x0,0x3cf5c28f,0x0,0x0,0x0,0x47c35000,0x3d4ccccd,0x0,0x0,0x0,0x0,0x0,0x0,0x43960000,0x3ee66666,0x42480000,0x0,0x0,0x0,0x0,0x0,0x447a0000,0x3c23d70a,0x38d1b717,0x0,0x0,0x0,0x0,0x0,0x3c,0x3e8,0x64,0x0,0x451c4000,0x3eb851ec,0x3f000000,0x3a83126f,0x0,0x0,0x0,0x0];

#[test]
fn moving_the_numbers_into_a_file_changed_no_bit() {
    let p = Params::new(16, 16, 0.5); let now: &[u32] = bytemuck::cast_slice(std::slice::from_ref(&p)); let each = std::mem::size_of::<Material>() / 4; let head = 12; let tail = head + each * LAYERS;
    assert_eq!(now[..head], BEFORE[..head]); let more = BEFORE.len() - head - 16 * LAYERS; assert_eq!(now[tail..tail + more], BEFORE[head + 16 * LAYERS..]);
    // The first 14 numbers of a material are the old ones. Lava and water had a breaking slip that no law reads.
    for k in 0..LAYERS { for i in (0..14).filter(|&i| i != 9 || ![LAVA, WATER].contains(&k)) { assert_eq!(now[head + each * k + i], BEFORE[head + 16 * k + i], "material {k}, number {i}"); } }
}

#[test]
fn a_definition_keeps_where_its_numbers_come_from() {
    let text = earth!().replacen("friction = 0.6", "friction = { value = 60, unit = \"%\", basis = \"measured\", source = \"a shear box\", uncertainty = 5, valid = \"dry\" }", 1);
    let all = Materials::read(&text).unwrap(); let f = all.facts("sand").iter().find(|f| f.name == "friction").unwrap();
    assert_eq!((f.value, f.uncertainty, f.basis, f.source.as_deref(), f.valid.as_deref()), (0.6, Some(0.05), Basis::Measured, Some("a shear box"), Some("dry")));
    assert!(Materials::earth().facts("sand").iter().all(|f| f.basis == Basis::Assumed && f.source.is_none()) && all.facts("nothing").is_empty());
}

/// Rock breaks to rubble and cement turns grains to rock. Both must keep the weight, whatever the grains weigh.
#[test]
fn grains_of_any_density_keep_their_weight_when_they_change() {
    let gpu = Gpu::new();
    for (coarse, fine) in [(1800, 1600), (1500, 1473), (2100, 2650), (1801, 2699)] {
        let all = Materials::read(&earth!().replacen("density = 1800.0", &format!("density = {coarse}.0"), 1).replacen("density = 1600.0", &format!("density = {fine}.0"), 1)).unwrap();
        // The right half is a cliff of weak rock, the left has grains with nearly every gap cemented.
        let cols: Vec<Column> = (0..4096).map(|i| { let mut h = [0; LAYERS]; if i % 64 < 20 { h[RUBBLE] = units(0.5); h[SAND] = units(0.5); } Column { rock: units(if i % 64 > 40 { 6.0 } else { 1.0 }), h, kind: 3 } }).collect();
        let w = World::new(&gpu, Params::of(&all, 64, 64, 0.5), &cols); let fill = w.edits(&gpu, &(0..4096).filter(|i| i % 64 < 20).map(|i| Edit { cement: units(0.39), ..Edit::new(i) }).collect::<Vec<_>>());
        let before = w.mass(&gpu); w.run(&gpu, &[&fill], &[], 600); let (c, l) = (w.columns(&gpu), w.ledger(&gpu));
        assert!(l.cracked > 0 && c[64 * 32 + 5].h[SAND] < units(0.01), "{coarse} {fine}: nothing changed, {} cracked, {:?}", l.cracked, c[64 * 32 + 5]); assert_eq!(w.mass(&gpu), before, "{coarse} {fine}");
        // Rounding is booked to the last bit, evens out, and does not happen where a few units weigh the same.
        let turned = 2700.0 * (l.cracked + 20 * 64 * units(1.0) as i64) as f64; println!("{coarse} {fine}: rounding moved {:.1e} of what changed", l.rounded as f64 / turned);
        assert!((l.rounded as f64 / turned).abs() < 1e-6 && ((coarse, fine) != (1800, 1600) || l.rounded == 0));
    }
}

#[test]
fn what_the_engine_cannot_do_is_refused_and_every_fault_is_told() {
    let faults = |from: &str, to: &str| { assert!(earth!().contains(from), "{from}"); Materials::read(&earth!().replacen(from, to, 1)).unwrap_err().join("\n") };
    for (from, to, says) in [
        ("yield_stress = 200.0", "lift_stress = 1.0", "no use for lift_stress in paste"),
        ("yield_stress = 200.0", "melting_point = 80", "no use for melting_point in paste"),
        ("density = 300.0", "", "snow: density is missing"),
        ("density = 300.0", "density = -3", "allowed is"),
        ("density = 300.0", "density = nan", "no number"),
        ("density = 300.0", "density = { value = 300, unit = \"Pa\" }", "cannot be turned into"),
        ("density = 300.0", "density = { value = 300, basis = \"measured\" }", "needs a source"),
        ("density = 300.0", "density = 400", "counted for 300"),
        ("density = 1600.0", "density = 1600.5", "whole kg/m3"),
        ("emissivity = 0.6", "", "emissivity is missing"),
        ("density = 300.0", "density = 300\ndensity = 200", "duplicate key"),
        ("friction = 0.45", "friction = 0.45\nviscosity = 3", "does not use its viscosity"),
        ("acts_as = \"snow\"", "acts_as = \"foam\"", "no family of laws"),
        ("acts_as = \"snow\"", "acts_as = \"paste\"", "bottom to top"),
        ("\"sand\", \"mud\"", "\"mud\", \"sand\"", "grains, pastes up to the third layer"),
        ("\"rubble\", \"sand\"", "\"sand\", \"sand\"", "cannot lie in two places"),
        ("rock_breaks_into = \"rubble\"", "rock_breaks_into = \"mud\"", "must name grains"),
        ("density = 1800.0\nfriction = 0.7", "density = 1800.0\nfriction = 0.7\nlift_stress = 9\nsettling_speed = 1", "one kind of grains it carries"),
        ("acts_as = \"snow\"", "", "acts_as is missing"),
        ("[snow]", "[mud]", "duplicate key"),
    ] { let f = faults(from, to); assert!(f.contains(says), "{to:?} gave {f:?}"); }
    let two = faults("density = 300.0", "density = -3\nfoo = 1"); assert!(two.contains("allowed is") && two.contains("foo"), "{two}");
}

/// Lets a block of the fine grains fall apart and gives the state and how far it spread, m.
fn heap(gpu: &Gpu, all: &Materials, grains: &str) -> (Vec<[i32; LAYERS]>, f64, String) {
    let mut p = Params::of(all, 64, 64, 0.25); p.dt = 1.0 / 120.0; let k = all.slot(grains).unwrap();
    let cols: Vec<Column> = (0..4096).map(|i| { let mut h = [0; LAYERS]; if (i % 64usize).abs_diff(32) < 8 && (i / 64usize).abs_diff(32) < 8 { h[k] = units(2.0); } Column { rock: units(1.0), h, kind: 0 } }).collect();
    let w = World::new(gpu, p, &cols).named(all); w.run(gpu, &[], &[], 1200); let end: Vec<[i32; LAYERS]> = w.columns(gpu).iter().map(|c| c.h).collect();
    let far = (0..4096).filter(|&i| end[i][k] > 20_000).map(|i| ((i % 64) as f64 - 31.5).hypot((i / 64) as f64 - 31.5) * 0.25).fold(0.0, f64::max);
    let v = w.view(gpu); let Place::Matter(s) = v.at([8.0, 8.0, 1.05]) else { panic!("nothing in the middle") }; (end, far, v.name(s.material).to_string())
}

#[test]
fn a_new_material_is_a_new_file_and_its_name_means_nothing() {
    let gpu = Gpu::new(); let (sand, far, name) = heap(&gpu, &Materials::earth(), "sand"); assert_eq!(name, "sand");
    // The same numbers under other names, two of them swapped: the same bits.
    let other = earth!().replace("[sand]", "[x]").replace("[mud]", "[sand]").replace("[x]", "[mud]").replace("\"sand\", \"mud\"", "\"mud\", \"sand\""); let (swapped, _, name) = heap(&gpu, &Materials::read(&other).unwrap(), "mud");
    assert!(sand == swapped && name == "mud", "a name changed the result");
    // Something the engine has never heard of. Smoother grains must run out further.
    let beads = earth!().replace("[sand]", "[\"glass beads\"]").replace("\"sand\", \"mud\"", "\"glass beads\", \"mud\"").replace("density = 1600.0\nfriction = 0.6", "density = 1500.0\nfriction = 0.4").replace("density = 1600.0\r\nfriction = 0.6", "density = 1500.0\r\nfriction = 0.4");
    let (_, further, name) = heap(&gpu, &Materials::read(&beads).unwrap(), "glass beads"); println!("sand {far:.2} m, glass beads {further:.2} m"); assert!(name == "glass beads" && further > far + 0.25, "{far} {further}");
}

/// The definitions with two sands and no mud: `a` lies below `b`. Each is the sand of the file with some text replaced.
fn two_sands(a: &[(&str, &str)], b: &[(&str, &str)]) -> Materials {
    let from = earth!().find("[sand]").unwrap(); let to = earth!().find("[mud]").unwrap(); let end = earth!().find("[lava]").unwrap(); let sand = &earth!()[from..to];
    let made = |name: &str, change: &[(&str, &str)]| { let mut t = sand.replace("[sand]", &format!("[\"{name}\"]")).replace("lift_stress = 0.8 ", "# ").replace("settling_speed = 0.1 ", "# "); for (x, y) in change { assert!(t.contains(x)); t = t.replace(x, y); } t };
    let text = format!("{}{}{}{}", &earth!()[..from], made("sand a", a), made("sand b", b), &earth!()[end..]).replace("\"sand\", \"mud\"", "\"sand a\", \"sand b\"");
    Materials::read(&text).unwrap_or_else(|e| panic!("{e:?}"))
}
/// A block of loose ground, 4 m wide and 2 m high, falls apart. `what` says which layer fills a column. Gives the height of
/// the ground and what lies in each column.
fn falls(gpu: &Gpu, all: &Materials, soaked: bool, what: impl Fn(usize, usize) -> [i32; LAYERS]) -> (Vec<i32>, Vec<[i32; LAYERS]>) {
    let p = Params::of(all, 64, 64, 0.25);
    let cols: Vec<Column> = (0..4096).map(|i| { let (x, y) = (i % 64usize, i / 64usize); Column { rock: units(1.0), h: if x.abs_diff(32) < 8 && y.abs_diff(32) < 8 { what(x, y) } else { [0; LAYERS] }, kind: 0 } }).collect();
    let w = World::new(gpu, p, &cols); let wet = w.edits(gpu, &(0..4096).filter(|&i| cols[i].h != [0; LAYERS]).map(|i| Edit { soak: units(0.4), ..Edit::new(i as u32) }).collect::<Vec<_>>());
    if soaked { w.run(gpu, &[&wet], &[], 0); } let before = w.mass(gpu); w.run(gpu, &[], &[], 1200); assert_eq!(w.mass(gpu), before, "weight was made or lost");
    let c = w.columns(gpu); (c.iter().map(|c| c.h.iter().sum()).collect(), c.iter().map(|c| c.h).collect())
}
fn fill(k: usize) -> [i32; LAYERS] { let mut h = [0; LAYERS]; h[k] = units(2.0); h }

/// The place of a layer is storage. The same sand in any of the three gives the same ground, dry and soaked.
#[test]
fn where_a_material_is_stored_means_nothing() {
    let gpu = Gpu::new(); let all = two_sands(&[], &[]); let first = Materials::read(&earth!().replace("\"rubble\", \"sand\"", "\"sand\", \"rubble\"")).unwrap();
    for soaked in [false, true] {
        let one = falls(&gpu, &all, soaked, |_, _| fill(1)).0;
        for (other, k) in [(&all, 2), (&first, 0)] { let o = falls(&gpu, other, soaked, |_, _| fill(k)).0; let most = one.iter().zip(&o).map(|(a, b)| a.abs_diff(*b)).max().unwrap(); println!("soaked {soaked}, place {k}: up to {most} um apart"); assert!(most <= if soaked { 2000 } else { 0 }, "{most}"); }
    }
}

/// What a thing is called, and how its matter is shared out among names, must change nothing. This stands beside keeping
/// weight as a test of the whole engine: every law that counts layers instead of matter fails it. The columns still give
/// each material one fixed place, so a little is left; the bounds hold it down until layers and materials are apart. See
/// docs/current/19-partitions.md.
#[test]
fn two_names_for_one_sand_behave_as_one() {
    let gpu = Gpu::new(); let all = two_sands(&[], &[]); let one = falls(&gpu, &all, false, |_, _| fill(1)).0;
    let split = |a: f64| { let mut h = [0; LAYERS]; h[1] = units(2.0 * a); h[2] = units(2.0) - h[1]; h }; let pick = |first: bool| fill(if first { 1 } else { 2 });
    let far = |h: &[i32]| (0..4096).filter(|&i| h[i] > 20_000).map(|i| ((i % 64) as f64 - 31.5).hypot((i / 64) as f64 - 31.5) * 0.25).fold(0.0, f64::max);
    type Way = Box<dyn Fn(usize, usize) -> [i32; LAYERS]>; let mut faults = vec![];
    let ways: Vec<(&str, f64, Way)> = vec![
        ("side by side", 0.01, Box::new(move |x, _| pick(x < 32))), ("one on the other", 0.03, Box::new(move |_, _| split(0.5))),
        ("a trace below, 1 in 1000", 0.03, Box::new(move |_, _| split(0.001))), ("a trace above, 1 in 1000", 0.03, Box::new(move |_, _| split(0.999))),
        ("stripes 4 wide", 0.05, Box::new(move |x, _| pick(x / 4 % 2 == 0))), ("stripes 1 wide", 0.05, Box::new(move |x, _| pick(x % 2 == 0))), ("slanted stripes", 0.05, Box::new(move |x, y| pick((x + y) / 2 % 2 == 0))),
        ("chequered 4 wide", 0.05, Box::new(move |x, y| pick((x / 4 + y / 4) % 2 == 0))), ("chequered 1 wide", 0.05, Box::new(move |x, y| pick((x + y) % 2 == 0))),
        ("at random", 0.05, Box::new(move |x, y| pick((x as u32).wrapping_mul(2654435761).wrapping_add((y as u32).wrapping_mul(1597334677)).wrapping_mul(2246822519) >> 31 == 0)))];
    for (name, most, way) in &ways {
        let h = falls(&gpu, &all, false, way).0; let up = one.iter().zip(&h).map(|(a, b)| a.abs_diff(*b)).max().unwrap() as f64 / 1e6; let apart = 0.5 * one.iter().zip(&h).map(|(a, b)| a.abs_diff(*b) as f64).sum::<f64>() / one.iter().map(|a| *a as f64).sum::<f64>();
        println!("{name}: {:.1}% of the sand lies elsewhere, height up to {up:.3} m apart; reach {:.2} m, as one {:.2} m; top {:.2}, as one {:.2} m", 100.0 * apart, far(&h), far(&one), *h.iter().max().unwrap() as f64 / 1e6, *one.iter().max().unwrap() as f64 / 1e6);
        if apart > *most { faults.push(format!("{name}: {:.1}%", 100.0 * apart)); }
    }
    assert!(faults.is_empty(), "{faults:?}");
}

/// A slightly different density must not change how rock takes a knock. Exact lots alone made rubble of 1801 kg/m3
/// unbreakable, because every chip was smaller than the lot.
#[test]
fn a_chip_does_not_depend_on_which_densities_divide_each_other() {
    let gpu = Gpu::new(); let mut first = vec![];
    for rubble in [1800, 1801, 1811, 1499] {
        let all = Materials::read(&earth!().replacen("density = 1800.0", &format!("density = {rubble}.0"), 1)).unwrap();
        let gone: Vec<f64> = [5.0f32, 10.0, 20.0].iter().map(|&speed| {
            let p = Params { air_c: 0.0, ..Params::of(&all, 64, 64, 0.1) }; let mut w = World::new(&gpu, p, &vec![Column { rock: units(1.0), h: [0; LAYERS], kind: 0 }; 4096]); let before = w.mass(&gpu);
            w.place(&gpu, &[Thing { speed: [0.0, 0.0, -speed], ..Thing::new([3.25, 3.25], 1.0, [0.02, 0.02], 2.0) }]); w.run(&gpu, &[], &[], 60); assert_eq!(w.mass(&gpu), before);
            w.ledger(&gpu).cracked as f64 * 0.01 }).collect();
        println!("rubble {rubble}: 25, 100 and 400 J break {gone:.2?} cm3"); if first.is_empty() { first = gone; } else { for (a, b) in first.iter().zip(&gone) { assert!((a - b).abs() < 0.03 + 0.03 * a, "{first:?} {gone:?}"); } }
    }
}

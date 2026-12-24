//! Materials are data: the ones that come with the engine are the numbers it had, and a new one needs no line of code.
use matter::{ask::Place, materials::{Basis, Materials}, *};
const EARTH: &str = include_str!("../materials/earth.toml");
/// All parameters as they were on 24 December 2026, when the numbers still stood in the code, bit for bit.
const BEFORE: &[u32] = &[0x10,0x10,0x3f000000,0x3c088889,0x411cf5c3,0x41200000,0x0,0x3727c5ac,0x4b189680,0x48927c00,0x47435000,0x458fc000,0x44e10000,0x3f333333,0x0,0x0,0x0,0x3c23d70a,0x0,0x0,0x0,0x3d4ccccd,0x0,0x4a989680,0x0,0x0,0x0,0x0,0x44c80000,0x3f19999a,0x0,0x0,0x0,0x3a83126f,0x3f4ccccd,0x3dcccccd,0x0,0x3d4ccccd,0x0,0x4a989680,0x0,0x0,0x0,0x0,0x44e10000,0x0,0x43480000,0x42480000,0x0,0x0,0x0,0x0,0x43c80000,0x3e4ccccd,0x3b03126f,0x0,0x0,0x0,0x0,0x0,0x4528c000,0x0,0x41a00000,0x42c80000,0x0,0x0,0x0,0x0,0x0,0x3d4ccccd,0x0,0x0,0x3d3c6a7f,0x3f19999a,0x0,0x0,0x447a0000,0x0,0x0,0x0,0x3cf5c28f,0x0,0x0,0x0,0x47c35000,0x3d4ccccd,0x0,0x0,0x0,0x0,0x0,0x0,0x43960000,0x3ee66666,0x42480000,0x0,0x0,0x0,0x0,0x0,0x447a0000,0x3c23d70a,0x38d1b717,0x0,0x0,0x0,0x0,0x0,0x3c,0x3e8,0x64,0x0,0x451c4000,0x3eb851ec,0x3f000000,0x3a83126f,0x0,0x0,0x0,0x0];

#[test]
fn moving_the_numbers_into_a_file_changed_no_bit() {
    let p = Params::new(16, 16, 0.5); let now: &[u32] = bytemuck::cast_slice(std::slice::from_ref(&p)); let each = std::mem::size_of::<Material>() / 4; let head = 12; let tail = head + each * LAYERS;
    assert_eq!(now[..head], BEFORE[..head]); assert_eq!(now[tail..], BEFORE[head + 16 * LAYERS..]);
    // The first 14 numbers of a material are the old ones. Lava and water had a breaking slip that no law reads.
    for k in 0..LAYERS { for i in (0..14).filter(|&i| i != 9 || ![LAVA, WATER].contains(&k)) { assert_eq!(now[head + each * k + i], BEFORE[head + 16 * k + i], "material {k}, number {i}"); } }
}

#[test]
fn a_definition_keeps_where_its_numbers_come_from() {
    let text = EARTH.replacen("friction = 0.6", "friction = { value = 60, unit = \"%\", basis = \"measured\", source = \"a shear box\", uncertainty = 5, valid = \"dry\" }", 1);
    let all = Materials::read(&text).unwrap(); let f = all.facts("sand").iter().find(|f| f.name == "friction").unwrap();
    assert_eq!((f.value, f.uncertainty, f.basis, f.source.as_deref(), f.valid.as_deref()), (0.6, Some(0.05), Basis::Measured, Some("a shear box"), Some("dry")));
    assert!(Materials::earth().facts("sand").iter().all(|f| f.basis == Basis::Assumed && f.source.is_none()) && all.facts("nothing").is_empty());
}

/// Rock breaks to rubble and cement turns grains to rock. Both must keep the weight, whatever the grains weigh.
#[test]
fn grains_of_any_density_keep_their_weight_when_they_change() {
    let gpu = Gpu::new();
    for (coarse, fine) in [(1800, 1600), (1500, 1473), (2100, 2650)] {
        let all = Materials::read(&EARTH.replacen("density = 1800.0", &format!("density = {coarse}.0"), 1).replacen("density = 1600.0", &format!("density = {fine}.0"), 1)).unwrap();
        // The right half is a cliff of weak rock, the left has grains with nearly every gap cemented.
        let cols: Vec<Column> = (0..4096).map(|i| { let mut h = [0; LAYERS]; if i % 64 < 20 { h[RUBBLE] = units(0.5); h[SAND] = units(0.5); } Column { rock: units(if i % 64 > 40 { 6.0 } else { 1.0 }), h, kind: 3 } }).collect();
        let w = World::new(&gpu, Params::of(&all, 64, 64, 0.5), &cols); let fill = w.edits(&gpu, &(0..4096).filter(|i| i % 64 < 20).map(|i| Edit { cement: units(0.39), ..Edit::new(i) }).collect::<Vec<_>>());
        let before = w.mass(&gpu); w.run(&gpu, &[&fill], &[], 600); let (c, l) = (w.columns(&gpu), w.ledger(&gpu));
        assert!(l.cracked > 0 && c[64 * 32 + 5].h[SAND] < units(0.01), "{coarse} {fine}: nothing changed, {} cracked, {:?}", l.cracked, c[64 * 32 + 5]); assert_eq!(w.mass(&gpu), before, "{coarse} {fine}");
    }
}

#[test]
fn what_the_engine_cannot_do_is_refused_and_every_fault_is_told() {
    let faults = |from: &str, to: &str| { assert!(EARTH.contains(from), "{from}"); Materials::read(&EARTH.replacen(from, to, 1)).unwrap_err().join("\n") };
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
        ("acts_as = \"snow\"", "acts_as = \"paste\"", "one place for paste"),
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
    let other = EARTH.replace("[sand]", "[x]").replace("[mud]", "[sand]").replace("[x]", "[mud]"); let (swapped, _, name) = heap(&gpu, &Materials::read(&other).unwrap(), "mud");
    assert!(sand == swapped && name == "mud", "a name changed the result");
    // Something the engine has never heard of. Smoother grains must run out further.
    let beads = EARTH.replace("[sand]", "[\"glass beads\"]").replace("density = 1600.0\nfriction = 0.6", "density = 1500.0\nfriction = 0.4").replace("density = 1600.0\r\nfriction = 0.6", "density = 1500.0\r\nfriction = 0.4");
    let (_, further, name) = heap(&gpu, &Materials::read(&beads).unwrap(), "glass beads"); println!("sand {far:.2} m, glass beads {further:.2} m"); assert!(name == "glass beads" && further > far + 0.25, "{far} {further}");
}

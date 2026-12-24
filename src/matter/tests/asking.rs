//! Questions about a world, and the count of every limit that acted.
use matter::{ask::Place, *};

fn h(list: &[(usize, f64)]) -> [i32; LAYERS] { let mut h = [0; LAYERS]; for &(k, m) in list { h[k] = units(m); } h }

#[test]
fn a_place_tells_what_is_there() {
    let gpu = Gpu::new(); let p = Params::new(32, 32, 0.5);
    // The second tile lies 100 m higher. Heights must come out on one scale.
    let cols: Vec<Column> = (0..1024).map(|i| Column { rock: units(2.0), h: if i % 32 < 16 { h(&[(SAND, 1.0), (WATER, 0.5)]) } else { h(&[(LAVA, 1.0)]) }, kind: 1 }).collect();
    let w = World::raised(&gpu, p, &[0, 100, 0, 100], &cols); let v = w.view(&gpu);
    let name = |at| match v.at(at) { Place::Matter(s) => v.name(s.material), Place::Air => "air", Place::Outside => "outside" };
    let up: Vec<_> = [-0.1, 1.0, 2.5, 3.2, 3.6].map(|z| name([1.0, 1.0, z])).into();
    assert_eq!(up, ["outside", "rock, second kind", "sand", "water", "air"]);
    assert_eq!((name([9.0, 1.0, 102.5]), name([-0.1, 1.0, 1.0]), name([16.0, 1.0, 1.0])), ("lava", "outside", "outside"));
    assert_eq!((v.surface([1.0, 1.0]).unwrap().metres, v.surface([9.0, 1.0]).unwrap().metres), (3.5, 103.0));
    let line = v.along([1.0, 1.0]); assert!(line.windows(2).all(|w| w[0].to == w[1].from) && line.len() == 3);
    let (sand, water, lava) = (line[1].sample, line[2].sample, v.along([9.0, 1.0])[1].sample);
    assert!(sand.celsius.is_none() && sand.gaps == Some(0.4) && sand.wet == Some(0.0) && !v.flows(&sand));
    assert!(water.celsius == Some(0.0) && water.gaps.is_none() && v.flows(&water));
    assert!((lava.celsius.unwrap() - 1150.0).abs() < 0.1, "{lava:?}");
}

/// Asking must leave the world as it was.
#[test]
fn asking_changes_nothing() {
    let gpu = Gpu::new(); let make = || World::new(&gpu, Params::new(32, 32, 0.1), &(0..1024).map(|i| Column { rock: units(1.0), h: h(&[(SAND, 0.2), (WATER, if i % 32 < 10 { 0.5 } else { 0.1 })]), kind: 0 }).collect::<Vec<_>>());
    let (a, b) = (make(), make());
    for _ in 0..10 { a.run(&gpu, &[], &[], 7); b.run(&gpu, &[], &[], 7); b.view(&gpu); b.limits(&gpu); }
    assert_eq!(bytemuck::cast_slice::<_, u8>(&a.columns(&gpu)), bytemuck::cast_slice::<_, u8>(&b.columns(&gpu)));
}

#[test]
fn limits_are_told_when_they_act_and_only_then() {
    let gpu = Gpu::new(); let named = |w: &World, n: &str| *w.limits(&gpu).iter().find(|l| l.name.contains(n)).unwrap();
    let dam = |deep: f64, dt: f32| { let mut p = Params::new(128, 16, 0.1); p.dt = dt; World::new(&gpu, p, &(0..2048).map(|i| Column { rock: units(1.0), h: h(&[(WATER, if i % 128 < 64 { deep } else { 0.0 })]), kind: 0 }).collect::<Vec<_>>()) };
    // The cap is 6 m/s here. Water from a 4 m dam runs at up to 12.5 m/s, so it acts. From 1 cm it reaches 0.6 at most.
    let (tall, low, still) = (dam(4.0, 1.0 / 120.0), dam(0.01, 1.0 / 120.0), World::new(&gpu, Params::new(32, 32, 0.1), &[Column { rock: units(1.0), h: h(&[(SAND, 0.5), (WATER, 1.0)]), kind: 0 }; 1024]));
    for w in [&tall, &low, &still] { w.run(&gpu, &[], &[], 60); }
    let l = named(&tall, "speed"); println!("{l:?}"); assert!(l.times > 100 && l.amount > 0.1 && l.why == Why::Stability);
    for w in [&low, &still] { assert!(w.limits(&gpu).iter().all(|l| l.times == 0), "{:?}", w.limits(&gpu)); }
    // The same fall with steps eight times smaller needs no cut, so the cut came from the step and not from the water.
    let fine = dam(4.0, 1.0 / 960.0); fine.run(&gpu, &[], &[], 480); assert_eq!(named(&fine, "speed").times, 0);
}

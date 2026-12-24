//! Layers that touch slow and drag each other. First the solver on its own, then the whole engine, against exact answers.

use matter::{contact::*, *};
use std::sync::OnceLock;
use wgpu::util::DeviceExt;

fn gpu() -> &'static Gpu { static G: OnceLock<Gpu> = OnceLock::new(); G.get_or_init(Gpu::new) }

/// Small repeatable random numbers.
struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn spread(&mut self, lo: f64, hi: f64) -> f64 { lo * (hi / lo).powf(self.roll()) }
}

/// Stacks like the engine's own: real weights, frictions and viscosities, 1 mm to 3 m thick, one step of 1/120 s.
fn real_stack(d: &mut Dice) -> Vec<Body> {
    let mats = [(1800.0, 0.7, 0.0, 0.0), (1600.0, 0.6, 0.0, 0.0), (1800.0, 0.0, 200.0, 50.0), (2700.0, 0.0, 20.0, 100.0), (1000.0, 0.0, 0.0, 0.0), (300.0, 0.45, 50.0, 0.0)];
    let dt = 1.0 / 120.0;
    let mut l: Vec<_> = mats.iter().filter_map(|m| if d.roll() < 0.6 { Some((*m, d.spread(1e-3, 3.0))) } else { None }).collect();
    if l.is_empty() { l.push((mats[1], 0.5)); }
    let common = [d.roll() * 4.0 - 2.0, d.roll() * 4.0 - 2.0]; let part = if d.roll() < 0.5 { 0.05 } else { 1.0 };
    (0..l.len()).map(|i| {
        let load = l[i..].iter().map(|(m, h)| m.0 * h).sum::<f64>() * 9.81; let (m, h) = l[i];
        let cap = if i > 0 { l[i - 1].0.1 * load + l[i - 1].0.2 } else { f64::MAX };
        Body { mass: m.0 * h, free: [common[0] + part * (d.roll() - 0.5), common[1] + part * (d.roll() - 0.5)], hold: (m.1 * load + m.2).min(cap) * dt, drag: 3.0 * m.3 / h * dt }
    }).collect()
}
/// Stacks far worse than any real one: neighbours up to 100,000 times heavier, holds and drags over six decades.
fn wild_stack(d: &mut Dice) -> Vec<Body> {
    (0..1 + (d.roll() * 6.0) as usize).map(|_| Body { mass: d.spread(0.1, 1e4), free: [d.roll() * 4.0 - 2.0, d.roll() * 4.0 - 2.0],
        hold: if d.roll() < 0.2 { 0.0 } else { d.spread(1e-2, 1e4) }, drag: if d.roll() < 0.5 { 0.0 } else { d.spread(1e-2, 1e6) } }).collect()
}

/// The engine's own `slide()`, run on stacks of our choosing. Empty places are left between the bodies at random, as
/// missing layers leave them.
fn slide(stacks: &[Vec<Body>]) -> Vec<Vec<V>> {
    let code = include_str!("../src/matter.wgsl").to_string() + "
        @group(0) @binding(20) var<storage, read> trial: array<Body>;
        @group(0) @binding(21) var<storage, read_write> answer: array<vec2<f32>>;
        @compute @workgroup_size(64) fn try_out(@builtin(global_invocation_id) id: vec3<u32>) {
            let at = (id.y * 4096u + id.x) * 6u;
            if at >= arrayLength(&trial) { return; }
            for (var i = 0u; i < 6u; i++) { body[i] = EMPTY; way[i] = vec3(0.0); if trial[at + i].mass > 0.0 { body[i] = trial[at + i]; } }
            slide();
            for (var i = 0u; i < 6u; i++) { answer[at + i] = speed[i]; }
        }";
    let d = &gpu().device;
    let mut dice = Dice(5);
    let places: Vec<Vec<usize>> = stacks.iter().map(|s| { let mut left = s.len(); (0..6).filter(|i| { let take = dice.roll() * ((6 - i) as f64) < left as f64; left -= take as usize; take }).collect() }).collect();
    let mut flat = vec![[0.0f32; 6]; stacks.len() * 6];
    for (j, (s, at)) in stacks.iter().zip(&places).enumerate() { for (b, i) in s.iter().zip(at) { flat[6 * j + i] = [b.mass as f32, b.hold as f32, b.drag as f32, 0.0, b.free[0] as f32, b.free[1] as f32]; } }
    let module = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(code.into()) });
    let pipe = d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("try_out"), compilation_options: Default::default(), cache: None });
    let give = d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&flat), usage: wgpu::BufferUsages::STORAGE });
    let take = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: flat.len() as u64 * 8, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    let bind = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pipe.get_bind_group_layout(0), entries: &[
        wgpu::BindGroupEntry { binding: 20, resource: give.as_entire_binding() }, wgpu::BindGroupEntry { binding: 21, resource: take.as_entire_binding() }] });
    let mut e = d.create_command_encoder(&Default::default());
    { let mut pass = e.begin_compute_pass(&Default::default()); pass.set_pipeline(&pipe); pass.set_bind_group(0, &bind, &[]); pass.dispatch_workgroups(64, (stacks.len() as u32).div_ceil(4096), 1); }
    gpu().queue.submit([e.finish()]);
    let out: Vec<[f32; 2]> = gpu().read(&take);
    places.iter().enumerate().map(|(j, at)| at.iter().map(|i| out[6 * j + i].map(|v| v as f64)).collect()).collect()
}

fn error(a: &[V], b: &[V]) -> f64 { a.iter().zip(b).map(|(a, b)| size([a[0] - b[0], a[1] - b[1]])).fold(0.0, f64::max) }

/// The reference itself obeys both laws, to rounding, on nearly every stack however wild.
#[test]
fn the_reference_obeys_the_laws() {
    for (name, make, few) in [("real", real_stack as fn(&mut Dice) -> Vec<Body>, 400), ("wild", wild_stack, 400)] {
        let mut dice = Dice(7); let (mut worst, mut unsettled) = (0.0f64, 0);
        for _ in 0..50_000 { let b = make(&mut dice); let (u, s, ok) = stack(&b, 20_000); if ok { worst = worst.max(wrong(&b, &u, &s)); } else { unsettled += 1; } }
        println!("reference, {name} stacks: breaks the laws by {worst:.1e} m/s at worst; {unsettled} of 50000 did not settle");
        assert!(worst < 1e-4 && unsettled < few);
    }
}

/// The GPU agrees with the reference, and no stack ever leaves with more motion than it came with.
#[test]
fn the_solver_is_right_and_never_makes_energy() {
    for (name, make, may_miss) in [("real", real_stack as fn(&mut Dice) -> Vec<Body>, 0.0005), ("wild", wild_stack, 0.005)] {
        let mut dice = Dice(11); let stacks: Vec<_> = (0..100_000).map(|_| make(&mut dice)).collect();
        let (mut off, mut worst, mut gain) = (0, 0.0f64, 0.0f64);
        for (b, u) in stacks.iter().zip(slide(&stacks)) {
            let e = error(&u, &stack(b, 20_000).0);
            off += (e > 0.01) as u32; worst = worst.max(e);
            gain = gain.max(motion(b, &u) / motion(b, &b.iter().map(|b| b.free).collect::<Vec<_>>()) - 1.0);
        }
        println!("GPU, {name} stacks: {:.2}% more than 1 cm/s off, worst {worst:.2} m/s; largest gain in motion {gain:.1e}", off as f64 / 1000.0);
        assert!((off as f64) < may_miss * 100_000.0 && gain < 1e-5);
    }
}

/// On ground with no grip, whatever the layers do to each other, their total momentum stays put.
#[test]
fn layers_only_trade_momentum() {
    let mut dice = Dice(3);
    let stacks: Vec<_> = (0..100_000).map(|_| { let mut b = real_stack(&mut dice); (b[0].hold, b[0].drag) = (0.0, 0.0); b }).collect();
    let mut worst = 0.0f64;
    for (b, u) in stacks.iter().zip(slide(&stacks)) {
        let lost = (0..2).map(|a| b.iter().zip(&u).map(|(b, u)| b.mass * (b.free[a] - u[a])).sum::<f64>().abs()).fold(0.0, f64::max);
        worst = worst.max(lost / b.iter().map(|b| b.mass * size(b.free)).sum::<f64>());
    }
    println!("momentum lost by floating stacks: {worst:.1e} of the total at worst");
    assert!(worst < 1e-5);
}

const SLOPE: f64 = 0.3;
/// Speeds in the middle of a long slope after `steps`.
fn run(p: Params, h: [f64; LAYERS], steps: u32) -> [f64; LAYERS] {
    let cols: Vec<Column> = (0..p.size[0] * p.size[1]).map(|i| Column { rock: units(20.0 - SLOPE * ((i % p.size[0]) as f64 + 0.5) * p.dx as f64), h: h.map(units), kind: 0 }).collect();
    let w = World::new(gpu(), p, &cols);
    w.run(gpu(), &[], &[], steps);
    w.speeds(gpu())[256 * 8 + 128][0].map(|v| v as f64)
}
fn cold() -> Params { let mut p = Params::new(256, 16, 0.1); (p.air_c, p.mats[LAVA].glow) = (-5.0, 0.0); p }
fn close(what: &str, got: f64, want: f64) { println!("{what}: {got:.4} m/s, exact {want:.4}"); assert!((got - want).abs() < 0.01 * want.abs().max(0.02), "{what}"); }

/// Snow with less grip than the sand can give slides ahead of it. Each gets exactly the push the other loses.
#[test]
fn slippery_snow_slides_off_moving_sand() {
    let mut p = cold();
    (p.mats[SAND].mu, p.mats[SNOW].mu, p.mats[SNOW].yield_pa) = (0.1, 0.05, 0.0);
    let v = run(p, [0.0, 0.5, 0.0, 0.0, 0.0, 0.2], 120);
    let (sand, snow, g) = (1600.0 * 0.5, 300.0 * 0.2, 9.81);
    close("snow, slipping", v[SNOW], (SLOPE - 0.05) * g);
    close("sand under it", v[SAND], (SLOPE * sand - 0.1 * (sand + snow) + 0.05 * snow) / sand * g);
}

/// A contact lets go where it is weakest, so strong snow on slippery sand that moves cannot be held by the snow's grip.
#[test]
fn snow_slides_over_ground_that_stays() {
    let mut p = cold();
    (p.mats[SNOW].mu, p.mats[SNOW].yield_pa) = (0.2, 0.0);
    let v = run(p, [0.0, 0.5, 0.0, 0.0, 0.0, 0.2], 120);
    close("snow over still sand", v[SNOW], (SLOPE - 0.2) * 9.81);
    assert_eq!(v[SAND], 0.0);
}

/// A heavy liquid on a light one must not break up into noise, whatever the two are called. Here the slot of water holds a
/// brine heavier than mud. Small bumps in the mud have to die down; without the exchange push they stay.
#[test]
fn any_heavy_liquid_on_a_light_one_stays_smooth() {
    let gpu = Gpu::new(); let n = 64usize; let mut p = Params::new(n as u32, n as u32, 0.25);
    p.erode = 0.0; (p.mats[MUD].yield_pa, p.mats[MUD].bond_pa) = (0.0, 0.0);
    let start: Vec<Column> = (0..n * n).map(|i| { let mut h = [0; LAYERS]; h[MUD] = units(0.4) + (i as i32 * 7919 % 101 - 50) * units(0.0002); h[WATER] = units(1.0) - h[MUD]; Column { rock: units(1.0), h, kind: 0 } }).collect();
    let after = |between: f32| {
        // Made heavy only after the world is there: changing a number has to reach the law.
        let mut p = p; let mut w = World::new(&gpu, p, &start); (p.mats[WATER].rho, p.mats[LAVA].mu) = (2500.0, between); w.set(&gpu, p); let mass = w.mass(&gpu);
        w.run(&gpu, &[], &[], 1200); assert_eq!(w.mass(&gpu), mass);
        let c = w.columns(&gpu); let m = c.iter().map(|c| metres(c.h[MUD])).sum::<f64>() / c.len() as f64; (c.iter().map(|c| (metres(c.h[MUD]) - m).powi(2)).sum::<f64>() / c.len() as f64).sqrt() * 1e3
    };
    // The bumps are 5.8 mm at first. A material that could hold the two apart changes nothing while there is none of it.
    let (free, held) = (after(0.0), after(0.6)); println!("bumps in mud under heavier brine after 10 s: {free:.2} mm, {held:.2} mm");
    assert!(free < 2.0 && (free - held).abs() < 0.01 * free);
}

/// Lava on mud, both without yield stress, settles to the exact speeds of two thick liquids shearing one over the other.
#[test]
fn thick_liquids_shear_one_over_the_other() {
    let mut p = cold();
    for k in [MUD, LAVA] { p.mats[k].yield_pa = 0.0; }
    (p.mats[MUD].bond_pa, p.mats[MUD].eta, p.mats[LAVA].eta) = (0.0, 2000.0, 5000.0);
    let (mud, lava, g) = (0.2, 0.3, 9.81);
    let v = run(p, [0.0, 0.0, mud, lava, 0.0, 0.0], 600);
    let foot = (1800.0 * mud + 2700.0 * lava) * g * SLOPE * mud / (3.0 * 2000.0);
    close("mud, carrying lava", v[MUD], foot);
    close("lava, riding mud", v[LAVA], foot + 2700.0 * lava * g * SLOPE * (lava / (3.0 * 5000.0) + mud / (3.0 * 2000.0)));
}

/// Meltwater under snow does not turn a slope into ice. The snow stands on the ground through it, a little lighter,
/// until there is enough water to float it.
#[test]
fn snow_grips_through_shallow_water() {
    let mut p = cold();
    (p.mats[SNOW].mu, p.mats[SNOW].yield_pa, p.mats[SAND].seep) = (0.2, 0.0, 0.0);
    let snow = |water: f64| run(p, [0.0, 0.5, 0.0, 0.0, water, 0.4], 6)[SNOW];
    // 0.4 m of snow weighs as much as 0.12 m of water. Six steps, before the water gets away.
    let (dry, film, deep) = (snow(0.0), snow(0.001), snow(0.3));
    println!("snow on a slope: {dry:.4} m/s dry, {film:.4} over 1 mm of water, {deep:.4} afloat");
    close("snow, dry", dry, (SLOPE - 0.2) * 9.81 * 0.05);
    close("snow, over a film", film, (SLOPE - 0.2 * (1.0 - 0.001 / 0.12)) * 9.81 * 0.05);
    close("snow, afloat", deep, SLOPE * 9.81 * 0.05);
}

/// Snow, water, mud and sand at once: an absent layer, or one too thin to matter, changes nothing for the others.
#[test]
fn absent_and_thin_layers_leave_no_trace() {
    let mut p = cold();
    (p.mats[SAND].mu, p.mats[MUD].yield_pa, p.mats[MUD].bond_pa) = (0.1, 0.0, 0.0);
    let with = |mud: f64| run(p, [0.0, 0.5, mud, 0.0, 0.0, 0.2], 120);
    let (none, thin) = (with(0.0), with(0.00004));
    println!("no mud between: sand {:.5}, snow {:.5}; 0.04 mm of mud: sand {:.5}, snow {:.5}", none[SAND], none[SNOW], thin[SAND], thin[SNOW]);
    assert!((none[SAND] - thin[SAND]).abs() < 2e-3 && (none[SNOW] - thin[SNOW]).abs() < 2e-3);
}

/// Snow that rides along is not sheared, so it stays bonded. Snow that slides is, and does not.
#[test]
fn riding_does_not_break_bonds() {
    let left = |mu: f32| {
        let mut p = cold();
        (p.mats[SAND].mu, p.mats[SNOW].mu, p.mats[SNOW].yield_pa, p.mats[SNOW].bond_pa, p.mats[SNOW].heal) = (0.1, mu, 0.0, 10.0, 0.0);
        let cols: Vec<Column> = (0..4096).map(|i| Column { rock: units(20.0 - SLOPE * ((i % 256) as f64 + 0.5) * 0.1), h: [0.0, 0.5, 0.0, 0.0, 0.0, 0.2].map(units), kind: 0 }).collect();
        let w = World::new(gpu(), p, &cols);
        w.run(gpu(), &[&w.edits(gpu(), &(0..4096).map(|i| Edit { bond: bonded(200), ..Edit::new(i) }).collect::<Vec<_>>())], &[], 60);
        w.held(gpu())[256 * 8 + 128][BOND].to_le_bytes()[3]
    };
    let (rides, slides) = (left(0.45), left(0.02));
    println!("snow bonds after half a second, from 200: riding {rides}, sliding {slides}");
    assert!(rides >= 195 && slides == 0);
}

/// Sand and snow asleep on a slope. The sand under the snow loses its grip: both must go when never-sleeping ground does.
#[test]
fn a_sleeping_stack_wakes_on_time() {
    for layer in [SAND, SNOW] {
        let first = |rest: u32| {
            let mut p = cold(); p.rest[0] = rest;
            let cols: Vec<Column> = (0..4096).map(|i| Column { rock: units(20.0 - SLOPE * ((i % 256) as f64 + 0.5) * 0.1), h: [0.0, 0.5, 0.0, 0.0, 0.0, 0.2].map(units), kind: 0 }).collect();
            let mut w = World::new(gpu(), p, &cols);
            w.run(gpu(), &[], &[], 128);
            if rest < 128 { assert_eq!(w.awake(gpu()), 0, "should be asleep"); }
            // A little less grip at each look; it lets go once friction is under the slope.
            (1..200).find(|_| { p.mats[layer].mu -= 0.01; w.set(gpu(), p); w.run(gpu(), &[], &[], 64); w.speeds(gpu())[256 * 8 + 128][0][SNOW] > 1e-3 }).unwrap() as i32
        };
        let (awake, asleep) = (first(u32::MAX), first(20));
        println!("layer {layer} loses grip: never-sleeping stack moves at look {awake}, sleeping one at {asleep}");
        assert!((awake - asleep).abs() <= 2);
    }
}

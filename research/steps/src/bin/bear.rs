//! How much can the engine's ground bear? A square plate stands on flat ground, and the load at which the ground gives way
//! is looked for, at three sizes of cell. The load that real ground bears does not depend on the cells.
//!
//! Cohesive ground without friction: a strip bears (2 + pi) c = 5.14 c (Prandtl), and a square about 1.2 times that. The
//! ground beside it alone, held by Rankine's wedges, already gives 4 c. Ground, not the plate, is measured: how far the
//! columns under the plate went down, as the plate's own height hides the sag of its spring.
use matter::*;

fn sinks(gpu: &Gpu, soft: usize, c: f32, cell: f32, wide: f32, deep: f64, load: f32) -> (f64, f64) {
    let n = ((6.4 / cell / 16.0).ceil() as u32 * 16).max(32);
    let mut p = Params::new(n, n, cell);
    p.dt = cell / 12.0;
    if soft == MUD {
        (p.mats[MUD].yield_pa, p.mats[MUD].bond_pa) = (c, 0.0);
    }
    let mut h = [0; LAYERS];
    h[soft] = units(deep);
    let mut w = World::new(gpu, p, &vec![Column { rock: units(0.5), h, kind: 0 }; (n * n) as usize]);
    let mid = (n / 2) as f32 * cell;
    w.place(gpu, &[Thing::new([mid, mid], 0.5 + deep, [wide, wide], load * wide * wide / p.g)]);
    w.run(gpu, &[], &[], (3.0 / p.dt) as u32);
    let half = (0.5 * wide / cell).round() as u32;
    let under: Vec<f64> = w.columns(gpu).iter().enumerate().filter(|(i, _)| {
        let (x, y) = (*i as u32 % n, *i as u32 / n);
        (n / 2 - half..n / 2 + half).contains(&x) && (n / 2 - half..n / 2 + half).contains(&y)
    }).map(|(_, k)| deep - metres(k.h[soft] + k.h[RUBBLE])).collect();
    (under.iter().sum::<f64>() / under.len() as f64, w.things(gpu)[0].give as f64)
}

fn main() {
    let gpu = Gpu::new();
    println!("{}\nsinking of the ground under a 0.8 m plate after 3 s, mm\n", gpu.name);
    let loads = [0.1f32, 0.25, 0.5, 1.0, 2.0, 4.0, 6.0, 8.0];
    println!("mud without friction, strength 5 kPa. Load as a multiple of the strength; real ground holds up to about 6");
    println!("{:>6} {:>6} {}", "deep", "cell", loads.map(|l| format!("{l:>8}")).concat());
    for deep in [0.4, 1.6] {
        for cell in [0.2, 0.1, 0.0666667] {
            println!("{deep:>6} {cell:>6.3} {}", loads.map(|l| format!("{:>8.1}", 1e3 * sinks(&gpu, MUD, 5e3, cell, 0.8, deep, 5e3 * l).0)).concat());
        }
    }
    let loads = [0.5f32, 1.0, 2.0, 4.0, 8.0, 16.0];
    println!("\ndry sand, friction 0.6. Load as a multiple of the weight of sand as deep as the plate is wide; real sand holds about 6 to 10");
    println!("{:>6} {:>6} {}", "deep", "cell", loads.map(|l| format!("{l:>8}")).concat());
    for cell in [0.2, 0.1, 0.0666667] {
        println!("{:>6} {cell:>6.3} {}", 1.6, loads.map(|l| format!("{:>8.1}", 1e3 * sinks(&gpu, SAND, 0.0, cell, 0.8, 1.6, 1600.0 * 9.81 * 0.8 * l).0)).concat());
    }
}

//! Load that ground 1.6 m deep bears, put on its columns directly, so no body and no spring takes part. A strip 1.6 m wide.
use matter::*;
fn main() {
    let gpu = Gpu::new(); let fade = [0.0f32, 0.64];
    println!("deepest sink under the load after 1 s and 3 s, and mean sink after 3 s, mm");
    for (name, soft, of, loads) in [("mud 5 kPa, x strength", MUD, 5e3f32, [1.0f32, 2.0, 3.0, 3.6, 4.4, 6.0]), ("sand, kPa", SAND, 1e3, [25.0, 50.0, 80.0, 100.0, 140.0, 250.0])] { for taper in fade { for cell in [0.2f32, 0.1, 0.05] {
        let (wide, tall) = (((9.6 / cell / 16.0).ceil() as u32) * 16, 16u32); let mut p = Params::new(wide, tall, cell); p.dt = cell / 12.0;
        if soft == MUD { (p.mats[MUD].yield_pa, p.mats[MUD].bond_pa) = (5e3, 0.0); }
        let mid = wide as f32 * cell * 0.5; print!("{name:<24} fades {taper:<5} {cell:<5}");
        for load in loads {
            let columns: Vec<Column> = (0..wide * tall).map(|i| { let x = ((i % wide) as f32 + 0.5) * cell - mid; let out = x.abs() - 0.8;
                let part = if out < 0.0 { 1.0 } else if out < taper { 1.0 - out / taper } else { 0.0 };
                let mut h = [0; LAYERS]; h[soft] = units(1.6); Column { rock: units(1.0), h, kind: ((load * of * part / p.g * 4.0).round() as u32) << 2 } }).collect();
            let w = World::new(&gpu, p, &columns); let at = (tall / 2 * wide + wide / 2) as usize; let one = (1.0 / p.dt).round() as u32;
            let half = (0.8 / cell).round() as usize; 
            let sunk = |w: &World| { let k = w.columns(&gpu); let d: Vec<f64> = (at - half..at + half).map(|i| 1.6 - metres(k[i].h[soft] + k[i].h[RUBBLE])).collect(); (d.iter().fold(0.0f64, |m, &v| m.max(v)), d.iter().sum::<f64>() / d.len() as f64) };
            w.run(&gpu, &[], &[], one); let a = sunk(&w); w.run(&gpu, &[], &[], 2 * one); let b = sunk(&w);
            let v = w.speeds(&gpu).iter().flatten().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
            let _ = v; print!(" | {load:>4}: {:>5.0} {:>5.0} {:>5.0}", 1e3 * a.0, 1e3 * b.0, 1e3 * b.1);
        }
        println!();
    } } }
}

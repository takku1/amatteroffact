//! One block on a metre of dry sand, at three time steps, two cell sizes and six loads. Prints how much the ground still
//! moves after 4 to 5 s. It should come to rest whatever the step.
use matter::*;
fn main() {
    let gpu = Gpu::new();
    for (dx, half) in [(0.1f32, 0.25f32), (0.2, 0.5)] {
        for load in [2.0f32, 4.0, 8.0, 16.0, 32.0, 64.0] {
            let mut out = vec![];
            for finer in [1u32, 2, 4] {
                let mut p = Params::new(64, 64, dx);
                p.dt /= finer as f32;
                let mut h = [0; LAYERS];
                h[SAND] = units(1.0);
                let mut w = World::new(&gpu, p, &vec![Column { rock: units(0.5), h, kind: 0 }; 64 * 64]);
                w.place(
                    &gpu,
                    &[Thing::new([32.0 * dx, 32.0 * dx], 1.5, [2.0 * half, 2.0 * half], load * 1000.0 * 4.0 * half * half)],
                );
                let mut late = 0.0;
                for i in 0..50 {
                    w.run(&gpu, &[], &[], 12 * finer);
                    if i < 40 {
                        continue;
                    }
                    let e = |c: &Column, v: &[[f32; LAYERS]; 2]| {
                        800.0 * metres(c.h[SAND]) * (dx * dx * (v[0][SAND].powi(2) + v[1][SAND].powi(2))) as f64
                    };
                    late += w.columns(&gpu).iter().zip(&w.speeds(&gpu)).map(|(c, v)| e(c, v)).sum::<f64>() / 10.0;
                }
                out.push(format!("{late:9.3}"));
            }
            println!("cells {dx} m, {load:>3} t/m2: ground still moves with {} J at 1/120, 1/240, 1/480 s", out.join(", "));
        }
    }
}

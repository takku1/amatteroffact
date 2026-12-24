//! Twelve identical worlds with one crate on snow, stepped side by side. Prints each world that parts from the first, and
//! in which numbers. It shows up best with three or four of these programs running at once.
use matter::*;
const NAMES: [&str; 17] =
    ["x", "y", "z", "mass", "vx", "vy", "vz", "grip", "hx", "hy", "bears", "spot", "px", "py", "pz", "give", "stiff"];
fn main() {
    let gpu = Gpu::new();
    let mut p = Params::new(192, 64, 0.1);
    p.air_c = -5.0;
    let mut h = [0; LAYERS];
    h[SNOW] = units(0.5);
    let cols = vec![Column { rock: units(0.5), h, kind: 0 }; 192 * 64];
    let worlds: Vec<World> = (0..12)
        .map(|_| {
            let mut w = World::new(&gpu, p, &cols);
            w.place(&gpu, &[Thing::new([1.6, 3.2], 1.0, [0.5, 0.5], 150.0)]);
            w
        })
        .collect();
    let mut parted = [false; 12];
    for step in 1..=450 {
        let now: Vec<[u32; 20]> = worlds
            .iter()
            .map(|w| {
                w.run(&gpu, &[], &[], 1);
                bytemuck::cast(w.things(&gpu)[0])
            })
            .collect();
        for i in 1..12 {
            if !parted[i] && now[i] != now[0] {
                parted[i] = true;
                let off: Vec<_> = (0..17)
                    .filter(|&k| now[i][k] != now[0][k])
                    .map(|k| (NAMES[k], now[i][k] as i64 - now[0][k] as i64))
                    .collect();
                println!("world {i} parted at step {step}, by these last places: {off:?}");
            }
        }
    }
    println!("{} of 11 worlds parted from the first", parted.iter().filter(|x| **x).count());
}

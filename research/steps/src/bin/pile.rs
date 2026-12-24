//! A long bank of loose sand on rock falls down. Where does it come to rest?
use matter::*;
fn main() {
    let gpu = Gpu::new();
    for cell in [0.2f32, 0.1] {
        let mut p = Params::new(128, 16, cell); p.air_c = -5.0; p.dt = cell / 12.0;
        let cols: Vec<Column> = (0..128 * 16).map(|i| { let mut h = [0; LAYERS]; if i % 128 < 64 { h[SAND] = units(1.0); } Column { rock: units(1.0), h, kind: 0 } }).collect();
        let w = World::new(&gpu, p, &cols);
        for t in [1u32, 10] { w.run(&gpu, &[], &[], (t as f32 / p.dt) as u32);
            let c = w.columns(&gpu); let r = (8 * 128 + 64 - (1.2 / cell) as usize)..(8 * 128 + 64 + (2.4 / cell) as usize);
            println!("cell {cell}, {t} s, {} awake: {}", w.awake(&gpu), c[r].iter().map(|c| format!("{:.2} ", metres(c.h[SAND] + c.h[RUBBLE]))).collect::<String>());
        }
    }
}

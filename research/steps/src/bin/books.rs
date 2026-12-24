//! Energy account for each GPU pass: a block on a metre of dry sand. Arguments: load t/m2, how many times finer the step is,
//! cell size m, seconds. Ground motion and height, and motion and height of the block, all in J.
use matter::*;
use std::collections::BTreeMap;
const N: usize = 64;
fn kinetic(p: &Params, c: &[Column], v: &[[[f32; LAYERS]; 2]]) -> f64 {
    let a = (p.dx as f64).powi(2); let mut e = 0.0;
    for i in 0..c.len() { for d in 0..2 { let j = i + if d == 0 { 1 } else { N }; if (d == 0 && i % N == N - 1) || j >= c.len() { continue; }
        for k in 0..LAYERS { let h = 0.5 * (metres(c[i].h[k]) + metres(c[j].h[k])); e += 0.5 * p.mats[k].rho as f64 * h * a * (v[i][d][k] as f64).powi(2); } } }
    e
}
fn height(p: &Params, c: &[Column]) -> f64 {
    c.iter().map(|c| { let mut z = metres(c.rock); (0..LAYERS).map(|k| { let h = metres(c.h[k]); let e = p.mats[k].rho as f64 * h * (z + h / 2.0); z += h; e }).sum::<f64>() }).sum::<f64>() * p.g as f64 * (p.dx as f64).powi(2)
}
fn main() {
    let gpu = Gpu::new(); let arg: Vec<f32> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect(); let (load, finer, dx) = (arg[0], arg[1] as u32, arg[2]); let secs = arg[3];
    let mut p = Params::new(N as u32, N as u32, dx); p.dt /= finer as f32;
    let mut h = [0; LAYERS]; h[SAND] = units(1.0); let half = 0.25 * dx / 0.1;
    let mut w = World::new(&gpu, p, &vec![Column { rock: units(0.5), h, kind: 0 }; N * N]);
    w.place(&gpu, &[Thing::new([32.0 * dx, 32.0 * dx], 1.5, [2.0 * half, 2.0 * half], load * 1000.0 * 4.0 * half * half)]);
    let steps = (secs / p.dt).round() as u32; let mut book: BTreeMap<String, [f64; 4]> = BTreeMap::new(); let mut rows = vec![];
    let body = |t: &Thing| (0.5 * t.mass as f64 * t.speed.iter().map(|x| (*x as f64).powi(2)).sum::<f64>(), t.mass as f64 * p.g as f64 * t.height());
    let c = w.columns(&gpu); let mut now = [kinetic(&p, &c, &w.speeds(&gpu)), height(&p, &c), 0.0, 0.0]; let b = body(&w.things(&gpu)[0]); now[2] = b.0; now[3] = b.1; let start = now;
    for s in 0..steps {
        w.step_by_step(&gpu, |name| { if !["press", "drive", "friction", "commit"].contains(&name) { return; }
            let c = w.columns(&gpu); let v = if name == "drive" { w.free_speeds(&gpu) } else { w.speeds(&gpu) }; let b = body(&w.things(&gpu)[0]);
            let next = [kinetic(&p, &c, &v), height(&p, &c), b.0, b.1]; let e = book.entry(name.into()).or_default(); for i in 0..4 { e[i] += next[i] - now[i]; } now = next; });
        if s % (steps / 20).max(1) == 0 { let t = w.things(&gpu)[0]; rows.push(format!("{:.2} s: ground moves {:8.1} J | thing at {:7.3} m, z {:8.3}, give {:7.3}, vz {:6.2}, bears {:8.0} N of {:.0}", (s + 1) as f32 * p.dt, now[0], t.height(), metres(t.z), t.give, t.speed[2], t.bears, t.mass * p.g)); }
    }
    println!("load {load} t/m2, step 1/{} s, cells {dx} m, {secs} s", 120 * finer);
    println!("pass       ground motion   ground height   thing motion   thing height"); for (n, e) in &book { println!("{n:9} {:>14.1} {:>15.1} {:>14.1} {:>14.1}", e[0], e[1], e[2], e[3]); }
    println!("total now less start: {:.1} J", now.iter().sum::<f64>() - start.iter().sum::<f64>()); for r in rows { println!("  {r}"); }
}

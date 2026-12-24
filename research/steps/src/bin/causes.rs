//! Energy account by cause, not by pass. Over a step a face goes from speed a to b in several pushes; each push does the
//! work mass x (a + b) / 2 x push, and these add up exactly to the change in motion. So every cause is measured by itself:
//! what presses, what is carried along, what rubs. Arguments: `block` load t/m2, times finer, seconds; or `wave` depth m,
//! times finer, seconds. All in J.
use matter::*;
const N: usize = 64;
type V = Vec<[[f32; LAYERS]; 2]>;
fn faces() -> impl Iterator<Item = (usize, usize, usize)> { (0..N * N).flat_map(|i| (0..2).map(move |d| (i, d, i + if d == 0 { 1 } else { N }))).filter(|&(i, d, j)| j < N * N && !(d == 0 && i % N == N - 1)) }
fn mass(p: &Params, c: &[Column], i: usize, j: usize, k: usize) -> f64 { 0.5 * (metres(c[i].h[k]) + metres(c[j].h[k])) * p.mats[k].rho as f64 * (p.dx as f64).powi(2) }
fn height(p: &Params, c: &[Column]) -> f64 {
    c.iter().map(|c| { let mut z = metres(c.rock); (0..LAYERS).map(|k| { let h = metres(c.h[k]); let e = p.mats[k].rho as f64 * h * (z + h / 2.0); z += h; e }).sum::<f64>() }).sum::<f64>() * p.g as f64 * (p.dx as f64).powi(2)
}
/// Change in speed that pressure gives a layer in one step: the same sum as in the shader, for ground without water in it.
fn push(p: &Params, a: &Column, b: &Column, on: (f32, f32), k: usize) -> f64 {
    let floor = |c: &Column| metres(c.rock) + (0..k).map(|j| metres(c.h[j])).sum::<f64>(); let sill = floor(a).max(floor(b)); let over = |c: &Column| (floor(c) + metres(c.h[k]) - sill).max(0.0);
    let load = |c: &Column, on: f32| on as f64 + (k + 1..LAYERS).map(|j| p.mats[j].rho as f64 * metres(c.h[j])).sum::<f64>();
    -(p.g * p.dt / p.dx) as f64 * (over(b) - over(a) + (load(b, on.1) - load(a, on.0)) / p.mats[k].rho as f64)
}
fn main() {
    let gpu = Gpu::new(); let a: Vec<String> = std::env::args().skip(1).collect(); let x = |i: usize| a[i].parse::<f64>().unwrap(); let block = a[0] == "block";
    let mut p = Params::new(N as u32, N as u32, if block { 0.1 } else { 0.25 }); p.dt /= x(2) as f32; let l = N as f64 * p.dx as f64;
    let cols: Vec<Column> = (0..N * N).map(|i| { let mut h = [0; LAYERS]; if block { h[SAND] = units(1.0) } else { h[WATER] = units(x(1) as f32 as f64 + 0.05 * x(1) * (std::f64::consts::PI * ((i % N) as f64 + 0.5) * p.dx as f64 / l).cos()) } Column { rock: units(0.5), h, kind: 0 } }).collect();
    let mut w = World::new(&gpu, p, &cols); if block { w.place(&gpu, &[Thing::new([3.2, 3.2], 1.5, [0.5, 0.5], x(1) as f32 * 250.0)]); }
    let (mut c, mut v): (Vec<Column>, V) = (w.columns(&gpu), w.speeds(&gpu)); let mut thing = w.things(&gpu).first().copied(); let steps = (x(3) / p.dt as f64).round() as usize;
    let (mut contact, mut pressure, mut carried, mut rubbed, mut rub_up, mut rose, mut remass) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0); let (mut faster, mut fell, mut seen, mut leaned, mut upstream) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let ground = |c: &[Column], v: &V| faces().map(|(i, d, j)| (0..LAYERS).map(|k| 0.5 * mass(&p, c, i, j, k) * (v[i][d][k] as f64).powi(2)).sum::<f64>()).sum::<f64>(); let first = ground(&c, &v) + height(&p, &c);
    let mut peak = 0f64;
    for _ in 0..steps {
        let (mut hit, mut star, mut end, mut next, mut loaded) = (v.clone(), vec![], vec![], vec![], c.clone()); let mut on = vec![0.0; N * N];
        w.step_by_step(&gpu, |n| match n { "press" => { hit = w.speeds(&gpu); loaded = w.columns(&gpu); on = w.loads(&gpu); } "drive" => star = w.free_speeds(&gpu), "friction" => end = w.speeds(&gpu), "commit" => next = w.columns(&gpu), _ => {} });
        for (i, d, j) in faces() { let mut face = 0.0; for k in 0..LAYERS {
            let m = mass(&p, &c, i, j, k); if m == 0.0 { continue; } let u = |v: &V| v[i][d][k] as f64; let mid = 0.5 * m * (u(&v) + u(&end)); let g = push(&p, &loaded[i], &loaded[j], (on[i], on[j]), k);
            { let floor = |c: &Column| metres(c.rock) + (0..k).map(|j| metres(c.h[j])).sum::<f64>(); let sill = floor(&loaded[i]).max(floor(&loaded[j])); let from = if u(&end) > 0.0 { &loaded[i] } else { &loaded[j] }; upstream += u(&end) * g * (floor(from) + metres(from.h[k]) - sill).max(0.0) * p.mats[k].rho as f64 * (p.dx as f64).powi(2); }
            contact += mid * (u(&hit) - u(&v)); pressure += mid * g; carried += mid * (u(&star) - u(&hit) - g); face += mid * (u(&end) - u(&star));
            remass += 0.5 * (mass(&p, &next, i, j, k) - m) * u(&end).powi(2); }
            rubbed += face; if face > 0.0 { rub_up += face; } }
        // What the load on top gives the ground: its weight times how far the surface under it went down. Read from the columns alone.
        let top = |c: &Column| metres(c.rock) + c.h.iter().map(|&h| metres(h)).sum::<f64>(); leaned += (0..N * N).map(|i| on[i] as f64 * (top(&loaded[i]) - top(&next[i]))).sum::<f64>() * p.g as f64 * (p.dx as f64).powi(2);
        rose += height(&p, &next) - height(&p, &c);
        if let Some(t) = thing { let n = w.things(&gpu)[0]; let e = |t: &Thing| 0.5 * t.mass as f64 * t.speed.iter().map(|x| (*x as f64).powi(2)).sum::<f64>(); let mg = t.mass as f64 * p.g as f64;
            faster += e(&n) - e(&t); fell += mg * (metres(n.z) - metres(t.z)); seen += mg * (n.height() - t.height()) as f64; thing = Some(n); }
        c = next; v = end; peak = peak.max(ground(&c, &v));
    }
    println!("{} | step 1/{} s, {} s", a.join(" "), 120.0 * x(2), x(3));
    println!("GROUND  pushed by the block {contact:.1} | pressure {pressure:.1} | carried along {carried:.1} | rubbing {rubbed:.1} (of it upward {rub_up:.2}) | mass moved under a speed {remass:.1}");
    println!("        height gained {rose:.1}; the load on top gave {leaned:.1}; pressure should be the one less the other, so the method made {:.1}", pressure + rose - leaned);
    println!("        the same pressure on the matter that really crossed (depth upstream, not the mean of two): {upstream:.1}; that leaves {:.1}", upstream + rose - leaned);
    println!("        motion now {:.1}, most {peak:.1}; motion and height, now less start {:.1}", ground(&c, &v), ground(&c, &v) + height(&p, &c) - first);
    if let Some(t) = thing { println!("BLOCK   motion gained {faster:.1} | its inner position lost {:.1} of height, the shown one {:.1} | shown {:.2} m, inner {:.2} m", -fell, -seen, t.height(), metres(t.z)); }
}

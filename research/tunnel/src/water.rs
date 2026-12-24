//! Water in all connected spaces at once, open or full to the roof. The unknown is the head e; a space holds clamp(e - foot, 0, height).
//! Flow and storage are solved together (after Casulli and Stelling), then whole units move. Not in here: trapped air, the push of
//! moving water on itself (no jets or eddies), soaking into the ground, and the time water needs to fall down a shaft.
use crate::matter::*;

pub const G: f64 = 9.81;
const N: f64 = 0.03; // Manning roughness
struct Link { i: usize, j: usize, sill: f64, roof: f64, u: f64, side: usize }
#[derive(Clone, Copy, Debug, Default)]
pub struct Flowed { pub steps: usize, pub rounds: usize, pub most_rounds: usize, pub loose: usize, pub fastest: f64, pub cut: i64, pub head: f64, pub nodes: usize }

/// `springs`: columns and units per step let in at the top. `drains`: columns whose open water leaves.
pub fn flow(w: &mut World, seconds: f64, dt: f64, springs: &[(usize, i32)], drains: &[usize]) -> Flowed {
    let mut first = vec![0; w.c.len() + 1]; let mut r: Vec<Room> = vec![]; for i in 0..w.c.len() { r.extend(rooms(&w.c[i])); first[i + 1] = r.len(); }
    let n = r.len(); let lo: Vec<f64> = r.iter().map(|r| metres(r.lo)).collect(); let hi: Vec<f64> = r.iter().map(|r| metres(r.hi)).collect(); let cap: Vec<i64> = r.iter().map(|r| (r.hi - r.lo) as i64).collect();
    let mut v: Vec<i64> = r.iter().map(|r| r.water as i64).collect(); let mut links = vec![]; let mut of: Vec<Vec<usize>> = vec![vec![]; n];
    for c in 0..w.c.len() { for d in 0..2 { let Some(o) = w.beside(c)[d] else { continue };
        for i in first[c]..first[c + 1] { for j in first[o]..first[o + 1] {
            let (sill, roof) = (r[i].lo.max(r[j].lo), r[i].hi.min(r[j].hi)); if roof <= sill { continue; }
            // A space whose foot has moved keeps the speed of the nearest one it had.
            let u = w.u[2 * c + d].iter().min_by_key(|s| (s.a as i64 - r[i].lo as i64).abs() + (s.b as i64 - r[j].lo as i64).abs()).map_or(0.0, |s| s.u);
            of[i].push(links.len()); of[j].push(links.len()); links.push(Link { i, j, sill: metres(sill), roof: metres(roof), u, side: 2 * c + d });
        } } } }
    let mut e: Vec<f64> = (0..n).map(|i| lo[i] + v[i] as f64 * 1e-6).collect(); let mut out = Flowed { nodes: n, ..Default::default() }; let (dx, k) = (w.dx, G * dt / w.dx);
    let m = links.len(); let (mut t, mut f, mut a, mut q) = (vec![0.0; m], vec![0.0; m], vec![0.0; m], vec![0i64; m]); let mut fall = vec![0i8; m];
    let steps = (seconds / dt).round() as usize; let mut slot = vec![usize::MAX; n];
    for _ in 0..steps {
        for &(c, u) in springs { let i = first[c + 1] - 1; v[i] += u as i64; w.came += u as i64; e[i] += u as f64 * 1e-6; }
        for &c in drains { let i = first[c + 1] - 1; w.left += v[i]; v[i] = 0; e[i] = lo[i]; }
        // Who takes part: spaces with water, and those beside them.
        let mut on = vec![]; for s in slot.iter_mut() { *s = usize::MAX; }
        for i in 0..n { if v[i] > 0 { if slot[i] == usize::MAX { slot[i] = 0; on.push(i); } for &l in &of[i] { let j = links[l].i + links[l].j - i; if slot[j] == usize::MAX { slot[j] = 0; on.push(j); } } } }
        on.sort_unstable(); for (s, &i) in on.iter().enumerate() { slot[i] = s; }
        let mut live: Vec<usize> = on.iter().flat_map(|&i| of[i].iter().copied()).filter(|&l| slot[links[l].i] != usize::MAX && slot[links[l].j] != usize::MAX).collect(); live.sort_unstable(); live.dedup();
        for &l in &live {
            let x = &mut links[l]; let up = if x.u > 0.0 || (x.u == 0.0 && e[x.i] >= e[x.j]) { x.i } else { x.j }; let down = x.i + x.j - up;
            let level = |i: usize| lo[i] + v[i] as f64 * 1e-6; let deep = (level(up).min(x.roof) - x.sill).max(0.0); a[l] = deep; fall[l] = 0; t[l] = 0.0; f[l] = 0.0;
            if deep <= 1e-6 { x.u = 0.0; continue; }
            let wet = if level(up) >= x.roof - 1e-6 { deep / 2.0 } else { deep }; let drag = 1.0 / (1.0 + G * N * N * x.u.abs() * dt / wet.powf(4.0 / 3.0));
            if e[down] < x.sill { // free fall over an edge: nothing below pushes back, and the speed at the edge is that of a wave
                let way = if up == x.i { 1.0 } else { -1.0 }; let speed = (drag * (x.u.abs() + k * (e[up] - x.sill).max(0.0))).min((G * deep).sqrt()); x.u = way * speed; f[l] = deep * x.u * dt / dx; fall[l] = 1;
            } else { t[l] = G * deep * dt * dt / dx / dx * drag; f[l] = deep * x.u * drag * dt / dx; x.u *= drag; a[l] = deep * drag; }
        }
        // Rounds of a linear solve: each fixes which spaces are full, until none changes.
        let s = on.len(); let (mut x, mut b, mut dg, mut p) = (vec![0.0; s], vec![0.0; s], vec![0.0; s], vec![0.0; s]); for (s, &i) in on.iter().enumerate() { x[s] = e[i]; }
        let mut round = 0;
        loop {
            for (s, &i) in on.iter().enumerate() { p[s] = if x[s] >= hi[i] || (x[s] < lo[i] && v[i] == 0) { 1e-9 } else { 1.0 }; b[s] = v[i] as f64 * 1e-6 - (x[s] - lo[i]).clamp(0.0, hi[i] - lo[i]) + p[s] * x[s]; dg[s] = p[s]; }
            for &l in &live { let (i, j) = (slot[links[l].i], slot[links[l].j]); b[i] -= f[l]; b[j] += f[l]; dg[i] += t[l]; dg[j] += t[l]; }
            let mul = |x: &[f64], y: &mut [f64]| { for s in 0..x.len() { y[s] = p[s] * x[s]; } for &l in &live { if t[l] > 0.0 { let (i, j) = (slot[links[l].i], slot[links[l].j]); let q = t[l] * (x[i] - x[j]); y[i] += q; y[j] -= q; } } };
            let old = x.clone(); let mut y = vec![0.0; s]; mul(&x, &mut y); let mut res: Vec<f64> = (0..s).map(|i| b[i] - y[i]).collect(); let mut z: Vec<f64> = (0..s).map(|i| res[i] / dg[i]).collect(); let mut d = z.clone(); let mut rz: f64 = (0..s).map(|i| res[i] * z[i]).sum();
            for _ in 0..2000 {
                if res.iter().fold(0.0f64, |m, r| m.max(r.abs())) < 1e-10 { break; }
                mul(&d, &mut y); let al = rz / (0..s).map(|i| d[i] * y[i]).sum::<f64>(); for i in 0..s { x[i] += al * d[i]; res[i] -= al * y[i]; z[i] = res[i] / dg[i]; }
                let new: f64 = (0..s).map(|i| res[i] * z[i]).sum(); let be = new / rz; rz = new; for i in 0..s { d[i] = z[i] + be * d[i]; }
            }
            round += 1; out.rounds += 1;
            if (0..s).all(|i| (x[i] - old[i]).abs() < 1e-7) { break; } if round == 25 { out.loose += 1; break; }
        }
        out.most_rounds = out.most_rounds.max(round);
        for (s, &i) in on.iter().enumerate() { e[i] = x[s]; if x[s] > hi[i] { out.head = out.head.max(x[s] - hi[i]); } }
        for &l in &live { let y = &mut links[l]; if fall[l] == 0 && t[l] > 0.0 { let drag = t[l] / (G * dt * dt / dx / dx) / a[l] * a[l]; let deep = drag; let kd = a[l]; let free = kd; let _ = (deep, free);
                let share = f[l] + t[l] * (e[y.i] - e[y.j]); // metres of water this step
                y.u += (e[y.i] - e[y.j]) * k * t[l] / (G * dt * dt / dx / dx) / DEEP(links_deep(y, &v, &lo));
                q[l] = (share * 1e6).round() as i64;
            } else { q[l] = (f[l] * 1e6).round() as i64; }
            out.fastest = out.fastest.max(y.u.abs()); }
        settle_units(&live, &links, &mut q, &mut v, &cap, &on, &of, &mut out);
        // A space with a free surface has its head where its water is.
        for &i in &on { if v[i] < cap[i] { e[i] = lo[i] + v[i] as f64 * 1e-6; } }
        out.steps += 1;
    }
    for s in w.u.iter_mut() { s.clear(); }
    for l in &links { if l.u != 0.0 && (v[l.i] > 0 || v[l.j] > 0) { w.u[l.side].push(Stream { a: r[l.i].lo, b: r[l.j].lo, u: l.u }); } }
    for c in 0..w.c.len() { let solids: Vec<Piece> = w.c[c].iter().filter(|p| p.m != WATER).copied().collect(); let water: Vec<(i32, i32)> = (first[c]..first[c + 1]).filter(|&i| v[i] > 0).map(|i| (r[i].lo, v[i] as i32)).collect(); w.c[c] = rebuild(solids, &water); }
    out
}

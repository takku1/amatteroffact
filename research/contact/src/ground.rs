//! Ground that remembers its sideways stress, for strength and for grains, in one direction and in two.
use crate::G;

/// `mu`: friction. `c`: strength, Pa. `k`: stiffness against squeezing, Pa. It sets how far ground gives, not what it bears.
#[derive(Clone, Copy)]
pub struct Ground { pub rho: f64, pub mu: f64, pub c: f64, pub k: f64 }
impl Ground {
    pub const MUD: Ground = Ground { rho: 1800.0, mu: 0.0, c: 5e3, k: 5e5 };
    pub const SAND: Ground = Ground { rho: 1600.0, mu: 0.6, c: 0.0, k: 5e6 };
    pub fn kp(&self) -> f64 { let r = self.mu + (1.0 + self.mu * self.mu).sqrt(); r * r }
    /// The least and the most that ground can press sideways under the upright stress `v`, Pa (Rankine).
    pub fn sideways(&self, v: f64) -> (f64, f64) { let r = self.kp().sqrt(); (v / (r * r) - 2.0 * self.c / r, v * r * r + 2.0 * self.c * r) }
    /// Load at which a line of columns `deep` gives way, if the load falls to nothing over `taper`: the ground beside it
    /// at its most, the ground under it at its least, and what the foot of the layer holds in between.
    pub fn bears(&self, deep: f64, taper: f64) -> f64 {
        let (w, r) = (self.rho * G * deep, self.kp().sqrt());
        let beside = self.sideways(0.5 * w).1 - 0.5 * w / (r * r) + 2.0 * self.c / r + (self.mu * w + self.c) * taper / deep;
        let falls = 1.0 / (r * r) - 0.5 * self.mu * taper / deep;
        if falls > 0.0 { beside / falls } else { f64::INFINITY }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Law { Face, Carried }

/// Fastest speed of a line of columns after `time`. The load is `q` up to 1.6 m and falls to nothing over `taper`.
pub fn line(g: Ground, law: Law, dx: f64, deep: f64, taper: f64, q: f64, time: f64) -> f64 {
    let n = (12.8 / dx) as usize;
    let load: Vec<f64> = (0..n).map(|i| { let x = (i as f64 + 0.5) * dx - 1.6; if x < 0.0 { q } else if x < taper { q * (1.0 - x / taper) } else { 0.0 } }).collect();
    let own = 0.5 * g.rho * G * deep;
    let dt = 0.3 * dx / (g.k / g.rho).sqrt();
    let (ka, kp) = (1.0 / g.kp(), g.kp());
    let mut u = vec![0.0; n];
    let mut s: Vec<f64> = load.iter().map(|l| l + own).collect();   // sideways stress. At first the same as upright
    for _ in 0..(time / dt) as usize {
        for i in 0..n - 1 {
            let step = (load[i] - load[i + 1]).abs();
            let foot = (g.mu * (0.5 * (load[i] + load[i + 1]) + 2.0 * own) + g.c) / deep;
            let (push, face) = if law == Law::Carried { (s[i] - s[i + 1], 0.0) } else { (load[i] - load[i + 1], if g.mu > 0.0 { ((1.0 - ka) * step + (kp - ka) * own).min(step) } else { 0.0 }) };
            let free = u[i] + push / dx / g.rho * dt;
            u[i] = free.signum() * (free.abs() - (foot + face / dx) / g.rho * dt).max(0.0);
        }
        if law == Law::Carried { for i in 0..n {
            let (lo, hi) = g.sideways(load[i] + own);
            s[i] = (s[i] - g.k * (u[i] - if i > 0 { u[i - 1] } else { 0.0 }) / dx * dt).clamp(lo, hi);
        } }
    }
    u.iter().fold(0.0, |m: f64, v| m.max(v.abs()))
}

/// Halves the way to the load at which `speed` passes 5 cm/s. `None` if even the most does not move it.
pub fn gives(most: f64, speed: impl Fn(f64) -> f64) -> Option<f64> {
    if speed(most) < 0.05 { return None; }
    let (mut lo, mut hi) = (0.0, most);
    for _ in 0..10 { let q = 0.5 * (lo + hi); if speed(q) < 0.05 { lo = q } else { hi = q } }
    Some(0.5 * (lo + hi))
}

/// The same seen from above, with a load `q` where `under` says so. Sideways stress is now a small table: along x, along y,
/// and shear at the corners. Without `shear` each direction stands alone.
pub fn plane(g: Ground, shear: bool, dx: f64, deep: f64, under: impl Fn(f64, f64) -> bool, q: f64, time: f64) -> f64 {
    let n = (6.4 / dx).round() as usize; let at = |x: usize, y: usize| y * n + x;
    let place = |i: usize| (i as f64 + 0.5) * dx - 3.2;
    let load: Vec<f64> = (0..n * n).map(|i| if under(place(i % n), place(i / n)) { q } else { 0.0 }).collect();
    let own = 0.5 * g.rho * G * deep; let dt = 0.2 * dx / (g.k / g.rho).sqrt();
    let (kp, sin) = (g.kp(), g.mu / (1.0 + g.mu * g.mu).sqrt()); let cos = (1.0 - sin * sin).sqrt(); let _ = kp;
    let (mut ux, mut uy) = (vec![0.0; n * n], vec![0.0; n * n]);          // at the right and the lower side
    let (mut sx, mut sy): (Vec<f64>, Vec<f64>) = (load.iter().map(|l| l + own).collect(), load.iter().map(|l| l + own).collect());
    let mut t = vec![0.0; n * n];                                          // at the lower right corner
    let mut keep = vec![1.0; n * n];
    for _ in 0..(time / dt) as usize {
        let (ox, oy) = (ux.clone(), uy.clone());
        for y in 0..n { for x in 0..n {
            let i = at(x, y);
            let foot = |j: usize| (g.mu * (0.5 * (load[i] + load[j]) + 2.0 * own) + g.c) / deep / g.rho * dt;
            if x + 1 < n {
                let up = if y > 0 { t[at(x, y - 1)] } else { 0.0 };
                let free = ox[i] + (sx[i] - sx[i + 1] - (t[i] - up)) / dx / g.rho * dt;
                let a = |x: usize, y: usize| oy[at(x, y)]; let over = 0.25 * (a(x, y) + a(x + 1, y) + if y > 0 { a(x, y - 1) + a(x + 1, y - 1) } else { 0.0 });
                ux[i] = free * (1.0 - foot(i + 1) / free.hypot(over).max(1e-30)).max(0.0);
            }
            if y + 1 < n {
                let left = if x > 0 { t[at(x - 1, y)] } else { 0.0 };
                let free = oy[i] + (sy[i] - sy[i + n] - (t[i] - left)) / dx / g.rho * dt;
                let a = |x: usize, y: usize| ox[at(x, y)]; let over = 0.25 * (a(x, y) + a(x, y + 1) + if x > 0 { a(x - 1, y) + a(x - 1, y + 1) } else { 0.0 });
                uy[i] = free * (1.0 - foot(i + n) / free.hypot(over).max(1e-30)).max(0.0);
            }
        } }
        for y in 0..n { for x in 0..n {
            let i = at(x, y);
            sx[i] -= g.k * dt / dx * (ux[i] - if x > 0 { ux[i - 1] } else { 0.0 });
            sy[i] -= g.k * dt / dx * (uy[i] - if y > 0 { uy[i - n] } else { 0.0 });
            // Stiff against shear by half as much as against squeezing. Pressure counts as positive, so shear has the other sign.
            if shear && x + 1 < n && y + 1 < n { t[i] -= 0.5 * g.k * dt / dx * (ux[i + n] - ux[i] + uy[i + 1] - uy[i]); }
        } }
        // No direction may press less or more than Rankine allows, nor two directions differ by more than the ground bears.
        for y in 0..n { for x in 0..n {
            let i = at(x, y); let (lo, hi) = g.sideways(load[i] + own);
            let c = |x: usize, y: usize| t[at(x, y)];
            let tau = if shear { 0.25 * (c(x, y) + if x > 0 { c(x - 1, y) } else { 0.0 } + if y > 0 { c(x, y - 1) } else { 0.0 } + if x > 0 && y > 0 { c(x - 1, y - 1) } else { 0.0 }) } else { 0.0 };
            let (m, d) = (0.5 * (sx[i] + sy[i]), 0.5 * (sx[i] - sy[i])); let r = d.hypot(tau);
            let (a, b) = ((m + r).clamp(lo, hi), (m - r).clamp(lo, hi));
            let m = 0.5 * (a + b); let now = (0.5 * (a - b)).min(m * sin + g.c * cos).max(0.0);
            let part = if r > 1e-12 { now / r } else { 1.0 };
            (sx[i], sy[i], keep[i]) = (m + d * part, m - d * part, part);
        } }
        if shear { for y in 0..n - 1 { for x in 0..n - 1 { let i = at(x, y); t[i] *= 0.25 * (keep[i] + keep[i + 1] + keep[i + n] + keep[i + n + 1]); } } }
    }
    ux.iter().chain(&uy).fold(0.0, |m: f64, v| m.max(v.abs()))
}

fn cell(x: Option<f64>, of: f64) -> String { x.map_or(format!("{:>9}", "never"), |x| format!("{:>9.2}", x / of)) }

pub fn grains() {
    println!("load at which dry sand gives way, kPa. Friction 0.6, half a strip of 1.6 m, line of columns");
    println!("{:<44}{:>9}{:>9}{:>9}{:>9}{:>9}", "", "0.4 m", "0.2 m", "0.1 m", "0.05 m", "exact");
    for (name, law) in [("wedge at every face (engine)", Law::Face), ("sideways stress carried", Law::Carried)] { for (deep, taper) in [(1.6, 0.0), (1.6, 0.64), (0.8, 0.0), (3.2, 0.0)] {
        let g = Ground::SAND; let exact = g.bears(deep, taper);
        let row: String = [0.4, 0.2, 0.1, 0.05].map(|dx| cell(gives(3e6, |q| line(g, law, dx, deep, taper, q, 1.0)), 1e3)).concat();
        println!("{:<44}{row}{:>9.2}", format!("{name}, {deep} deep, taper {taper}"), exact / 1e3);
    } }
    println!("\nThe same with 3.2 m deep mud, as a multiple of its strength, to see whether depth matters there");
    let row: String = [0.4, 0.2, 0.1, 0.05].map(|dx| cell(gives(3e5, |q| line(Ground::MUD, Law::Carried, dx, 3.2, 0.0, q, 1.0)), 5e3)).concat(); println!("{:<44}{row}{:>9.2}", "sideways stress carried", 4.0);
}

pub fn planes() {
    println!("\nseen from above: load at which ground 1.6 m deep gives way. Mud as a multiple of its strength, sand in kPa");
    println!("{:<44}{:>9}{:>9}{:>9}", "", "0.2 m", "0.1 m", "0.05 m");
    let square = |x: f64, y: f64| x.abs() < 0.8 && y.abs() < 0.8;
    let turned = |x: f64, y: f64| (x + y).abs() < 0.8 * 2f64.sqrt() && (x - y).abs() < 0.8 * 2f64.sqrt();
    let round = |x: f64, y: f64| x.hypot(y) < 0.9027; let strip = |x: f64, _: f64| x.abs() < 0.8;
    let shapes: [(&str, &(dyn Fn(f64, f64) -> bool + Sync)); 4] = [("strip", &strip), ("square", &square), ("square, turned by 45 degrees", &turned), ("round, same area", &round)];
    let soils = [("mud", Ground::MUD, 5e3, 6e4), ("sand", Ground { k: 1.5e6, ..Ground::SAND }, 1e3, 1.5e6)];
    // Six at a time, which leaves most of the processor to others.
    let jobs: Vec<(usize, bool, usize)> = (0..2).flat_map(|s| [false, true].into_iter().flat_map(move |t| (0..4).map(move |f| (s, t, f)))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0); let done = std::sync::Mutex::new(vec![String::new(); jobs.len()]);
    std::thread::scope(|scope| for _ in 0..6 { scope.spawn(|| loop {
        let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); let Some(&(s, shear, f)) = jobs.get(j) else { break };
        let (soil, g, of, most) = soils[s]; let (name, shape) = shapes[f];
        let row: String = [0.2, 0.1, 0.05].map(|dx| cell(gives(most, |q| plane(g, shear, dx, 1.6, shape, q, 0.6)), of)).concat();
        done.lock().unwrap()[j] = format!("{:<44}{row}", format!("{soil}, {}{name}", if shear { "with shear, " } else { "" }));
    }); });
    for l in done.into_inner().unwrap() { println!("{l}"); }
}

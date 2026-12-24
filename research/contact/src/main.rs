//! What must a column know to carry a load rightly? One line of columns, outside the engine.
//!
//! `bearing`: at which load does ground without friction give way, under a plate and under a load that tapers off?
//! `body`:    a body held by the condition that ground and body never overlap, instead of by a spring.
//! `grains`, `plane`: the same for sand, and seen from above.
mod ground;
mod joined;
use std::env::args;

pub const G: f64 = 9.81;

// ---- bearing ----

#[derive(Clone, Copy, PartialEq)]
enum Law {
    /// The engine today: strength acts along the foot of the layer only.
    Foot,
    /// Tried in a copy of the engine: each face also holds up to 4c of the step in load across it.
    Face,
    /// Each column keeps its sideways stress, which may differ from the upright stress by 2c at most (Tresca, Rankine).
    Carried,
}

/// Speed the ground has reached after `time`, with its shape held fixed, so that it either comes to rest or runs away.
/// The load is `q` up to 1.6 m and falls to nothing over the next `taper` metres.
fn speed(law: Law, dx: f64, deep: f64, taper: f64, c: f64, q: f64, time: f64) -> f64 {
    let (rho, k) = (1800.0, 5e5);
    let n = (12.8 / dx) as usize;
    let load: Vec<f64> = (0..n).map(|i| {
        let x = (i as f64 + 0.5) * dx - 1.6;
        if x < 0.0 { q } else if x < taper { q * (1.0 - x / taper) } else { 0.0 }
    }).collect();
    let dt = 0.3 * dx / (k / rho as f64).sqrt();
    // u: speed at the right side of each column. s: sideways less upright stress.
    let (mut u, mut s) = (vec![0.0; n], vec![0.0f64; n]);
    for _ in 0..(time / dt) as usize {
        for i in 0..n - 1 {
            let step = load[i] - load[i + 1];
            let push = (step + s[i] - s[i + 1]) / dx;
            let hold = c / deep + if law == Law::Face { step.abs().min(4.0 * c) / dx } else { 0.0 };
            let free = u[i] + push / rho * dt;
            u[i] = free.signum() * (free.abs() - hold / rho * dt).max(0.0);
        }
        if law == Law::Carried {
            for i in 0..n {
                let left = if i > 0 { u[i - 1] } else { 0.0 };
                s[i] = (s[i] - k * (u[i] - left) / dx * dt).clamp(-2.0 * c, 2.0 * c);
            }
        }
    }
    u.iter().fold(0.0, |m: f64, v| m.max(v.abs()))
}

fn bearing() {
    let (c, deep) = (5e3, 1.6);
    println!("load at which ground {deep} m deep gives way, as a multiple of its strength. The strip is 3.2 m wide.");
    println!("Exact for this line of columns: 4 under a sharp edge, 4 + taper / depth under a taper. Whole ground, sharp edge: 5.14\n");
    println!("{:<34}{:>8}{:>8}{:>8}{:>8}{:>9}", "", "0.4 m", "0.2 m", "0.1 m", "0.05 m", "exact");
    for (name, law) in [("strength at the foot (engine)", Law::Foot), ("4c at every face (copy)", Law::Face), ("sideways stress carried", Law::Carried)] {
        for taper in [0.0, 1.6, 3.2] {
            let row: String = [0.4, 0.2, 0.1, 0.05].map(|dx| {
                let (mut lo, mut hi) = (0.0, 64.0);
                if speed(law, dx, deep, taper, c, hi * c, 1.0) < 0.05 { return format!("{:>8}", "> 64"); }
                for _ in 0..9 { let q = 0.5 * (lo + hi); if speed(law, dx, deep, taper, c, q * c, 1.0) < 0.05 { lo = q } else { hi = q } }
                format!("{:>8.2}", 0.5 * (lo + hi))
            }).concat();
            println!("{:<34}{row}{:>9.2}", format!("{name}, taper {taper}"), 4.0 + taper / deep);
        }
    }
}

// ---- body ----

/// Half of a line of columns, mirrored at the middle of the body. Under the body the ground may not rise above its
/// underside. The pressure is whatever that needs, never a pull, and it is found together with the body's speed.
struct Line { dx: f64, dt: f64, rho: f64, c: f64, h: Vec<f64>, u: Vec<f64>, under: usize, mass: f64, z: f64, w: f64, force: f64 }

impl Line {
    fn new(dx: f64, dt: f64, rho: f64, c: f64, deep: f64, half: f64, long: f64, load: f64, z: f64) -> Self {
        let n = (long / dx).round() as usize;
        let under = (half / dx).round() as usize;
        Line { dx, dt, rho, c, h: vec![deep; n], u: vec![0.0; n], under, mass: load * half, z, w: 0.0, force: 0.0 }
    }
    fn energy(&self) -> f64 {
        let ground: f64 = (0..self.h.len()).map(|i| {
            let next = self.h[(i + 1).min(self.h.len() - 1)];
            0.5 * self.rho * self.dx * (G * self.h[i] * self.h[i] + 0.5 * (self.h[i] + next) * self.u[i] * self.u[i])
        }).sum();
        ground + self.mass * (0.5 * self.w * self.w + G * self.z)
    }
    fn deep(&self, i: usize, u: f64) -> f64 { if u >= 0.0 { self.h[i] } else { self.h[i + 1] } }
    /// Most change of speed that strength can hold back in one step: along the foot, and 4c beside a load's edge.
    fn hold(&self, i: usize) -> f64 {
        let edge = if i + 1 == self.under { 4.0 * self.c * self.h[i] / self.dx } else { 0.0 };
        (self.c + edge) * self.dt / (self.rho * self.h[i].max(1e-6))
    }
    /// Push of the ground on the body if it leaves this step at speed `w`, and the speeds under it.
    fn push(&self, w: f64, free: &[f64]) -> (f64, Vec<f64>) {
        let z = self.z + self.dt * w;
        let (mut flux, mut u) = (0.0, vec![0.0; self.under]);
        for i in 0..self.under { flux -= (z - self.h[i]) * self.dx / self.dt; u[i] = flux / self.deep(i, flux).max(1e-6); }
        let (mut p, mut all) = (0.0, 0.0);
        for i in (0..self.under).rev() { p += self.rho * self.dx / self.dt * (u[i] - free[i] + self.hold(i) * u[i].signum()); all += p * self.dx; }
        (all, u)
    }
    fn step(&mut self) {
        let n = self.h.len();
        let free: Vec<f64> = (0..n).map(|i| if i + 1 == n { 0.0 } else { self.u[i] - G * self.dt * (self.h[i + 1] - self.h[i]) / self.dx }).collect();
        let mut u: Vec<f64> = (0..n).map(|i| free[i].signum() * (free[i].abs() - self.hold(i)).max(0.0)).collect();
        let fall = self.w - G * self.dt;
        let rises = |u: &[f64], i: usize| { let q = |j: usize| u[j] * self.deep(j.min(n - 2), u[j]); self.h[i] + self.dt / self.dx * (if i > 0 { q(i - 1) } else { 0.0 } - q(i)) };
        let top = (0..self.under).map(|i| rises(&u, i)).fold(0.0, f64::max);
        let (mut w, mut force) = (fall, 0.0);
        if self.z + self.dt * fall < top {
            // More speed down always meets more push, so halving finds the one speed at which both agree.
            let (mut lo, mut hi) = (fall, fall.abs().max(1.0) + (top - self.z).max(0.0) / self.dt);
            for _ in 0..60 { let v = 0.5 * (lo + hi); if self.mass * (v - fall) < self.push(v, &free).0 * self.dt { lo = v } else { hi = v } }
            w = 0.5 * (lo + hi); force = self.mass * (w - fall) / self.dt;
            if force > 0.0 { u[..self.under].copy_from_slice(&self.push(w, &free).1); }
        }
        let new: Vec<f64> = { let q = |j: usize| if j + 1 >= n { 0.0 } else { u[j] * self.deep(j, u[j]) }; (0..n).map(|i| self.h[i] + self.dt / self.dx * (if i > 0 { q(i - 1) } else { 0.0 } - q(i))).collect() };
        self.h = new; self.u = u; self.w = w; self.z += self.dt * w; self.force = force;
    }
}

fn body() {
    println!("a body 1.6 m wide, held by the condition that it and the ground never overlap; per metre of strip\n");
    println!("{:<40}{:>6}{:>7}{:>10}{:>10}{:>12}{:>12}{:>12}", "", "cell", "1/step", "sinks, m", "exact, m", "push/weight", "overlap, m", "energy up");
    let show = |name: &str, c: f64, rho: f64, load: f64, drop: f64, long: f64, time: f64, exact: Option<f64>| for (dx, rate) in [(0.1, 120.0), (0.1, 480.0), (0.05, 240.0)] {
        let mut l = Line::new(dx, 1.0 / rate, rho, c, 1.0, 0.8, long, load, 1.0 + drop);
        let (start, mut last) = (l.energy(), l.energy()); let (mut up, mut over) = (0.0f64, 0.0f64); let (mut push, mut low) = (vec![], vec![]);
        for s in 0..(time * rate) as usize {
            l.step(); let e = l.energy(); up = up.max(e - last); last = e;
            over = over.max(l.h[..l.under].iter().fold(f64::MIN, |a, &b| a.max(b)) - l.z);
            // Water without friction goes on rocking, so its mean over the last two of its slow swings is looked at.
            if s as f64 > 0.7 * time * rate { push.push(l.force); low.push(1.0 - l.z) }
        }
        let weight = l.mass * G; let mean = push.iter().sum::<f64>() / push.len() as f64; let low = low.iter().sum::<f64>() / low.len() as f64;
        println!("{name:<40}{dx:>6}{rate:>7}{:>10.4}{:>10}{:>12.4}{:>12.1e}{:>11.3}%", low, exact.map_or("-".into(), |e| format!("{e:.4}")), mean / weight, over, 100.0 * up / (start - 0.5 * l.rho * G * long));
    };
    show("strong ground, 4 t/m2", 5e4, 1800.0, 4000.0, 0.0, 12.8, 4.0, Some(0.0));
    show("strong ground, dropped 0.5 m", 5e4, 1800.0, 4000.0, 0.5, 12.8, 4.0, None);
    // Afloat in a closed basin: it pushes its own weight of water aside, and that water stands higher all round.
    show("water, 0.3 t/m2 set down", 0.0, 1000.0, 300.0, 0.0, 12.8, 60.0, Some(0.3 - 0.3 * 0.8 / 12.8));
    show("weak ground, 4 t/m2 on 5 kPa", 5e3, 1800.0, 4000.0, 0.0, 12.8, 8.0, None);
}

fn main() {
    match args().nth(1).as_deref() { Some("bearing") => bearing(), Some("body") => body(), Some("grains") => ground::grains(), Some("plane") => ground::planes(), Some("joined") => joined::joined(), _ => { bearing(); println!(); body(); println!(); ground::grains(); ground::planes(); joined::joined() } }
}

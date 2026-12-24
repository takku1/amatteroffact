//! Both cures at once: a body that may not overlap the ground, on ground that remembers its sideways stress. Nothing is told
//! where the load ends. One line of columns, mirrored at the middle of the body.
//!
//! A column cannot be squeezed, only change shape, so what it remembers is the *difference* between sideways and upright
//! stress. The pressure is then free to be whatever keeps body and ground apart. Within a step, stress and speeds are put
//! right in turns, `rounds` times, starting from last step's stress; matter moves once.
use crate::{ground::Ground, G};

pub struct Joined { g: Ground, dx: f64, dt: f64, rounds: usize, lean: bool, h: Vec<f64>, u: Vec<f64>, d: Vec<f64>, p: Vec<f64>, under: usize, mass: f64, pub z: f64, w: f64, force: f64 }

/// Mean load at which a stiff body `half` wide to each side breaks in. The edge bears what `Ground::bears` says, and the
/// foot of the layer lets the pressure rise from there to the middle.
pub fn stiff_body(g: Ground, deep: f64, half: f64) -> f64 {
    let (n, w) = (10000, g.rho * G * deep); let (mut p, mut sum) = (g.bears(deep, 0.0), 0.0);
    for _ in 0..n { sum += p / n as f64; p += (g.mu * (p + w) + g.c) * g.kp() / deep * half / n as f64; }
    sum
}

impl Joined {
    pub fn new(g: Ground, dx: f64, dt: f64, rounds: usize, lean: bool, deep: f64, half: f64, long: f64, load: f64, drop: f64) -> Self {
        let n = (long / dx).round() as usize;
        Joined { g, dx, dt, rounds, lean, h: vec![deep; n], u: vec![0.0; n], d: vec![0.0; n], p: vec![0.0; n], under: (half / dx).round() as usize, mass: load * half, z: deep + drop, w: 0.0, force: 0.0 }
    }
    fn energy(&self) -> f64 {
        let n = self.h.len();
        (0..n).map(|i| 0.5 * self.g.rho * self.dx * (G * self.h[i] * self.h[i] + 0.5 * (self.h[i] + self.h[(i + 1).min(n - 1)]) * self.u[i] * self.u[i])).sum::<f64>() + self.mass * (0.5 * self.w * self.w + G * self.z)
    }
    fn deep(&self, i: usize, u: f64) -> f64 { if u >= 0.0 { self.h[i] } else { self.h[i + 1] } }
    /// Change of speed that the foot of the layer can hold back in this step.
    fn foot(&self, i: usize) -> f64 {
        let (h, p) = (self.h[i].max(1e-6), 0.5 * (self.p[i] + self.p[i + 1]));
        (self.g.mu * (p + self.g.rho * G * h) + self.g.c) * self.dt / (self.g.rho * h)
    }
    /// Pressure under the body, and speeds, if it leaves the step at speed `w`.
    fn push(&self, w: f64, free: &[f64]) -> (f64, Vec<f64>, Vec<f64>) {
        let z = self.z + self.dt * w; let (mut flux, mut u, mut all) = (0.0, vec![0.0; self.under], 0.0); let mut p = vec![0.0; self.under + 1];
        for i in 0..self.under { flux -= (z - self.h[i]) * self.dx / self.dt; u[i] = flux / self.deep(i, flux).max(1e-6); }
        for i in (0..self.under).rev() { p[i] = p[i + 1] + self.g.rho * self.dx / self.dt * (u[i] - free[i] + self.foot(i) * u[i].signum()); all += p[i] * self.dx; }
        p.pop(); (all, u, p)
    }
    fn moved(&self, u: &[f64]) -> Vec<f64> {
        let n = self.h.len(); let q = |j: usize| if j + 1 >= n { 0.0 } else { u[j] * self.deep(j, u[j]) };
        (0..n).map(|i| self.h[i] + self.dt / self.dx * (if i > 0 { q(i - 1) } else { 0.0 } - q(i))).collect()
    }
    pub fn step(&mut self) {
        let n = self.h.len(); let fall = self.w - G * self.dt; let rho = self.g.rho;
        let (mut u, mut w, mut force) = (vec![], fall, 0.0);
        let mut before = self.d.clone();
        for round in 0..self.rounds {
            // Lean on along the way the last round went (Nesterov). It costs nothing and gets there in fewer rounds.
            let on = if self.lean { round as f64 / (round as f64 + 3.0) } else { 0.0 };
            let d: Vec<f64> = self.d.iter().zip(&before).map(|(d, b)| d + on * (d - b)).collect();
            let free: Vec<f64> = (0..n).map(|i| if i + 1 == n { 0.0 } else { self.u[i] - self.dt / self.dx * (G * (self.h[i + 1] - self.h[i]) + (d[i + 1] - d[i]) / rho) }).collect();
            u = (0..n).map(|i| if i + 1 == n { 0.0 } else { free[i].signum() * (free[i].abs() - self.foot(i)).max(0.0) }).collect::<Vec<f64>>();
            (w, force) = (fall, 0.0); let mut p = vec![0.0; n];
            let top = self.moved(&u)[..self.under].iter().fold(0.0f64, |a, &b| a.max(b));
            if self.z + self.dt * fall < top {
                let (mut lo, mut hi) = (fall, fall.abs().max(1.0) + (top - self.z).max(0.0) / self.dt);
                for _ in 0..50 { let v = 0.5 * (lo + hi); if self.mass * (v - fall) < self.push(v, &free).0 * self.dt { lo = v } else { hi = v } }
                let (v, at) = (0.5 * (lo + hi), self.push(0.5 * (lo + hi), &free)); let f = self.mass * (v - fall) / self.dt;
                if f > 0.0 {
                    (w, force) = (v, f); u[..self.under].copy_from_slice(&at.1);
                    // At rest the foot may hold anything up to its most, so the pressures only show the total. It is spread evenly.
                    let sum = at.2.iter().map(|x| x.max(0.0)).sum::<f64>().max(1e-9) * self.dx;
                    for i in 0..self.under { p[i] = at.2[i].max(0.0) * f / sum; }
                }
            }
            self.p = p;
            // The largest change of stress that cannot overshoot.
            let k = 0.24 * rho * self.dx * self.dx / self.dt;
            before.copy_from_slice(&self.d);
            for i in 0..n {
                let v = self.p[i] + 0.5 * rho * G * self.h[i]; let (lo, hi) = self.g.sideways(v);
                self.d[i] = (d[i] - k * (u[i] - if i > 0 { u[i - 1] } else { 0.0 }) / self.dx).clamp(lo - v, hi - v);
            }
        }
        self.h = self.moved(&u); self.u = u; self.w = w; self.z += self.dt * w; self.force = force;
    }
}

pub fn joined() {
    println!("\nboth together. A body 1.6 m wide on ground 1 m deep, held or not by the load that a line of columns can bear");
    println!("sinks after 1 s and after 6 s (water: mean of the last 20 of 60 s); push / weight; most energy gained in one step, and above the start\n");
    println!("{:<46}{:>6}{:>7}{:>9}{:>10}{:>10}{:>9}{:>9}{:>10}{:>9}", "", "cell", "1/step", "rounds", "1 s, mm", "6 s, mm", "push", "m/s", "up, step", "up, all");
    let firm = Ground { c: 2e4, ..Ground::MUD }; let water = Ground { rho: 1000.0, mu: 0.0, c: 0.0, k: 0.0 };
    let cases = [("mud 20 kPa", firm, 4e3, 0.0), ("mud 5 kPa", Ground::MUD, 4e3, 0.0), ("sand", Ground::SAND, 4e3, 0.0), ("sand", Ground::SAND, 12e3, 0.0), ("sand", Ground::SAND, 25e3, 0.0), ("mud 20 kPa, dropped 0.5 m", firm, 4e3, 0.5), ("water, exact 281 mm", water, 300.0, 0.0)];
    for (name, g, load, drop) in cases {
        let most = stiff_body(g, 1.0, 0.8) / G; let name = if g.mu + g.c > 0.0 { format!("{name}, {} t/m2, bears {:.1}", load / 1e3, most / 1e3) } else { name.into() };
        for (dx, rate, rounds, lean) in [(0.1, 120.0, 1, false), (0.1, 120.0, 4, false), (0.1, 120.0, 16, false), (0.1, 120.0, 4, true), (0.1, 120.0, 8, true), (0.1, 120.0, 16, true), (0.1, 120.0, 32, true), (0.05, 120.0, 16, true), (0.1, 480.0, 16, true)] {
            let mut l = Joined::new(g, dx, 1.0 / rate, rounds, lean, 1.0, 0.8, 12.8, load, drop); let scale = l.mass * G; let start = l.energy();
            let (mut last, mut up, mut top, mut one, mut force, mut sinks) = (start, 0.0f64, 0.0f64, 0.0, 0.0, 0.0);
            let wet = g.mu + g.c == 0.0; let steps = (if wet { 60.0 } else { 6.0 } * rate) as usize; let tail = steps / 3;
            for s in 0..steps {
                l.step(); let e = l.energy(); up = up.max(e - last); top = top.max(e - start); last = e;
                if s + 1 == rate as usize { one = 1.0 - l.z } if s >= steps - tail { force += l.force / tail as f64; sinks += (1.0 - l.z) / tail as f64; }
            }
            println!("{name:<46}{dx:>6}{rate:>7}{:>9}{:>10.1}{:>10.1}{:>9.4}{:>9.4}{:>9.2}%{:>8.2}%", format!("{rounds}{}", if lean { " lean" } else { "" }), 1e3 * one, 1e3 * sinks, force / scale, l.w.abs(), 100.0 * up / scale, 100.0 * top / scale);
        }
    }
}

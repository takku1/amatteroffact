//! The one record of what is where: pieces of matter in each column, with gaps. Everything else asks this.
//! Nothing here knows the word cave. Heights are whole micrometres.

pub const HARD: u8 = 0; // bonded
pub const WEAK: u8 = 1; // bonded
pub const HARD_CRACKED: u8 = 2; // broken but still in place
pub const WEAK_CRACKED: u8 = 3;
pub const HARD_RUBBLE: u8 = 4; // broken and moved: 2 of rock fill the space of 3
pub const WEAK_RUBBLE: u8 = 5;
pub const WATER: u8 = 6;
pub const KINDS: usize = 7;
pub const SKY: i32 = 1_000_000_000;
/// Mass of one unit, counted so that 2 units of rock are exactly 3 of rubble.
pub const SHARE: [i64; KINDS] = [3, 3, 3, 3, 2, 2, 1];
pub const RHO: [f64; KINDS] = [2700.0, 2000.0, 2700.0, 2000.0, 1800.0, 4000.0 / 3.0, 1000.0];
/// Slope at which rubble comes to rest.
pub const REPOSE: f64 = 0.7;

pub fn bonded(m: u8) -> bool { m < 2 }
pub fn cracked(m: u8) -> bool { m == 2 || m == 3 }
pub fn units(m: f64) -> i32 { (m * 1e6).round() as i32 }
pub fn metres(u: i32) -> f64 { u as f64 * 1e-6 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece { pub m: u8, pub z: i32, pub h: i32 }
impl Piece { pub fn top(&self) -> i32 { self.z + self.h } }
pub type Column = Vec<Piece>;
/// Space between solids. Water stands at its foot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room { pub lo: i32, pub hi: i32, pub water: i32 }

pub fn rooms(c: &Column) -> Vec<Room> {
    let mut out = vec![]; let (mut z, mut w) = (0, 0);
    for p in c { if p.m == WATER { w = p.h; continue; } if p.z > z { out.push(Room { lo: z, hi: p.z, water: w }); } z = p.top(); w = 0; }
    out.push(Room { lo: z, hi: SKY, water: w }); out
}
/// Solids in order of height, plus water that was at some height, become a column again. Water falls to the foot of the
/// space it is in; what does not fit there goes up to the next.
pub fn rebuild(solids: Vec<Piece>, water: &[(i32, i32)]) -> Column {
    let mut s: Column = vec![];
    for p in solids { if p.h == 0 { continue; } match s.last_mut() { Some(q) if q.m == p.m && q.top() == p.z => q.h += p.h, _ => { debug_assert!(s.last().is_none_or(|q| q.top() <= p.z)); s.push(p) } } }
    if water.is_empty() { return s; }
    let mut r = rooms(&s);
    for &(z, h) in water {
        let mut i = r.iter().position(|r| r.hi > z).unwrap(); let mut left = h;
        while left > 0 { let n = left.min(r[i].hi - r[i].lo - r[i].water); r[i].water += n; left -= n; i += 1; }
    }
    for r in r { if r.water > 0 { s.push(Piece { m: WATER, z: r.lo, h: r.water }); } }
    s.sort_by_key(|p| p.z); s
}
fn split(c: &Column) -> (Vec<Piece>, Vec<(i32, i32)>) { (c.iter().filter(|p| p.m != WATER).copied().collect(), c.iter().filter(|p| p.m == WATER).map(|p| (p.z, p.h)).collect()) }

/// Speed of water through one side of a column, between the space with its foot at `a` and the one at `b` next door.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stream { pub a: i32, pub b: i32, pub u: f64 }

#[derive(Clone)]
pub struct World {
    pub nx: usize, pub ny: usize, pub dx: f64,
    pub c: Vec<Column>,
    /// Two per column: to the right and down the map.
    pub u: Vec<Vec<Stream>>,
    /// Units taken out by digging, by kind, and water let in and out.
    pub bag: [i64; KINDS], pub came: i64, pub left: i64,
}
impl World {
    pub fn new(nx: usize, ny: usize, dx: f64, f: impl Fn(f64, f64) -> Column) -> Self {
        let c = (0..nx * ny).map(|i| f(((i % nx) as f64 + 0.5) * dx, ((i / nx) as f64 + 0.5) * dx)).collect();
        World { nx, ny, dx, c, u: vec![vec![]; 2 * nx * ny], bag: [0; KINDS], came: 0, left: 0 }
    }
    pub fn spot(&self, i: usize) -> (f64, f64) { (((i % self.nx) as f64 + 0.5) * self.dx, ((i / self.nx) as f64 + 0.5) * self.dx) }
    pub fn at(&self, x: f64, y: f64) -> Option<usize> { let (i, j) = ((x / self.dx).floor(), (y / self.dx).floor()); (i >= 0.0 && j >= 0.0 && i < self.nx as f64 && j < self.ny as f64).then(|| j as usize * self.nx + i as usize) }
    pub fn beside(&self, i: usize) -> [Option<usize>; 4] { let (x, y) = (i % self.nx, i / self.nx); [(x + 1 < self.nx).then(|| i + 1), (y + 1 < self.ny).then(|| i + self.nx), (x > 0).then(|| i - 1), (y > 0).then(|| i - self.nx)] }
    /// What is at a point: the question that every user of the world asks. None is air.
    pub fn what(&self, x: f64, y: f64, z: f64) -> Option<u8> { let z = z * 1e6; self.c[self.at(x, y)?].iter().find(|p| (p.z as f64) <= z && z < p.top() as f64).map(|p| p.m) }
    /// Solid mass and water, in whole shares: what is in the ground, in the bag, and let in or out.
    pub fn book(&self) -> (i64, i64) {
        let mut t = [0i64; KINDS]; for p in self.c.iter().flatten() { t[p.m as usize] += p.h as i64; }
        ((0..6).map(|k| SHARE[k] * (t[k] + self.bag[k])).sum(), t[6] + self.left - self.came)
    }
    pub fn volume(&self, on: impl Fn(u8) -> bool) -> f64 { self.c.iter().flatten().filter(|p| on(p.m)).map(|p| metres(p.h)).sum::<f64>() * self.dx * self.dx }
    pub fn sound(&self) -> bool { self.c.iter().all(|c| c.iter().all(|p| p.h > 0 && p.z >= 0) && c.windows(2).all(|w| w[0].top() <= w[1].z)) }

    /// Take out every solid thing within `r` of a point. Returns m3 taken.
    pub fn dig(&mut self, at: [f64; 3], r: f64) -> f64 {
        let mut got = 0i64;
        for i in 0..self.c.len() {
            let (x, y) = self.spot(i); let d = r * r - (x - at[0]).powi(2) - (y - at[1]).powi(2); if d <= 0.0 { continue; }
            let (lo, hi) = (units((at[2] - d.sqrt()).max(0.0)), units((at[2] + d.sqrt()).max(0.0))); let (s, w) = split(&self.c[i]); let mut keep = vec![];
            for p in s {
                let (a, b) = (p.z.max(lo), p.top().min(hi)); if a >= b { keep.push(p); continue; }
                self.bag[p.m as usize] += (b - a) as i64; got += (b - a) as i64;
                keep.push(Piece { h: a - p.z, ..p }); keep.push(Piece { z: b, h: p.top() - b, ..p });
            }
            self.c[i] = rebuild(keep, &w);
        }
        got as f64 * 1e-6 * self.dx * self.dx
    }
    /// Tip rubble out of the bag onto the top of a column. Returns what there was, up to `h` metres.
    pub fn tip(&mut self, i: usize, m: u8, h: f64) -> f64 {
        let n = (units(h) as i64).min(self.bag[m as usize]) as i32; self.bag[m as usize] -= n as i64;
        let (mut s, w) = split(&self.c[i]); let z = s.last().map_or(0, |p| p.top()); s.push(Piece { m, z, h: n }); self.c[i] = rebuild(s, &w); metres(n)
    }
    /// Turn dug rock in the bag into rubble in the bag.
    pub fn crush(&mut self) { for k in 0..4 { let n = self.bag[k] / 2; self.bag[k] -= 2 * n; self.bag[4 + k % 2] += 3 * n; } }

    /// Broken matter with nothing under it falls. What falls loosens, as far as there is space for that.
    fn fall(&mut self, i: usize) -> bool {
        if !self.c[i].iter().any(|p| !bonded(p.m) && p.m != WATER) { return false; }
        let (s, w) = split(&self.c[i]); let mut out: Vec<Piece> = vec![]; let mut moved = false; let mut k = 0; let mut lo = 0;
        while k <= s.len() {
            let end = (k..s.len()).find(|&j| bonded(s[j].m)).unwrap_or(s.len()); let hi = if end < s.len() { s[end].z } else { SKY };
            let wet: i32 = w.iter().filter(|w| w.0 >= lo && w.0 < hi).map(|w| w.1).sum();
            let mut spare = hi - lo - wet - s[k..end].iter().map(|p| p.h).sum::<i32>(); let mut z = lo;
            for &p in &s[k..end] {
                if p.z > z { moved = true; }
                let d = if cracked(p.m) && p.z > z { (p.h / 2).min(spare) } else { 0 }; spare -= d;
                out.push(Piece { m: p.m, z, h: p.h - 2 * d }); z += p.h - 2 * d; out.push(Piece { m: (p.m & 1) + 4, z, h: 3 * d }); z += 3 * d;
            }
            if end < s.len() { out.push(s[end]); lo = s[end].top(); }
            k = end + 1;
        }
        self.c[i] = rebuild(out, &w); moved
    }
    /// Broken matter steeper than it can lie slides to the next column, wherever the two spaces meet. Returns the most moved, m.
    fn slide(&mut self) -> f64 {
        let steep = REPOSE * self.dx; let mut moves = vec![];
        for i in 0..self.c.len() {
            if !self.c[i].iter().any(|p| !bonded(p.m) && p.m != WATER) { continue; }
            for r in rooms(&self.c[i]) {
                let Some(p) = self.c[i].iter().find(|p| p.m != WATER && p.top() == r.lo) else { continue }; if bonded(p.m) { continue; }
                for j in self.beside(i).into_iter().flatten() { for t in rooms(&self.c[j]) {
                    if r.hi.min(t.hi) <= r.lo.max(t.lo) { continue; } let over = metres(r.lo - t.lo) - steep;
                    if over > 1e-3 { moves.push((i, r.lo, j, t.lo, units(over / 5.0).min(p.h / 2))); }
                } }
            }
        }
        let mut most = 0.0f64;
        for (i, a, j, b, n) in moves {
            // Heights have changed since: find the same two spaces by what they still share.
            let find = |c: &Column, z: i32| rooms(c).into_iter().filter(|r| r.hi > z).min_by_key(|r| (r.lo - z).abs()); let (Some(r), Some(t)) = (find(&self.c[i], a), find(&self.c[j], b)) else { continue };
            let Some(k) = self.c[i].iter().position(|p| p.m != WATER && p.top() == r.lo) else { continue }; let p = self.c[i][k]; if bonded(p.m) { continue; }
            let d = n.min(p.h).min((t.hi - t.lo - t.water) * 2 / 3) / 2; if d == 0 { continue; }
            let (take, give) = if cracked(p.m) { (2 * d, 3 * d) } else { (2 * d, 2 * d) };
            let (mut s, w) = split(&self.c[i]); let q = s.iter_mut().find(|q| q.z == p.z).unwrap(); q.h -= take; self.c[i] = rebuild(s, &w);
            let (mut s, w) = split(&self.c[j]); let at = s.iter().position(|q| q.z >= t.hi).unwrap_or(s.len()); s.insert(at, Piece { m: (p.m & 1) + 4, z: t.lo, h: give }); self.c[j] = rebuild(s, &w);
            most = most.max(metres(take));
        }
        most
    }
    /// Bonded matter that is joined to nothing falls as one body until something stops it. Returns its largest drop, m, and m3.
    fn drop_bodies(&mut self) -> (f64, f64) {
        let first: Vec<usize> = self.c.iter().scan(0, |n, c| { let f = *n; *n += c.len(); Some(f) }).collect(); let all = first.last().unwrap() + self.c.last().unwrap().len();
        let mut up: Vec<usize> = (0..=all).collect(); // `all` is the floor of the world
        fn root(up: &mut [usize], mut i: usize) -> usize { while up[i] != i { up[i] = up[up[i]]; i = up[i]; } i }
        for i in 0..self.c.len() { for (k, p) in self.c[i].iter().enumerate() {
            if !bonded(p.m) { continue; } let mut join = |up: &mut Vec<usize>, b: usize| { let (a, b) = (root(up, first[i] + k), root(up, b)); up[a.min(b)] = a.max(b); };
            if p.z == 0 { join(&mut up, all); }
            if k > 0 && bonded(self.c[i][k - 1].m) && self.c[i][k - 1].top() == p.z { join(&mut up, first[i] + k - 1); }
            for j in self.beside(i)[..2].iter().flatten() { for (l, q) in self.c[*j].iter().enumerate() { if bonded(q.m) && p.z.max(q.z) < p.top().min(q.top()) { join(&mut up, first[*j] + l); } } }
        } }
        let floor = root(&mut up, all); let mut free = std::collections::BTreeMap::<usize, i32>::new();
        for i in 0..self.c.len() {
            let mut under: Option<(i32, usize)> = Some((0, usize::MAX));
            for (k, p) in self.c[i].iter().enumerate() { if p.m == WATER { continue; } let r = if bonded(p.m) { root(&mut up, first[i] + k) } else { usize::MAX };
                if bonded(p.m) && r != floor { let e = free.entry(r).or_insert(SKY); let (z, who) = under.unwrap(); if who != r { *e = (*e).min(p.z - z); } }
                under = Some((p.top(), r)); }
        }
        free.retain(|_, d| *d > 0); if free.is_empty() { return (0.0, 0.0); } let mut vol = 0i64;
        for i in 0..self.c.len() {
            let mut hit = false; let mut s = vec![];
            for (k, p) in self.c[i].iter().enumerate() { if p.m == WATER { continue; } let d = if bonded(p.m) { free.get(&root(&mut up, first[i] + k)).copied().unwrap_or(0) } else { 0 }; if d > 0 { hit = true; vol += p.h as i64; } s.push(Piece { z: p.z - d, ..*p }); }
            if hit { let w = split(&self.c[i]).1; self.c[i] = rebuild(s, &w); }
        }
        (metres(*free.values().max().unwrap()), vol as f64 * 1e-6 * self.dx * self.dx)
    }
    /// Let everything that is not held come to rest. No clock: this finds where it ends, not how long it takes.
    pub fn settle(&mut self) -> Settled {
        let mut out = Settled::default();
        for n in 0..4000 {
            let mut busy = false;
            loop { let (d, v) = self.drop_bodies(); if d == 0.0 { break; } busy = true; out.body_drop = out.body_drop.max(d); out.body_m3 += v; }
            for i in 0..self.c.len() { busy |= self.fall(i); }
            busy |= self.slide() > 1e-4; out.rounds = n + 1;
            if !busy { return out; }
        }
        out.unfinished = true; out
    }

    /// Only what differs from the function that made the land. Digits of speeds are kept whole, so a loaded world goes on as if it had never stopped.
    pub fn save(&self, land: impl Fn(f64, f64) -> Column) -> Vec<u8> {
        let mut b: Vec<u8> = vec![]; let mut int = |x: i64| b.extend(x.to_le_bytes()); for x in self.bag { int(x); } int(self.came); int(self.left);
        for i in 0..self.c.len() {
            let (x, y) = self.spot(i); let new = self.c[i] != land(x, y); let run = [0, 1].map(|d| self.u[2 * i + d].iter().any(|s| s.u != 0.0)); if !new && run == [false; 2] { continue; }
            b.extend((i as u32).to_le_bytes()); b.push(if new { self.c[i].len() as u8 } else { 255 }); for d in 0..2 { b.push(self.u[2 * i + d].len() as u8); }
            if new { for p in &self.c[i] { b.push(p.m); b.extend(p.z.to_le_bytes()); b.extend(p.h.to_le_bytes()); } }
            for d in 0..2 { for s in &self.u[2 * i + d] { b.extend(s.a.to_le_bytes()); b.extend(s.b.to_le_bytes()); b.extend(s.u.to_le_bytes()); } }
        }
        b
    }
    pub fn load(nx: usize, ny: usize, dx: f64, land: impl Fn(f64, f64) -> Column, b: &[u8]) -> Self {
        let mut w = World::new(nx, ny, dx, land); let mut at = 0; let mut take = |n: usize| { at += n; &b[at - n..at] };
        for k in 0..KINDS { w.bag[k] = i64::from_le_bytes(take(8).try_into().unwrap()); } w.came = i64::from_le_bytes(take(8).try_into().unwrap()); w.left = i64::from_le_bytes(take(8).try_into().unwrap());
        let mut done = 8 * (KINDS + 2);
        while done < b.len() {
            let mut int = |done: &mut usize| { *done += 4; i32::from_le_bytes(take(4).try_into().unwrap()) }; let i = int(&mut done) as usize; let n = take(3).to_vec(); done += 3;
            if n[0] < 255 { w.c[i] = (0..n[0]).map(|_| { let m = take(1)[0]; let z = i32::from_le_bytes(take(4).try_into().unwrap()); let h = i32::from_le_bytes(take(4).try_into().unwrap()); done += 9; Piece { m, z, h } }).collect(); }
            for d in 0..2 { w.u[2 * i + d] = (0..n[1 + d]).map(|_| { let a = i32::from_le_bytes(take(4).try_into().unwrap()); let b = i32::from_le_bytes(take(4).try_into().unwrap()); let u = f64::from_le_bytes(take(8).try_into().unwrap()); done += 16; Stream { a, b, u } }).collect(); }
        }
        w
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Settled { pub rounds: usize, pub body_drop: f64, pub body_m3: f64, pub unfinished: bool }

/// Someone 1.7 m tall and 0.6 m wide who can step up 0.45 m. Walks straight to `to`; returns the feet at every 5 cm and whether they got there.
pub fn walk(w: &World, from: [f64; 3], to: [f64; 2]) -> (Vec<[f64; 3]>, bool) {
    let mut at = from; let mut trail = vec![from]; let far = (to[0] - from[0]).hypot(to[1] - from[1]); let n = (far / 0.05).ceil() as usize;
    for k in 1..=n {
        let t = k as f64 / n as f64; let (x, y) = (from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t); let mut foot = 0.0f64; let mut under = vec![];
        for (a, b) in [(-0.3, -0.3), (0.0, -0.3), (0.3, -0.3), (-0.3, 0.0), (0.0, 0.0), (0.3, 0.0), (-0.3, 0.3), (0.0, 0.3), (0.3, 0.3)] { let Some(i) = w.at(x + a, y + b) else { return (trail, false) }; under.push(i); }
        for &i in &under { let z = w.c[i].iter().filter(|p| p.m != WATER && metres(p.z) <= at[2] + 0.45).map(|p| metres(p.top())).fold(0.0, f64::max); foot = foot.max(z); }
        if foot > at[2] + 0.45 { return (trail, false); }
        if under.iter().any(|&i| w.c[i].iter().any(|p| p.m != WATER && metres(p.top()) > foot + 1e-9 && metres(p.z) < foot + 1.7)) { return (trail, false); }
        at = [x, y, foot]; trail.push(at);
    }
    (trail, true)
}
pub fn water_at(w: &World, at: [f64; 3]) -> f64 { w.at(at[0], at[1]).map_or(0.0, |i| rooms(&w.c[i]).iter().find(|r| metres(r.hi) > at[2]).map_or(0.0, |r| (metres(r.lo + r.water) - at[2]).max(0.0))) }

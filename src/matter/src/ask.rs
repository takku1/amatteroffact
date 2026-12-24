//! Questions about a world, answered from its state. They speak of places, matter and heights, never of columns, slots or
//! pages, so they can stay the same when matter is written down in another way. They read and change nothing.
//! See `docs/current/14-programming-model.md`.

use crate::*;

/// Which material something is. Two samples of the same material compare equal; the number inside has no other meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MaterialId(u8);
impl MaterialId {
    fn rock(kind: u32) -> Self { MaterialId(LAYERS as u8 + (kind & 3) as u8) }
}

/// A piece of matter around the place asked for. `None` means that **the engine does not model it there**, not that it is zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub material: MaterialId,
    /// Without what fills its gaps, kg/m3.
    pub density: f64,
    /// Rock, rubble, sand, mud and snow have no temperature yet.
    pub celsius: Option<f64>,
    /// Share of it that is frozen. Only water tells.
    pub frozen: Option<f64>,
    /// Share of the space that is gaps, and how full of water the gaps are. Mud and snow have gaps in nature, but not here.
    pub gaps: Option<f64>,
    pub wet: Option<f64>,
    /// Share of the bonds that are whole.
    pub bonded: Option<f64>,
    /// Sideways, m/s. Up and down is not modelled.
    pub speed: Option<[f64; 2]>,
}
/// What is at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Matter(Sample),
    Air,
    /// Outside the world, or below what it knows of.
    Outside,
}
/// One stretch of the same matter, from the lower interface to the upper, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch { pub from: f64, pub to: f64, pub sample: Sample }
/// A height with how far it holds: it is the mean over a patch this wide, m. Nothing narrower can be told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Height { pub metres: f64, pub patch: f64 }

/// The state of a world at one moment.
pub struct View { names: [String; LAYERS + 4], params: Params, floors: Vec<i32>, columns: Vec<Column>, held: Vec<[i32; 9]>, speeds: Vec<[[f32; LAYERS]; 2]> }

impl World {
    /// Copies the whole state from the GPU, to be asked about. Slow, so not for every step of a large world.
    pub fn view(&self, gpu: &Gpu) -> View {
        let tiles: Vec<[i32; 10]> = gpu.read(&self.buffers[6]);
        View { names: self.names.clone(), params: self.params, floors: tiles.iter().map(|t| t[2]).collect(), columns: self.columns(gpu), held: self.held(gpu), speeds: self.speeds(gpu) }
    }
}

impl View {
    /// What a material is called in the file it came from.
    pub fn name(&self, of: MaterialId) -> &str { &self.names[of.0 as usize] }
    fn find(&self, at: [f64; 2]) -> Option<(usize, f64)> {
        let c = at.map(|a| (a / self.params.dx as f64).floor()); let size = self.params.size;
        if !(0..2).all(|i| c[i] >= 0.0 && c[i] < size[i] as f64) { return None; }
        let i = c[1] as usize * size[0] as usize + c[0] as usize;
        Some((i, self.floors[tile_and_spot(size[0] as usize, i).0] as f64))
    }
    /// Everything on a vertical line, from the bottom up. Empty outside the world.
    pub fn along(&self, at: [f64; 2]) -> Vec<Stretch> {
        let Some((i, floor)) = self.find(at) else { return vec![] }; let c = &self.columns[i];
        let mut z = c.rock as i64; let mut out = vec![];
        let up = |z: i64| floor + z as f64 * 1e-6;
        if c.rock > 0 { out.push(Stretch { from: floor, to: up(z), sample: self.rock(c.kind) }); }
        for k in 0..LAYERS { if c.h[k] > 0 { let top = z + c.h[k] as i64; out.push(Stretch { from: up(z), to: up(top), sample: self.loose(i, k) }); z = top; } }
        out
    }
    /// What is at a place, given as right, down the map, and height.
    pub fn at(&self, at: [f64; 3]) -> Place {
        let line = self.along([at[0], at[1]]);
        let Some((_, floor)) = self.find([at[0], at[1]]) else { return Place::Outside };
        if at[2] < floor { return Place::Outside; }
        line.iter().find(|s| at[2] < s.to).map_or(Place::Air, |s| Place::Matter(s.sample))
    }
    /// Height of the top of everything, water included.
    pub fn surface(&self, at: [f64; 2]) -> Option<Height> {
        let (_, floor) = self.find(at)?; Some(Height { metres: self.along(at).last().map_or(floor, |s| s.to), patch: self.params.dx as f64 })
    }
    /// Whether a sample flows under any push, however small. Ice does not, water does, and mud only once it yields.
    pub fn flows(&self, s: &Sample) -> bool {
        let Some(m) = self.params.mats.get(s.material.0 as usize) else { return false };
        m.mu == 0.0 && m.yield_pa == 0.0 && s.bonded.unwrap_or(0.0) == 0.0 && s.frozen.unwrap_or(0.0) <= m.lock as f64
    }

    fn rock(&self, kind: u32) -> Sample {
        Sample { material: MaterialId::rock(kind), density: self.params.mats[LAVA].rho as f64, celsius: None, frozen: None, gaps: None, wet: None, bonded: None, speed: Some([0.0; 2]) }
    }
    fn loose(&self, i: usize, k: usize) -> Sample {
        let (c, q, wide) = (&self.columns[i], &self.held[i], self.params.size[0] as usize);
        // The middle of a patch moves at the mean of its two sides, and nothing crosses the edge of the world.
        let v = |d: usize| { let back = if d == 0 { (i % wide > 0).then(|| i - 1) } else { i.checked_sub(wide) }; 0.5 * (self.speeds[i][d][k] + back.map_or(0.0, |b| self.speeds[b][d][k])) as f64 };
        let mut s = Sample { material: MaterialId(k as u8), density: self.params.mats[k].rho as f64, celsius: None, frozen: None, gaps: None, wet: None, bonded: None, speed: Some([v(0), v(1)]) };
        match k {
            LAVA => s.celsius = Some(lava_c(&self.params, c.h[k], q[HOT])),
            WATER => {
                let (ice, w) = (3.34 * c.h[k] as f64, q[WARM] as f64); let degrees = w / (c.h[k] as f64 * 1e-6 * 1000.0 * 4186.0 / 100.0);
                s.frozen = Some((-w / ice).clamp(0.0, 1.0));
                s.celsius = Some(if w > 0.0 { degrees } else if w < -ice { 2.0 * degrees * (w + ice) / w } else { 0.0 });
            }
            _ if self.params.mats[k].pored() => {
                // The gaps are counted for the loose ground as a whole. Cement fills them.
                let all = 0..self.params.grains(); let ground = all.clone().map(|k| c.h[k] as i64).sum::<i64>() as f64; let open = all.map(|k| c.h[k] as f64 * self.params.mats[k].share()).sum::<f64>() - q[CEMENT] as f64;
                s.gaps = Some((open / ground).max(0.0)); s.wet = Some(if open > 0.0 { (q[SOAK] as f64 / open).min(1.0) } else { 0.0 });
            }
            _ => {}
        }
        if let Some(byte) = [Some(0), Some(1), Some(2), None, None, Some(3)][k] { s.bonded = Some((q[BOND] as u32 >> (8 * byte) & 255) as f64 / 255.0); }
        s
    }
}

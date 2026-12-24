//! The matter engine: rock, rubble, sand, mud, lava, water and snow in one system.
//!
//! Materials differ only in their numbers. Rigid, brittle, soft, frozen or soaked are
//! outcomes of those numbers and of what each column remembers. Every change moves whole
//! units, so mass and heat are exact. Ground sleeps for as long as the motion law would leave it still.
//! See `docs/current/01-matter-engine.md`.

pub mod ask;
pub mod contact;
pub mod materials;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

pub const LAYERS: usize = 6;
/// The places of the materials in `materials/earth.toml`. Other files may put other things in the lowest three: ask `Materials::slot`.
pub const RUBBLE: usize = 0;
pub const SAND: usize = 1;
pub const MUD: usize = 2;
pub const LAVA: usize = 3;
pub const WATER: usize = 4;
pub const SNOW: usize = 5;

/// What each column holds besides its layers, in the order `World::held` returns it.
/// Lava heat above its melting point; water heat (below zero means ice), both in 100 J/m2.
pub const HOT: usize = 0;
pub const WARM: usize = 1;
/// Sand carried by open water, and rock dissolved in it.
pub const SILT: usize = 2;
pub const SALT: usize = 3;
/// Between the grains: water, rock dissolved in that water, and cement.
pub const SOAK: usize = 4;
pub const BRINE: usize = 5;
pub const CEMENT: usize = 6;
/// Heat gathered towards melting snow, and four bond bytes: rubble, sand, mud, snow.
pub const THAW: usize = 7;
pub const BOND: usize = 8;
/// Tile side, cells. World sides must be multiples of it.
pub const SIDE: u32 = 16;

/// Panics past 2147 m, which does not fit. Higher land needs `World::raised`.
pub fn units(m: f64) -> i32 { assert!(m.abs() < 2147.0, "{m} m does not fit in one column; raise the tile's floor"); (m * 1e6).round() as i32 }
pub fn metres(u: i32) -> f64 { u as f64 / 1e6 }

/// The numbers that make a material what it is, one meaning each. Zero where a material does not do that.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Material { pub rho: f32, pub mu: f32, pub yield_pa: f32, pub eta: f32, pub manning: f32,
    /// How fast water soaks through, m/s.
    pub seep: f32,
    /// The shear of a current that picks grains up (Pa), and how fast they settle again (m/s).
    pub lift_pa: f32, pub fall: f32,
    /// Strength of whole bonds (Pa), the slip that breaks them (m; small is brittle), and how fast rest rebuilds them (1/s).
    pub bond_pa: f32, pub snap: f32, pub heal: f32,
    /// Strength when cement fills every gap, Pa.
    pub cement_pa: f32,
    /// How fast it stiffens as it cools (per C), and how well its surface radiates (0 to 1).
    pub stiffen: f32, pub glow: f32,
    /// Share of loose ground that is gaps, the rest, and the share as a fraction in whole numbers. Set with `set_pores`.
    pub(crate) pores: f32, pub(crate) solid: f32, pub(crate) pore: [i32; 2],
    /// Rock breaks, and cement makes rock of grains, by so many units of rock and of this at a time. Worked out from the
    /// densities each time a world gets its numbers.
    lot: [i32; 2], spare: [i32; 2],
    /// Heat it takes (J/kg K), where it turns solid, and where `eta` was measured (C).
    pub heat: f32, pub solid_c: f32, pub at_c: f32,
    /// Share of ice at which slush stops flowing, the rest, and the friction of ice.
    pub(crate) lock: f32, pub(crate) melt: f32, pub slick: f32 }
impl Material {
    /// Sets the share of gaps, to a thousandth.
    pub fn set_pores(&mut self, share: f64) {
        assert!((0.0..=0.9).contains(&share), "gaps are 0 to 0.9 of the ground"); let n = (share * 1000.0).round() as i32; let g = common(n, 1000);
        (self.pore, self.pores, self.solid) = ([n / g, 1000 / g], (n as f64 / 1000.0) as f32, ((1000 - n) as f64 / 1000.0) as f32);
    }
    /// Has gaps between its grains that water and cement can fill.
    pub fn pored(&self) -> bool { self.pore[0] > 0 }
    pub(crate) fn share(&self) -> f64 { self.pore[0] as f64 / self.pore[1].max(1) as f64 }
}
fn common(a: i32, b: i32) -> i32 { if b == 0 { a.max(1) } else { common(b, a % b) } }

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Params {
    pub size: [u32; 2],
    pub dx: f32,
    pub dt: f32,
    pub g: f32,
    pub air_c: f32,
    pub sun_w: f32,
    /// Sand lifted per Pa of excess shear, m/s.
    pub erode: f32,
    /// Strength of each of four rock kinds, Pa. Rock standing taller than this allows breaks to rubble.
    pub rock_pa: [f32; 4],
    pub mats: [Material; LAYERS],
    /// Quiet steps before a tile sleeps, then the speeds that count as quiet (um/s) for water and for everything else.
    pub rest: [u32; 4],
    /// How strongly damp sand sticks (Pa), how much rock water can dissolve (kg per kg),
    /// the share of sunlight that dries, and how fast cement dissolves (1/s).
    pub wet: [f32; 4],
    /// How fast each of the four rock kinds dissolves, m/s. Zero for insoluble rock.
    pub dissolve: [f32; 4],
    /// The layer that broken rock becomes, and the one that moving water carries, or `LAYERS` if it carries none.
    pub roles: [u32; 4],
}

impl Params {
    /// How many of the layers are grains. They lie below everything else.
    pub(crate) fn grains(&self) -> usize { self.mats.iter().take_while(|m| m.pored()).count() }
    /// What the layers are, written into the shader once, so that no step spends time on asking.
    fn layers(&self) -> String {
        let n = self.grains(); assert!((1..=3).contains(&n) && self.mats[n..].iter().all(|m| !m.pored()), "one to three layers of grains, below all others");
        let sum = |v: Vec<String>| if v.is_empty() { "0".to_string() } else { v.join(" + ") }; let h = |r: std::ops::Range<usize>| sum(r.map(|k| format!("s.h[{k}]")).collect());
        let [debris, carried, ..] = self.roles; let lifts = (carried as usize) < LAYERS; let carried = if lifts { carried } else { 0 }; assert!((debris as usize) < n && (carried as usize) < n);
        format!("const GRAINS = {n}u; const ALL_GRAINS = {}u; const DEBRIS = {debris}u; const CARRIED = {carried}u; const LIFTS = {lifts};\nfn pored(k: u32) -> bool {{ return k < GRAINS; }}\nfn loose(s: Cell) -> i32 {{ return {}; }}\nfn paste(s: Cell) -> i32 {{ return {}; }}\nfn shield(s: Cell) -> i32 {{ return {}; }}\n",
            (1 << n) - 1, h(0..n), h(n..LAVA), h(carried as usize + 1..WATER))
    }
    /// The part of the shader that lets heavy liquids sink into light ones, written out for the pairs these materials allow:
    /// both liquid, the upper one heavier. Friction between the two keeps them apart.
    fn sinking(&self) -> String {
        let m = &self.mats; let mut pairs = vec![]; let mut push = vec![vec![]; LAYERS];
        for a in 0..LAYERS { for b in a + 1..LAYERS {
            if m[a].mu > 0.0 || m[b].mu > 0.0 || m[b].rho <= m[a].rho { continue; }
            let here = |k: usize| format!("s.h[{k}] + t.h[{k}]");
            let clear: String = (a + 1..b).filter(|&i| m[i].mu > 0.0).map(|i| format!(" && {} == 0", here(i))).collect();
            pairs.push(format!("({} > 0 && {} > 0{clear})", here(a), here(b)));
            let keep = |x: String| if clear.is_empty() { x } else { format!("select(0.0, {x}, {})", &clear[4..]) };
            let extra = format!("max(p.mats[{b}].rho - p.mats[{a}].rho, 0.0)");
            push[a].push(keep(format!("{extra} * f32(t.h[{b}] - s.h[{b}]) / p.mats[{a}].rho")));
            // Where the heavy one stands against a wall of the light one only the part above the wall is pushed.
            push[b].push(keep(format!("{extra} * f32(t.h[{a}] - s.h[{a}]) / p.mats[{b}].rho * min(m.x / max(f32(s.h[{b}]), 1.0), m.y / max(f32(t.h[{b}]), 1.0))")));
        } }
        let any = |v: Vec<String>| if v.is_empty() { "false".to_string() } else { v.join(" || ") };
        let which = any((0..LAYERS).filter(|&k| !push[k].is_empty()).map(|k| format!("k == {k}u")).collect());
        let each: String = (0..LAYERS).filter(|&k| !push[k].is_empty()).map(|k| format!("    if k == {k}u {{ return {}; }}\n", push[k].join(" + "))).collect();
        format!("fn pairs(s: Cell, t: Cell) -> bool {{ return {}; }}\nfn sinks(k: u32) -> bool {{ return {which}; }}\nfn sunk(k: u32, s: Cell, t: Cell, m: vec2<f32>) -> f32 {{\n{each}    return 0.0;\n}}\n", any(pairs))
    }
    /// The same with everything worked out that follows from other numbers. Matter changes form by whole units of equal
    /// weight, so the densities that take part must be whole numbers of kg/m3. The heat of melting and boiling is still
    /// counted for one density of melt, water and snow each, so others are refused rather than counted wrongly.
    pub(crate) fn settled(mut self, before: Option<&Params>) -> Self {
        let rock = self.mats[LAVA].rho;
        for k in 0..self.grains() {
            let m = &mut self.mats[k]; assert!(m.rho.fract() == 0.0 && rock.fract() == 0.0 && (1.0..=3e4).contains(&m.rho), "grains need a density in whole kg/m3, not {}", m.rho);
            let g = common(rock as i32, m.rho as i32); let (of_rock, of_this) = (m.rho as i32 / g, rock as i32 / g); 
            // Where a few units weigh exactly the same, by those: then nothing is ever rounded. Otherwise one by one, with
            // rounding that is booked. A large lot would hold back every chip smaller than itself.
            // Grains turn by no less than 24, so that not every last one becomes stone.
            m.lot = if of_rock <= 32 { [of_rock, (1..).map(|n| n * of_this).find(|n| *n >= 24).unwrap()] } else { [1, 24] };
        }
        if let Some(b) = before {
            assert!(b.grains() == self.grains() && b.roles == self.roles, "a layer cannot become another kind of matter");
            for k in (0..self.grains()).chain([LAVA]) { assert!(b.mats[k].rho == self.mats[k].rho, "matter that is there cannot change its weight"); }
        }
        self
    }
    /// The shader as it is built for these numbers.
    pub fn shader(&self) -> String {
        let all = include_str!("matter.wgsl"); let (head, rest) = all.split_once("// <sinking>").unwrap(); let (_, tail) = rest.split_once("// </sinking>").unwrap();
        format!("{head}{}{}{tail}", self.layers(), self.sinking())
    }
    /// A world of the materials in `materials/earth.toml`.
    pub fn new(w: u32, h: u32, dx: f32) -> Self { Self::of(&materials::Materials::earth(), w, h, dx) }
    /// A world of these materials.
    pub fn of(all: &materials::Materials, w: u32, h: u32, dx: f32) -> Self {
        Params { size: [w, h], dx, dt: 1.0 / 120.0, g: 9.81, air_c: 10.0, sun_w: 0.0, erode: 1e-5, rock_pa: all.rock_pa, mats: all.mats,
            rest: [60, 1000, 100, 0], wet: [2500.0, 0.36, 0.5, 1e-3], dissolve: all.dissolve, roles: all.roles }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub struct Column { pub rock: i32, pub h: [i32; LAYERS], pub kind: u32 }

/// A solid box that keeps its shape: a foot, a crate, a pick. There are no surface types. It is weight on whatever is
/// under it, and the ground's own strength decides whether it stands, sinks, slides, floats or breaks something.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Thing {
    /// Middle of the underside, m from the corner of the world.
    pub at: [f32; 2],
    /// Height of the underside above the floor of the tile below it. Use `Thing::height` to read it.
    pub z: i32,
    pub mass: f32,
    /// Right, down the map, and up, m/s.
    pub speed: [f32; 3],
    /// Friction of its own underside.
    pub grip: f32,
    /// Half its width each way, m.
    pub half: [f32; 2],
    /// What holds it up now, N.
    pub bears: f32,
    /// Kept by the engine, as are the last three: where it last put its weight, and the state of its contact spring.
    pub spot: u32,
    /// Force from whoever moves it, N. Stays until changed.
    pub push: [f32; 3],
    pub give: f32,
    pub stiff: f32,
    /// Its height, m. With one it takes up room in water, mud and lava: it floats, dives and is held by them. 0: it only lies on top.
    pub tall: f32,
    /// Speed its feet or strokes try to go at, m/s. The ground or water gives what grip it has, and is pushed back as hard.
    pub stride: [f32; 2],
}
impl Thing {
    pub fn new(at: [f32; 2], z: f64, size: [f32; 2], mass: f32) -> Self { Thing { at, z: units(z), mass, grip: 0.8, half: size.map(|s| s / 2.0), ..Default::default() } }
    /// The same, so high, m: it takes up room in what flows.
    pub fn tall(mut self, m: f32) -> Self { self.tall = m; self }
    /// Height of the underside above its tile's floor, m, without the small sag of the contact spring.
    pub fn height(&self) -> f64 { metres(self.z) + self.give as f64 }
}

/// Matter put into (positive) or taken from (negative) one column. New lava arrives at `hot_c`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Edit { pub cell: u32, pub rock: i32, pub h: [i32; LAYERS], pub hot_c: f32, pub kind: i32, pub soak: i32, pub bond: i32, pub warm: i32, pub cement: i32, pub salt: i32 }

impl Edit {
    pub fn new(cell: u32) -> Self { Edit { cell, rock: 0, h: [0; LAYERS], hot_c: 1150.0, kind: -1, soak: 0, bond: -1, warm: 0, cement: 0, salt: 0 } }
    pub fn with(mut self, layer: usize, m: f64) -> Self { self.h[layer] = units(m); self }
}

/// Bond byte `b` (0 to 255) for all four bonding layers, for `Edit::bond`.
pub fn bonded(b: u8) -> i32 { assert!(b < 255, "255 in every byte means leave alone"); i32::from_le_bytes([b; 4]) }

/// Everything booked so far, in units (heat in 100 J/m2). Rock is entry 6.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ledger { pub added: [i64; 7], pub taken: [i64; 7], pub steam: i64, pub heat_in: i64, pub heat_out: i64, pub melted: i64, pub frozen: i64, pub cracked: i64,
    /// Weight that rounding took out of the ground less what it put in, kg/m3 x um. Zero if the densities have a simple ratio.
    pub rounded: i64,
    /// Column-steps spent close to the largest number that fits: 1600 m above the floor, or 390 m of fresh lava. Should be 0.
    pub strained: i64,
    /// Edits turned away for want of room. They added, took and booked nothing.
    pub refused: i64 }

/// Why the method holds something back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The step would become unstable or overdraw a column. Smaller steps need it less.
    Stability,
    /// The columns, or a fixed amount of work, cannot show it. Smaller steps do not help.
    Method,
    /// A rough guess at nature that stands in for a law.
    Guess,
}
/// A limit built into the method, and what it did so far. None of them is a property of matter: where one acts, the
/// answer is not what the laws alone would give.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limit { pub name: &'static str, pub why: Why,
    /// Columns, faces or things, times steps.
    pub times: i64,
    /// Everything it held back, added up, in `unit`.
    pub amount: f64, pub unit: &'static str }
const LIMITS: [(&str, Why, f64, &str); 9] = [
    ("speed cut to half a cell per step", Why::Stability, 1e-6, "m of depth not moved"),
    ("ground water flow rate", Why::Stability, 1e-6, "m of water not moved"),
    ("ground water, a fifth of what is free", Why::Stability, 1e-6, "m of water not moved"),
    ("contact spring sags over a tenth of a cell", Why::Stability, 1e-6, "m of sag, summed over steps"),
    ("push of soft ground on a thing", Why::Stability, 1.0, "N s"),
    ("loose step under a thing too steep to be a slope", Why::Method, 1e-6, "m left out"),
    ("contact rounds ran out", Why::Method, 0.0, ""),
    ("rock sheds at most 2 m/s", Why::Method, 1e-6, "m of rock kept back"),
    ("water carries at most 30% silt", Why::Guess, 1e-6, "m of sand left lying"),
];

/// Where lava turns to rock, C.
fn lava_heat(p: &Params, h: i32, c: f64) -> f64 { let m = &p.mats[LAVA]; (c - m.solid_c as f64) * m.rho as f64 * m.heat as f64 * metres(h) / 100.0 }

/// A list of edits on the GPU, made by [`World::edits`] or [`World::edits_whole`].
pub struct Edits { bind: wgpu::BindGroup, len: u32, room: u32, whole: bool }

/// How much matter a world has room for. Memory is given out in pages of 256 columns, only for what is there.
/// When a step might need more than is left, the whole world pauses: nothing is lost, and `World::grow` lets it go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    /// Pages for layers (3 kB each) and for what they carry (1 kB each), awake or asleep.
    pub layers: u32,
    pub goods: u32,
    /// Working pages for the layers (4 kB each) and the goods (2 kB each) of running tiles.
    pub running: u32,
    pub loads: u32,
    /// Tiles that may run at once (8 kB each).
    pub tiles: u32,
}
impl Room {
    /// What slow passes and solid things may ask for on top, at most.
    fn aside(size: [u32; 2], things: u32) -> [u32; 4] { let [x, y] = size.map(|s| s / SIDE); let slow = x.div_ceil(8) * y.div_ceil(8); [5 * slow + (9 * things).min(x * y), 16 * slow, 0, 0] }
    /// Enough for every layer and good everywhere, all of it moving. Never pauses.
    pub fn full(size: [u32; 2]) -> Self { let t = size[0] / SIDE * (size[1] / SIDE); let a = Self::aside(size, World::MOST_THINGS as u32); Room { layers: 6 * t + a[0], goods: 9 * t + a[1], running: 6 * t, loads: 7 * t, tiles: t } }
    /// Enough for what is in `columns`, half as much again, and `awake` tiles running with about four layers and four goods.
    pub fn enough(size: [u32; 2], columns: &[Column], awake: u32) -> Self {
        let (full, a) = (Self::full(size), Self::aside(size, World::MOST_THINGS as u32));
        let held: u32 = notes(size[0], columns, &vec![[0; 9]; columns.len()]).iter().map(|n| n.count_ones()).sum(); let awake = awake.min(full.tiles);
        Room { layers: (held * 3 / 2 + 2 * awake + a[0]).min(full.layers), goods: (held + 4 * awake + a[1]).min(full.goods), running: 4 * awake, loads: 4 * awake, tiles: awake }
    }
    fn caps(&self) -> [u32; 4] { [self.layers, self.goods, self.running, self.loads] }
}
/// How full a world is: pages in use, in the order of `Room`, whether it has paused, and how many steps it has really taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Use { pub used: Room, pub paused: bool, pub steps: u32 }

pub struct Gpu { pub device: wgpu::Device, pub queue: wgpu::Queue, pub name: String }

impl Gpu {
    /// Vulkan, or Metal on a Mac. DirectX is left out: the shader does not compile there, and without this it was sometimes
    /// handed out when many programs asked at once. The variable `WGPU_BACKEND` chooses another.
    pub fn new() -> Self {
        // One at a time: when two threads ask at the same moment, the driver may tell one of them that there is no GPU.
        static ASKING: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _turn = ASKING.lock().unwrap_or_else(|e| e.into_inner());
        let backends = wgpu::Backends::from_env().unwrap_or(wgpu::Backends::VULKAN | wgpu::Backends::METAL);
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends, ..Default::default() });
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).unwrap_or_else(|| panic!("no GPU found for {backends:?}"));
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: adapter.limits(), required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY, ..Default::default() }, None)).expect("no device");
        let info = adapter.get_info();
        Gpu { device, queue, name: format!("{} ({:?}, driver {})", info.name, info.backend, info.driver_info) }
    }

    pub fn wait(&self) { self.device.poll(wgpu::Maintain::Wait); }

    /// Copies a whole buffer back from the GPU.
    pub fn read<T: Pod>(&self, from: &wgpu::Buffer) -> Vec<T> { self.read_part(from, from.size()) }
    fn read_part<T: Pod>(&self, from: &wgpu::Buffer, size: u64) -> Vec<T> {
        let to = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None, size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_buffer_to_buffer(from, 0, &to, 0, size);
        self.queue.submit([e.finish()]);
        to.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("readback"));
        self.wait();
        let out = bytemuck::pod_collect_to_vec(&to.slice(..).get_mapped_range());
        out
    }
}

const AWAKE: [&str; 5] = ["drive", "friction", "afford", "settle", "commit"];

pub struct World {
    /// What the materials are called, in the order of the slots and then the four kinds of rock.
    names: [String; LAYERS + 4],
    pub params: Params,
    layout: wgpu::BindGroupLayout,
    plain: wgpu::PipelineLayout,
    pipes: std::collections::HashMap<&'static str, wgpu::ComputePipeline>,
    bind: wgpu::BindGroup,
    aim: wgpu::BindGroup,
    aimed: wgpu::Buffer,
    uniform: wgpu::Buffer,
    /// stock, held, vel, star, moved, share, tiles, awake, ledger, stance, freight, things, pages, pools
    buffers: Vec<wgpu::Buffer>,
    room: Room,
    grown: u32,
    things: u32,
}

/// Temperature of lava `h` deep that holds `hot`, C.
pub fn lava_c(p: &Params, h: i32, hot: i32) -> f64 { let m = &p.mats[LAVA]; m.solid_c as f64 + hot as f64 * 100.0 / (m.rho as f64 * m.heat as f64 * metres(h.max(1))) }

impl World {
    /// Gives answers the names of these materials. They must be the ones the world was made of.
    pub fn named(mut self, all: &materials::Materials) -> Self {
        let mut p = self.params; p.mats = all.mats; assert!(bytemuck::bytes_of(&p.settled(None).mats) == bytemuck::bytes_of(&self.params.mats), "this world is made of other materials"); self.names = all.names.clone(); self
    }
    /// Lava in `columns` starts at 1150 C, everything else cold.
    pub fn new(gpu: &Gpu, params: Params, columns: &[Column]) -> Self {
        Self::raised(gpu, params, &vec![0; columns.len() / (SIDE * SIDE) as usize], columns)
    }

    /// The same, on land of any height. Each tile has a floor, in whole metres, and the rock in its columns is
    /// measured from there. Give floors well below the rock: nothing can be dug deeper.
    pub fn raised(gpu: &Gpu, params: Params, floors: &[i32], columns: &[Column]) -> Self { Self::build(gpu, params, floors, columns, Room::full(params.size), true) }

    /// The same, with only so much room. It starts asleep, except where there is open water or lava; the motion law wakes
    /// whatever would not lie still within 64 steps.
    pub fn within(gpu: &Gpu, params: Params, floors: &[i32], columns: &[Column], room: Room) -> Self { Self::build(gpu, params, floors, columns, room, false) }

    fn build(gpu: &Gpu, params: Params, floors: &[i32], columns: &[Column], room: Room, all_awake: bool) -> Self {
        let params = params.settled(None); let d = &gpu.device;
        let n = columns.len();
        assert_eq!(n, (params.size[0] * params.size[1]) as usize);
        assert!(params.size.iter().all(|s| s % SIDE == 0), "world sides must be multiples of {SIDE}");
        assert!(columns.iter().all(|c| c.rock >= 0 && c.h.iter().all(|&a| a >= 0)), "negative depth");
        let tiles = n / (SIDE * SIDE) as usize;
        assert_eq!(floors.len(), tiles, "one floor for each tile");
        let wide = (params.size[0] / SIDE) as usize;
        assert!((0..tiles).all(|t| (t % wide + 1 == wide || floors[t].abs_diff(floors[t + 1]) <= 500) && (t + wide >= tiles || floors[t].abs_diff(floors[t + wide]) <= 500)), "floors of neighbouring tiles may differ by at most 500 m");
        assert!(columns.iter().all(|c| c.rock as i64 + c.h.iter().map(|&a| a as i64).sum::<i64>() <= 1_600_000_000), "a column may reach at most 1600 m above its floor");
        assert!(columns.iter().all(|c| lava_heat(&params, c.h[LAVA], 1150.0) < 1.9e9), "lava this deep holds more heat than a column can count (390 m at 1150 C)");
        
        let slot = |i: u32, ty| wgpu::BindGroupLayoutEntry { binding: i, visibility: wgpu::ShaderStages::COMPUTE, count: None,
            ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None } };
        let store = |only| wgpu::BufferBindingType::Storage { read_only: only };
        let entries: Vec<_> = (0..16).map(|i| slot(i, match i { 0 => wgpu::BufferBindingType::Uniform, i => store(i == 10) })).collect();
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &entries });
        let aim_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[slot(0, store(false))] });
        let lay = |groups: &[&wgpu::BindGroupLayout]| d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: groups, push_constant_ranges: &[] });
        let (plain, aiming) = (lay(&[&layout]), lay(&[&layout, &aim_layout]));
        let module = module(d, &params);
        let pipes = AWAKE.iter().chain(&["reset", "gather", "age", "aim", "warm", "seep", "doze", "fresh", "ready", "check", "edit", "clear", "press"]).map(|&name| (name, compile(d, &module, if name == "aim" { &aiming } else { &plain }, name))).collect();
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST;
        let empty = |bytes: usize| d.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes as u64, usage, mapped_at_creation: false });
        let filled = |bytes: &[u8], usage| d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage });
        let hot: Vec<[i32; 9]> = columns.iter().map(|c| [lava_heat(&params, c.h[LAVA], 1150.0) as i32, 0, 0, 0, 0, 0, 0, 0, 0]).collect();
        // Each tile starts with a note of the layers and goods in it, and a page for each of them.
        let notes = notes(params.size[0], columns, &hot); let caps = room.caps();
        assert!(caps.iter().all(|&c| (1..1 << 22).contains(&c)) && room.tiles > 0, "room for at least one page of each kind, and at most 4 million");
        let mut pages = vec![0u32; tiles * 32]; let mut used = [0u32; 4];
        for (t, n) in notes.iter().enumerate() { for j in (0..15).filter(|j| n >> j & 1 == 1) { let k = (j >= 6) as usize; used[k] += 1; pages[t * 32 + j] = used[k]; } }
        assert!(used[0] <= caps[0] && used[1] <= caps[1], "no room for what is already there: {used:?} pages");
        let wet = |t: usize| notes[t] & (1 << WATER | 1 << LAVA) != 0;
        let state: Vec<[i32; 10]> = (0..tiles).map(|t| [if all_awake || wet(t) { 0 } else { params.rest[0] as i32 }, 0, floors[t], 0, notes[t] as i32, 0, 0, 0, notes[t] as i32, 0]).collect();
        // What each column's rest is judged by: height of what is solid, with snow, and depth of water.
        let stance: Vec<[i32; 2]> = columns.iter().map(|c| [c.rock + c.h[..4].iter().sum::<i32>() + c.h[SNOW], c.h[WATER]]).collect();
        let stock = { let mut v = spread(params.size[0], 2, columns.len() * 2, &(0..2).map(|j| (0..tiles as u32).map(|t| t * 2 + j).collect()).collect::<Vec<Vec<u32>>>(), |i, j| if j == 0 { columns[i].rock } else { columns[i].kind as i32 });
            v.extend(spread(params.size[0], 6, (caps[0] as usize + 1) * 256, &of_pages(&pages, 0..6), |i, j| columns[i].h[j])); v };
        let held = spread(params.size[0], 9, (caps[1] as usize + 1) * 256, &of_pages(&pages, 6..15), |i, j| hot[i][j]);
        let room_for = |k: usize| (caps[k] as usize + 1) * 2048;
        let buffers = vec![filled(bytemuck::cast_slice(&stock), usage), filled(bytemuck::cast_slice(&held), usage), empty(room_for(0)), empty(room_for(2)), empty(room_for(2)), empty(room.tiles as usize * 8192),
            filled(bytemuck::cast_slice(&state), usage), empty(32 + tiles * 4), empty(336), filled(bytemuck::cast_slice(&stance), usage), empty(room_for(3)), empty(Self::MOST_THINGS * 80),
            filled(bytemuck::cast_slice(&pages), usage), filled(bytemuck::cast_slice(&pools(params.size, caps, [0, 1, 2, 3].map(|k| (used[k] + 1..=caps[k]).collect()), 0)), usage)];
        let uniform = filled(bytemuck::bytes_of(&params), wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        let aimed = empty_indirect(d);
        let aim = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &aim_layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: aimed.as_entire_binding() }] });
        let none = filled(&[0; 64], usage);
        let bind = bind_all(d, &layout, &uniform, &buffers, &none);
        World { params, layout, plain, pipes, bind, aim, aimed, uniform, buffers, room, grown: 0, things: 0, names: materials::Materials::earth().names }
    }

    /// GPU memory this world has set aside, bytes.
    pub fn bytes(&self) -> u64 { self.buffers.iter().map(|b| b.size()).sum() }

    /// How full it is, whether it has paused for want of room, and how many steps it has taken.
    pub fn usage(&self, gpu: &Gpu) -> Use {
        let (a, p): (Vec<u32>, Vec<u32>) = (gpu.read_part(&self.buffers[7], 32), gpu.read_part(&self.buffers[13], 128));
        let used = |k: usize| p[8 * k + 3] - (p[8 * k + 1] - p[8 * k].min(p[8 * k + 2]));
        Use { used: Room { layers: used(0), goods: used(1), running: used(2), loads: used(3), tiles: a[1] }, paused: a[2] == 1, steps: a[0] - a[2] }
    }

    /// Makes more room, and lets a paused world go on exactly where it stopped. Edits prepared before must be made again.
    pub fn grow(&mut self, gpu: &Gpu, room: Room) {
        let (old, new) = (self.room.caps(), room.caps());
        assert!(old.iter().zip(&new).all(|(a, b)| a <= b && *b < 1 << 22) && room.tiles >= self.room.tiles, "a world can only grow");
        let p: Vec<u32> = gpu.read(&self.buffers[13]);
        let free = [0, 1, 2, 3].map(|k| { let h = &p[8 * k..]; let head = h[0].min(h[2]); (head..h[1]).map(|i| p[32 + (h[4] + i % h[3]) as usize]).chain(old[k] + 1..=new[k]).collect() });
        let n = self.params.size[0] as u64 * self.params.size[1] as u64; let page = |k: usize, bytes: u64| (new[k] as u64 + 1) * bytes;
        let mut e = gpu.device.create_command_encoder(&Default::default());
        for (b, size) in [(0, n * 8 + page(0, 1024)), (1, page(1, 1024)), (2, page(0, 2048)), (3, page(2, 2048)), (4, page(2, 2048)), (5, room.tiles as u64 * 8192), (10, page(3, 2048))] {
            let to = gpu.device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: self.buffers[b].usage(), mapped_at_creation: false });
            e.copy_buffer_to_buffer(&self.buffers[b], 0, &to, 0, self.buffers[b].size()); self.buffers[b] = to;
        }
        gpu.queue.submit([e.finish()]);
        self.buffers[13] = gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&pools(self.params.size, new, free, self.things)), usage: self.buffers[13].usage() });
        let none = gpu.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 64, usage: wgpu::BufferUsages::STORAGE, mapped_at_creation: false });
        self.bind = bind_all(&gpu.device, &self.layout, &self.uniform, &self.buffers, &none); self.room = room; self.grown += 1;
    }

    pub const MOST_THINGS: usize = 256;
    /// Puts solid things in the world, in place of any already there. They must not overlap: things do not feel each other yet.
    pub fn place(&mut self, gpu: &Gpu, list: &[Thing]) {
        assert!(list.len() <= Self::MOST_THINGS, "at most {} things", Self::MOST_THINGS);
        assert!(list.iter().all(|t| t.mass > 0.0 && t.half.iter().all(|&h| h > 0.0 && 2.0 * h <= 13.0 * self.params.dx)), "a thing needs weight, and may be at most 13 cells wide");
        // Each new thing also lifts the weight its slot last put down. A slot left over lifts it and stays empty.
        let old: Vec<Thing> = if self.things == 0 { vec![] } else { gpu.read(&self.buffers[11]) };
        self.things = self.things.max(list.len() as u32);
        gpu.queue.write_buffer(&self.buffers[7], 16, bytemuck::bytes_of(&self.things));
        gpu.queue.write_buffer(&self.buffers[13], 24, bytemuck::bytes_of(&Room::aside(self.params.size, self.things)[0]));
        let slots: Vec<Thing> = (0..self.things as usize).map(|i| Thing { spot: old.get(i).map_or(!0, |o| o.spot), ..list.get(i).copied().unwrap_or_default() }).collect();
        if !slots.is_empty() { gpu.queue.write_buffer(&self.buffers[11], 0, bytemuck::cast_slice(&slots)); }
    }
    pub fn things(&self, gpu: &Gpu) -> Vec<Thing> {
        if self.things == 0 { return vec![]; }
        let mut all: Vec<Thing> = gpu.read(&self.buffers[11]); all.retain(|t| t.mass > 0.0); all
    }
    /// Changes the force on one thing, N.
    pub fn push(&self, gpu: &Gpu, thing: usize, force: [f32; 3]) {
        assert!(thing < self.things as usize, "no such thing");
        gpu.queue.write_buffer(&self.buffers[11], thing as u64 * 80 + 48, bytemuck::bytes_of(&force));
    }

    /// Edits that each stand alone. If memory runs short **some columns are changed and others are not**: each column gets
    /// all of its edit or none of it, and `Ledger::refused` counts those that got none. For all or nothing: `edits_whole`.
    /// A paused world refuses every edit, because its next step is already laid out. After `grow`, run one step first.
    pub fn edits(&self, gpu: &Gpu, list: &[Edit]) -> Edits { self.listed(gpu, list, false) }
    /// Edits that belong together: all of them are made, or none is and `Ledger::refused` rises by the length of the list.
    /// Several lists passed to one `run` are still separate from each other.
    pub fn edits_whole(&self, gpu: &Gpu, list: &[Edit]) -> Edits { self.listed(gpu, list, true) }
    fn listed(&self, gpu: &Gpu, list: &[Edit], whole: bool) -> Edits {
        let mut seen: Vec<u32> = list.iter().map(|e| e.cell).collect();
        seen.sort_unstable();
        assert!(!list.is_empty() && seen.windows(2).all(|w| w[0] != w[1]) && seen[seen.len() - 1] < self.params.size[0] * self.params.size[1], "an edit list needs distinct columns inside the world");
        assert!(list.iter().all(|e| lava_heat(&self.params, e.h[LAVA], e.hot_c as f64) < 1.9e9), "lava this deep holds more heat than a column can count");
        let b = gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(list), usage: wgpu::BufferUsages::STORAGE });
        Edits { bind: bind_all(&gpu.device, &self.layout, &self.uniform, &self.buffers, &b), len: list.len() as u32, room: self.grown, whole }
    }

    pub fn run(&self, gpu: &Gpu, once: &[&Edits], every: &[&Edits], steps: u32) {
        let mut done = 0;
        let mut first = true;
        while done < steps || first {
            let batch = (steps - done).min(32);
            let mut e = gpu.device.create_command_encoder(&Default::default());
            {
                let mut pass = e.begin_compute_pass(&Default::default());
                if first { for l in once { self.apply(&mut pass, l); } }
                for _ in 0..batch {
                    for l in every { self.apply(&mut pass, l); }
                    self.step(&mut pass);
                }
            }
            gpu.queue.submit([e.finish()]);
            done += batch;
            first = false;
        }
    }

    fn apply(&self, pass: &mut wgpu::ComputePass, l: &Edits) {
        assert_eq!(l.room, self.grown, "the world has grown since these edits were prepared; make them again");
        pass.set_bind_group(0, &l.bind, &[]);
        for name in ["fresh", "ready", "check", "edit"] {
            if name == "check" && !l.whole { continue; }
            pass.set_pipeline(&self.pipes[name]); pass.dispatch_workgroups(if name == "fresh" { 1 } else { l.len.div_ceil(64) }, 1, 1);
        }
    }

    /// Every dispatch of one step, in order. `None` means as many groups as there are tiles awake.
    fn passes(&self) -> Vec<(&'static str, Option<[u32; 2]>)> {
        let [x, y] = self.params.size.map(|s| s / SIDE);
        let (all, blocks) = ((x * y).div_ceil(256), [x.div_ceil(8), y.div_ceil(8)]);
        let every = Some([all.min(255), all.div_ceil(255)]);
        let mut list = vec![("reset", Some([1, 1])), ("gather", every), ("age", every), ("aim", Some([1, 1]))];
        if self.things > 0 { list.extend([("clear", Some([self.things, 1])), ("press", Some([self.things, 1]))]); }
        list.extend(AWAKE.map(|name| (name, None)));
        list.extend([("warm", Some([256, (x * y).div_ceil(64).div_ceil(256)])), ("seep", Some(blocks)), ("doze", Some(blocks))]);
        list
    }
    fn dispatch(&self, pass: &mut wgpu::ComputePass, name: &str, groups: Option<[u32; 2]>) {
        pass.set_pipeline(&self.pipes[name]);
        match groups { Some([x, y]) => pass.dispatch_workgroups(x, y, 1), None => pass.dispatch_workgroups_indirect(&self.aimed, 0) }
    }
    fn step(&self, pass: &mut wgpu::ComputePass) {
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_bind_group(1, &self.aim, &[]);
        for (name, groups) in self.passes() { self.dispatch(pass, name, groups); }
    }

    /// Runs one step pass by pass, and calls `after` with the name of each pass that has just finished. Slow: for finding
    /// out what each pass does to the world, such as to its energy.
    pub fn step_by_step(&self, gpu: &Gpu, mut after: impl FnMut(&str)) {
        for (name, groups) in self.passes() {
            let mut e = gpu.device.create_command_encoder(&Default::default());
            { let mut pass = e.begin_compute_pass(&Default::default()); pass.set_bind_group(0, &self.bind, &[]); pass.set_bind_group(1, &self.aim, &[]); self.dispatch(&mut pass, name, groups); }
            gpu.queue.submit([e.finish()]);
            after(name);
        }
    }
    /// Face speeds after gravity and flow but before contact, as the last step left them. Only for tiles that ran.
    pub fn free_speeds(&self, gpu: &Gpu) -> Vec<[[f32; LAYERS]; 2]> { self.faces(gpu, 3, 16) }

    /// Runs `steps` steps and times every GPU pass of each, in ms. Slower than `run`, which lets passes share set-up.
    pub fn profile(&self, gpu: &Gpu, every: &[&Edits], steps: u32) -> Vec<(&'static str, Vec<f64>)> {
        assert!(gpu.device.features().contains(wgpu::Features::TIMESTAMP_QUERY), "this GPU cannot time passes");
        let list = self.passes(); let n = 2 * list.len() as u32;
        let set = gpu.device.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: n });
        let to = gpu.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: n as u64 * 8, usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        let mut out: Vec<_> = list.iter().map(|&(name, _)| (name, vec![])).collect();
        for _ in 0..steps {
            let mut e = gpu.device.create_command_encoder(&Default::default());
            if !every.is_empty() { let mut pass = e.begin_compute_pass(&Default::default()); for l in every { self.apply(&mut pass, l); } }
            for (i, &(name, groups)) in list.iter().enumerate() {
                let i = 2 * i as u32;
                let mut pass = e.begin_compute_pass(&wgpu::ComputePassDescriptor { label: None, timestamp_writes: Some(wgpu::ComputePassTimestampWrites { query_set: &set, beginning_of_pass_write_index: Some(i), end_of_pass_write_index: Some(i + 1) }) });
                pass.set_bind_group(0, &self.bind, &[]);
                pass.set_bind_group(1, &self.aim, &[]);
                self.dispatch(&mut pass, name, groups);
            }
            e.resolve_query_set(&set, 0..n, &to, 0);
            gpu.queue.submit([e.finish()]);
            let t: Vec<u64> = gpu.read(&to);
            for (o, t) in out.iter_mut().zip(t.chunks(2)) { o.1.push(t[1].saturating_sub(t[0]) as f64 * gpu.queue.get_timestamp_period() as f64 * 1e-6); }
        }
        out
    }

    /// Reads pages back into records of `W` numbers, one for each column. A page number of 0 stands for zeros.
    fn records<const W: usize>(&self, gpu: &Gpu, buffer: usize, first: usize, pages: &[Vec<u32>]) -> Vec<[i32; W]> {
        let data: Vec<i32> = gpu.read(&self.buffers[buffer]); let wide = self.params.size[0] as usize;
        (0..wide * self.params.size[1] as usize).map(|i| { let (t, l) = tile_and_spot(wide, i); std::array::from_fn(|j| data[first + pages[j][t] as usize * 256 + l]) }).collect()
    }
    pub fn columns(&self, gpu: &Gpu) -> Vec<Column> {
        let pages: Vec<u32> = gpu.read(&self.buffers[12]); let n = (self.params.size[0] * self.params.size[1]) as usize;
        let own: Vec<Vec<u32>> = (0..2).map(|j| (0..n as u32 / 256).map(|t| t * 2 + j).collect()).collect();
        self.records::<2>(gpu, 0, 0, &own).into_iter().zip(self.records::<6>(gpu, 0, 2 * n, &of_pages(&pages, 0..6))).map(|([rock, kind], h)| Column { rock, h, kind: kind as u32 & 3 }).collect()
    }
    /// Weight of solid things standing on each column, kg/m2, as the last step left it.
    pub fn loads(&self, gpu: &Gpu) -> Vec<f32> {
        let n = self.params.size[0] * self.params.size[1]; let own = vec![(0..n / 256).map(|t| t * 2 + 1).collect()];
        self.records::<1>(gpu, 0, 0, &own).into_iter().map(|[kind]| (kind as u32 >> 2) as f32 * 0.25).collect()
    }
    /// What each column holds besides its layers. Index with `HOT` to `BOND`.
    pub fn held(&self, gpu: &Gpu) -> Vec<[i32; 9]> { let pages: Vec<u32> = gpu.read(&self.buffers[12]); self.records(gpu, 1, 0, &of_pages(&pages, 6..15)) }
    /// Face speeds, m/s: `[right, lower][layer]`.
    pub fn speeds(&self, gpu: &Gpu) -> Vec<[[f32; LAYERS]; 2]> { self.faces(gpu, 2, 0) }
    fn faces(&self, gpu: &Gpu, buffer: usize, first: usize) -> Vec<[[f32; LAYERS]; 2]> {
        let pages: Vec<u32> = gpu.read(&self.buffers[12]);
        let both: Vec<Vec<u32>> = (0..12).map(|j| (0..pages.len() / 32).map(|t| pages[t * 32 + first + j % 6] * 2 + j as u32 / 6).collect()).collect();
        self.records::<12>(gpu, buffer, 0, &both).into_iter().map(|v| std::array::from_fn(|d| std::array::from_fn(|k| f32::from_bits(v[d * 6 + k] as u32)))).collect()
    }
    /// Change the weather or any material number while running.
    pub fn set(&mut self, gpu: &Gpu, params: Params) {
        assert_eq!(self.params.size, params.size, "the world cannot change size");
        let params = params.settled(Some(&self.params));
        // Other liquids may now sink into each other.
        if params.sinking() != self.params.sinking() { let m = module(&gpu.device, &params); for name in ["drive", "doze"] { self.pipes.insert(name, compile(&gpu.device, &m, &self.plain, name)); } }
        self.params = params;
        gpu.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&params));
    }
    /// Tiles that ran in the last step.
    pub fn awake(&self, gpu: &Gpu) -> u32 { gpu.read::<u32>(&self.buffers[7])[1] }

    pub fn ledger(&self, gpu: &Gpu) -> Ledger {
        let v: Vec<i64> = gpu.read(&self.buffers[8]);
        Ledger { added: v[0..7].try_into().unwrap(), taken: v[7..14].try_into().unwrap(), steam: v[14], heat_in: v[15], heat_out: v[16], melted: v[17], frozen: v[18], cracked: v[19], rounded: v[40] - v[41], strained: v[20], refused: v[21] }
    }

    /// Every limit of the method, and how often it acted since the world was made. Counting changes no result.
    pub fn limits(&self, gpu: &Gpu) -> Vec<Limit> {
        let v: Vec<i64> = gpu.read(&self.buffers[8]);
        LIMITS.iter().enumerate().map(|(i, &(name, why, scale, unit))| Limit { name, why, times: v[22 + 2 * i], amount: v[23 + 2 * i] as f64 * scale, unit }).collect()
    }

    /// Mass on hand less mass booked in, in micrograms-per-m2 steps (kg/m3 x micrometres). Never changes.
    pub fn mass(&self, gpu: &Gpu) -> i128 {
        let (c, q, l) = (self.columns(gpu), self.held(gpu), self.ledger(gpu));
        let rho = |k: usize| self.params.mats[k].rho as i128;
        let mut m = l.rounded as i128 + 100 * l.steam as i128 * rho(WATER) - (l.added[6] - l.taken[6]) as i128 * rho(LAVA);
        for k in 0..LAYERS { m -= (l.added[k] - l.taken[k]) as i128 * rho(k); }
        for (c, q) in c.iter().zip(&q) {
            m += (c.rock as i128 + (q[SALT] + q[BRINE] + q[CEMENT]) as i128) * rho(LAVA) + q[SILT] as i128 * rho((self.params.roles[1] as usize) % LAYERS) + q[SOAK] as i128 * rho(WATER);
            for k in 0..LAYERS { m += c.h[k] as i128 * rho(k); }
        }
        m
    }

    /// Heat on hand less every heat movement booked. Never changes. Lava's heat is counted above its melting point;
    /// the rest is a fixed amount for each unit of lava, so the mass book already covers it.
    pub fn heat_book(&self, gpu: &Gpu) -> i64 {
        let l = self.ledger(gpu);
        self.held(gpu).iter().map(|q| q[HOT] as i64 + q[WARM] as i64 + q[THAW] as i64).sum::<i64>() - l.heat_in + l.heat_out + 99 * l.melted + 2257 * l.steam - 108 * l.frozen
    }
}

/// Which tile column `i` is in, and its place there.
fn tile_and_spot(wide: usize, i: usize) -> (usize, usize) { let side = SIDE as usize; let (x, y) = (i % wide, i / wide); (y / side * (wide / side) + x / side, y % side * side + x % side) }
/// A bit for each layer and good in each tile.
fn notes(wide: u32, columns: &[Column], held: &[[i32; 9]]) -> Vec<u32> {
    let mut notes = vec![0; columns.len() / 256];
    for (i, (c, q)) in columns.iter().zip(held).enumerate() { for (b, &x) in c.h.iter().chain(q).enumerate() { notes[tile_and_spot(wide as usize, i).0] |= ((x != 0) as u32) << b; } }
    notes
}
/// The page each tile has for each of these numbers.
fn of_pages(pages: &[u32], which: std::ops::Range<usize>) -> Vec<Vec<u32>> { which.map(|j| pages.iter().skip(j).step_by(32).copied().collect()).collect() }
/// Lays numbers out on their pages. Page 0 stays empty where `pages` starts from 1.
fn spread(wide: u32, words: usize, len: usize, pages: &[Vec<u32>], value: impl Fn(usize, usize) -> i32) -> Vec<i32> {
    let mut out = vec![0; len];
    for i in 0..pages[0].len() * 256 { let (t, l) = tile_and_spot(wide as usize, i); for j in 0..words { let x = value(i, j); if x != 0 { out[pages[j][t] as usize * 256 + l] = x; } } }
    out
}
/// The four rings of free pages, with a head of 8 numbers each: see `Pool` in the shader.
fn pools(size: [u32; 2], caps: [u32; 4], free: [Vec<u32>; 4], things: u32) -> Vec<u32> {
    let mut out = vec![0; 32 + caps.iter().sum::<u32>() as usize]; let (mut first, extra) = (0, Room::aside(size, things));
    for k in 0..4 { let n = free[k].len() as u32; out[8 * k..8 * k + 8].copy_from_slice(&[0, n, n, caps[k], first, 0, extra[k], 0]); out[32 + first as usize..][..n as usize].copy_from_slice(&free[k]); first += caps[k]; }
    out
}

fn module(d: &wgpu::Device, params: &Params) -> wgpu::ShaderModule { d.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("matter.wgsl"), source: wgpu::ShaderSource::Wgsl(params.shader().into()) }) }
fn compile(d: &wgpu::Device, module: &wgpu::ShaderModule, layout: &wgpu::PipelineLayout, name: &str) -> wgpu::ComputePipeline {
    d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(name), layout: Some(layout), module, entry_point: Some(name), compilation_options: Default::default(), cache: None })
}

fn empty_indirect(d: &wgpu::Device) -> wgpu::Buffer {
    d.create_buffer(&wgpu::BufferDescriptor { label: None, size: 12, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDIRECT, mapped_at_creation: false })
}

fn bind_all(d: &wgpu::Device, layout: &wgpu::BindGroupLayout, uniform: &wgpu::Buffer, buffers: &[wgpu::Buffer], edits: &wgpu::Buffer) -> wgpu::BindGroup {
    let (first, last) = buffers.split_at(9);
    let all: Vec<_> = std::iter::once(uniform).chain(first).chain([edits]).chain(last).enumerate()
        .map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() }).collect();
    d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &all })
}

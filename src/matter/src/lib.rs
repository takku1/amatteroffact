//! The matter engine: rock, rubble, sand, mud, lava, water and snow in one system.
//!
//! Materials differ only in their numbers. Rigid, brittle, soft, frozen or soaked are
//! outcomes of those numbers and of what each column remembers. Every change moves whole
//! units, so mass and heat are exact. Ground sleeps for as long as the motion law would leave it still.
//! See `docs/current/01-matter-engine.md`.

pub mod contact;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

pub const LAYERS: usize = 6;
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

/// The numbers that make a material what it is. `a` and `b` mean: sand, the bed
/// shear that lifts it (Pa) and its settling speed (m/s); lava, how fast it
/// stiffens (per C) and how well its crust radiates. `seep` is how fast water soaks through, m/s.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Material { pub rho: f32, pub mu: f32, pub yield_pa: f32, pub eta: f32, pub manning: f32, pub seep: f32, pub a: f32, pub b: f32,
    /// Strength of whole bonds (Pa), the slip that breaks them (m; small is brittle), and how fast rest rebuilds them (1/s).
    pub bond_pa: f32, pub snap: f32, pub heal: f32,
    /// Strength when cement fills every gap, Pa.
    pub cement_pa: f32 }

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
}

impl Params {
    pub fn new(w: u32, h: u32, dx: f32) -> Self {
        let m = |rho, mu, yield_pa, eta, manning, a, b| Material { rho, mu, yield_pa, eta, manning, seep: 0.0, a, b, bond_pa: 0.0, snap: 0.05, heal: 0.0, cement_pa: 0.0 };
        let mut p = Params {
            size: [w, h], dx, dt: 1.0 / 120.0, g: 9.81, air_c: 10.0, sun_w: 0.0, erode: 1e-5,
            rock_pa: [1e7, 3e5, 5e4, 4.6e3],
            mats: [
                m(1800.0, 0.7, 0.0, 0.0, 0.0, 0.0, 0.0),
                m(1600.0, 0.6, 0.0, 0.0, 0.0, 0.8, 0.1),
                m(1800.0, 0.0, 200.0, 50.0, 0.0, 0.0, 0.0),
                m(2700.0, 0.0, 20.0, 100.0, 0.0, 0.046, 0.6),
                m(1000.0, 0.0, 0.0, 0.0, 0.03, 0.0, 0.0),
                m(300.0, 0.45, 50.0, 0.0, 0.0, 0.0, 0.0),
            ],
            rest: [60, 1000, 100, 0],
            wet: [2500.0, 0.36, 0.5, 1e-3],
            dissolve: [0.0; 4],
        };
        (p.mats[RUBBLE].seep, p.mats[SAND].seep) = (1e-2, 1e-3);
        (p.mats[MUD].bond_pa, p.mats[MUD].snap, p.mats[MUD].heal) = (400.0, 0.2, 2e-3);
        (p.mats[SNOW].bond_pa, p.mats[SNOW].snap, p.mats[SNOW].heal) = (1000.0, 0.01, 1e-4);
        p.mats[WATER].bond_pa = 1e5;
        (p.mats[RUBBLE].cement_pa, p.mats[SAND].cement_pa) = (5e6, 5e6);
        p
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
    pub _pad: [f32; 3],
}
impl Thing {
    pub fn new(at: [f32; 2], z: f64, size: [f32; 2], mass: f32) -> Self { Thing { at, z: units(z), mass, grip: 0.8, half: size.map(|s| s / 2.0), ..Default::default() } }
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
    /// Column-steps spent close to the largest number that fits: 1600 m above the floor, or 390 m of fresh lava. Should be 0.
    pub strained: i64 }

/// Where lava turns to rock, C.
pub const SOLID_C: f64 = 1000.0;
fn lava_heat(p: &Params, h: i32, c: f64) -> f64 { (c - SOLID_C) * p.mats[LAVA].rho as f64 * 1200.0 * metres(h) / 100.0 }

pub struct Edits { bind: wgpu::BindGroup, len: u32 }

pub struct Gpu { pub device: wgpu::Device, pub queue: wgpu::Queue, pub name: String }

impl Gpu {
    pub fn new() -> Self {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).expect("no GPU");
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: adapter.limits(), required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY, ..Default::default() }, None)).expect("no device");
        let info = adapter.get_info();
        Gpu { device, queue, name: format!("{} ({:?})", info.name, info.backend) }
    }

    pub fn wait(&self) { self.device.poll(wgpu::Maintain::Wait); }

    /// Copies a whole buffer back from the GPU.
    pub fn read<T: Pod>(&self, from: &wgpu::Buffer) -> Vec<T> {
        let to = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None, size: from.size(), usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_buffer_to_buffer(from, 0, &to, 0, from.size());
        self.queue.submit([e.finish()]);
        to.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("readback"));
        self.wait();
        let out = bytemuck::pod_collect_to_vec(&to.slice(..).get_mapped_range());
        out
    }
}

const AWAKE: [&str; 5] = ["drive", "friction", "afford", "settle", "commit"];

pub struct World {
    pub params: Params,
    layout: wgpu::BindGroupLayout,
    pipes: std::collections::HashMap<&'static str, wgpu::ComputePipeline>,
    bind: wgpu::BindGroup,
    aim: wgpu::BindGroup,
    aimed: wgpu::Buffer,
    uniform: wgpu::Buffer,
    /// stock, held, vel, star, moved, share, tiles, awake, ledger, stance, freight, things
    buffers: Vec<wgpu::Buffer>,
    things: u32,
}

/// Temperature of lava `h` deep that holds `hot`, C.
pub fn lava_c(p: &Params, h: i32, hot: i32) -> f64 { SOLID_C + hot as f64 * 100.0 / (p.mats[LAVA].rho as f64 * 1200.0 * metres(h.max(1))) }

impl World {
    /// Lava in `columns` starts at 1150 C, everything else cold.
    pub fn new(gpu: &Gpu, params: Params, columns: &[Column]) -> Self {
        Self::raised(gpu, params, &vec![0; columns.len() / (SIDE * SIDE) as usize], columns)
    }

    /// The same, on land of any height. Each tile has a floor, in whole metres, and the rock in its columns is
    /// measured from there. Give floors well below the rock: nothing can be dug deeper.
    pub fn raised(gpu: &Gpu, params: Params, floors: &[i32], columns: &[Column]) -> Self {
        let d = &gpu.device;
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
        let entries: Vec<_> = (0..14).map(|i| slot(i, match i { 0 => wgpu::BufferBindingType::Uniform, i => store(i == 10) })).collect();
        let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &entries });
        let aim_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[slot(0, store(false))] });
        let lay = |groups: &[&wgpu::BindGroupLayout]| d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: groups, push_constant_ranges: &[] });
        let (plain, aiming) = (lay(&[&layout]), lay(&[&layout, &aim_layout]));
        let module = d.create_shader_module(wgpu::include_wgsl!("matter.wgsl"));
        let pipes = AWAKE.iter().chain(&["reset", "gather", "age", "aim", "warm", "seep", "doze", "edit", "press"]).map(|&name| (name, d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(name), layout: Some(if name == "aim" { &aiming } else { &plain }), module: &module, entry_point: Some(name), compilation_options: Default::default(), cache: None }))).collect();
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST;
        let empty = |bytes: usize| d.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes as u64, usage, mapped_at_creation: false });
        let filled = |bytes: &[u8], usage| d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage });
        let hot: Vec<[i32; 9]> = columns.iter().map(|c| [lava_heat(&params, c.h[LAVA], 1150.0) as i32, 0, 0, 0, 0, 0, 0, 0, 0]).collect();
        // Each tile starts awake, with a note of the layers and goods in it.
        let mut notes = vec![0; tiles];
        for (i, (c, q)) in columns.iter().zip(&hot).enumerate() { for (b, &x) in c.h.iter().chain(q).enumerate() { notes[i / wide / 256 * wide + i / 16 % wide] |= ((x != 0) as i32) << b; } }
        let asleep: Vec<[i32; 8]> = floors.iter().zip(&notes).map(|(&f, &b)| [0, 0, f, 0, b, 0, 0, 0]).collect();
        let buffers = vec![filled(bytemuck::cast_slice(&planes(params.size[0], 8, bytemuck::cast_slice(columns), true)), usage), filled(bytemuck::cast_slice(&planes(params.size[0], 9, bytemuck::cast_slice(&hot), true)), usage), empty(n * 48), empty(n * 48),
            empty(n * 48), empty(n * 32), filled(bytemuck::cast_slice(&asleep), usage), empty(8 + tiles * 4), empty(168), empty(n * 8), empty(n * 56), empty(Self::MOST_THINGS * 80)];
        let uniform = filled(bytemuck::bytes_of(&params), wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        let aimed = empty_indirect(d);
        let aim = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &aim_layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: aimed.as_entire_binding() }] });
        let none = filled(&[0; 64], usage);
        let bind = bind_all(d, &layout, &uniform, &buffers, &none);
        World { params, layout, pipes, bind, aim, aimed, uniform, buffers, things: 0 }
    }

    /// GPU memory per column, bytes, and how much of it is needed while at rest.
    pub const BYTES: (usize, usize) = (32 + 36 + 48 + 48 + 104 + 32 + 8, 32 + 36 + 8);

    pub const MOST_THINGS: usize = 256;
    /// Puts solid things in the world, in place of any already there. They must not overlap: things do not feel each other yet.
    pub fn place(&mut self, gpu: &Gpu, list: &[Thing]) {
        assert!(list.len() <= Self::MOST_THINGS, "at most {} things", Self::MOST_THINGS);
        assert!(list.iter().all(|t| t.mass > 0.0 && t.half.iter().all(|&h| h > 0.0 && 2.0 * h <= 13.0 * self.params.dx)), "a thing needs weight, and may be at most 13 cells wide");
        // Each new thing also lifts the weight its slot last put down. A slot left over lifts it and stays empty.
        let old: Vec<Thing> = if self.things == 0 { vec![] } else { gpu.read(&self.buffers[11]) };
        self.things = self.things.max(list.len() as u32);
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

    pub fn edits(&self, gpu: &Gpu, list: &[Edit]) -> Edits {
        let mut seen: Vec<u32> = list.iter().map(|e| e.cell).collect();
        seen.sort_unstable();
        assert!(!list.is_empty() && seen.windows(2).all(|w| w[0] != w[1]) && seen[seen.len() - 1] < self.params.size[0] * self.params.size[1], "an edit list needs distinct columns inside the world");
        assert!(list.iter().all(|e| lava_heat(&self.params, e.h[LAVA], e.hot_c as f64) < 1.9e9), "lava this deep holds more heat than a column can count");
        let b = gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(list), usage: wgpu::BufferUsages::STORAGE });
        Edits { bind: bind_all(&gpu.device, &self.layout, &self.uniform, &self.buffers, &b), len: list.len() as u32 }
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
        pass.set_pipeline(&self.pipes["edit"]);
        pass.set_bind_group(0, &l.bind, &[]);
        pass.dispatch_workgroups(l.len.div_ceil(64), 1, 1);
    }

    /// Every dispatch of one step, in order. `None` means as many groups as there are tiles awake.
    fn passes(&self) -> Vec<(&'static str, Option<[u32; 2]>)> {
        let [x, y] = self.params.size.map(|s| s / SIDE);
        let (all, blocks) = ((x * y).div_ceil(256), [x.div_ceil(8), y.div_ceil(8)]);
        let every = Some([all.min(255), all.div_ceil(255)]);
        let mut list = vec![("reset", Some([1, 1])), ("gather", every), ("age", every), ("aim", Some([1, 1]))];
        if self.things > 0 { list.push(("press", Some([self.things, 1]))); }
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

    fn records<T: Pod>(&self, gpu: &Gpu, buffer: usize) -> Vec<T> {
        bytemuck::allocation::pod_collect_to_vec(&planes(self.params.size[0], std::mem::size_of::<T>() / 4, &gpu.read::<i32>(&self.buffers[buffer]), false))
    }
    pub fn columns(&self, gpu: &Gpu) -> Vec<Column> { let mut c: Vec<Column> = self.records(gpu, 0); for c in &mut c { c.kind &= 3; } c }
    /// What each column holds besides its layers. Index with `HOT` to `BOND`.
    pub fn held(&self, gpu: &Gpu) -> Vec<[i32; 9]> { self.records(gpu, 1) }
    /// Face speeds, m/s: `[right, lower][layer]`.
    pub fn speeds(&self, gpu: &Gpu) -> Vec<[[f32; LAYERS]; 2]> { self.records(gpu, 2) }
    /// Change the weather or any material number while running.
    pub fn set(&mut self, gpu: &Gpu, params: Params) {
        assert_eq!(self.params.size, params.size, "the world cannot change size");
        self.params = params;
        gpu.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&params));
    }
    /// Tiles that ran in the last step.
    pub fn awake(&self, gpu: &Gpu) -> u32 { gpu.read::<u32>(&self.buffers[7])[1] }

    pub fn ledger(&self, gpu: &Gpu) -> Ledger {
        let v: Vec<i64> = gpu.read(&self.buffers[8]);
        Ledger { added: v[0..7].try_into().unwrap(), taken: v[7..14].try_into().unwrap(), steam: v[14], heat_in: v[15], heat_out: v[16], melted: v[17], frozen: v[18], cracked: v[19], strained: v[20] }
    }

    /// Mass on hand less mass booked in, in micrograms-per-m2 steps (kg/m3 x micrometres). Never changes.
    pub fn mass(&self, gpu: &Gpu) -> i128 {
        let (c, q, l) = (self.columns(gpu), self.held(gpu), self.ledger(gpu));
        let rho = |k: usize| self.params.mats[k].rho as i128;
        let mut m = 100 * l.steam as i128 * rho(WATER) - (l.added[6] - l.taken[6]) as i128 * rho(LAVA);
        for k in 0..LAYERS { m -= (l.added[k] - l.taken[k]) as i128 * rho(k); }
        for (c, q) in c.iter().zip(&q) {
            m += (c.rock as i128 + (q[SALT] + q[BRINE] + q[CEMENT]) as i128) * rho(LAVA) + q[SILT] as i128 * rho(SAND) + q[SOAK] as i128 * rho(WATER);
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

/// Records of `words` numbers, one for each column, laid out as the GPU keeps them: every number on a plane of its own,
/// 256 columns to a tile. Or back again.
fn planes(wide: u32, words: usize, from: &[i32], to_gpu: bool) -> Vec<i32> {
    let (wide, side) = (wide as usize, SIDE as usize); let mut out = vec![0; from.len()];
    for i in 0..from.len() / words {
        let (x, y) = (i % wide, i / wide); let first = (y / side * (wide / side) + x / side) * 256 * words + y % side * side + x % side;
        for j in 0..words { let (a, b) = (i * words + j, first + j * 256); if to_gpu { out[b] = from[a]; } else { out[a] = from[b]; } }
    }
    out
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

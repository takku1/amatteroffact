//! play3d: walk a real engine `Thing` on a live matter `World`, drawn in 3D.
//! Movement, sinking, floating and heat all come from the engine's own laws:
//! the walker is a `Thing` with a height, so it takes up room in water, mud and
//! lava. It only says how fast its feet or strokes try to go (`stride`); what
//! grip that gets is the matter's answer. There is no swimming mode.

use matter::*;
use std::collections::HashSet;
use std::sync::Arc;
use wgpu::util::DeviceExt;

mod bodyquery;
use bodyquery::query_body;
use winit::event::{ElementState, Event, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};

const N: u32 = 128; // columns per side (multiple of 16); world is N*DX metres
const DX: f64 = 0.25;
const STEP: f32 = 1.0 / 120.0; // engine dt, s
const MOST_STEPS: u32 = 8; // per frame; under 15 frames a second time runs slow instead of piling up
/// A person: 80 kg, 1.8 m, a little lighter than the water they displace.
const BODY: [f32; 2] = [0.2124, 0.2124];
const BODY_KG: f32 = 80.0;
const EYES: f32 = 1.65;
const SPAWN: [f32; 2] = [10.0, 22.0];
const LAKE: [f32; 2] = [25.0, 11.0];
/// What arms and legs can push up or down with in water, N, times the part of the body that is in it.
const STROKE_N: f32 = 200.0;
/// What legs can push the ground with, N, while it bears them.
const LEGS_N: f32 = 1800.0;

/// Dead-flat 2 m deep water over flat rock for bench worlds. Surface at
/// 2.0 m. Shared by the float/drag/seiche suites.
#[cfg(test)]
fn deep_pool(wx: u32, hx: u32) -> (Params, Vec<Column>, Vec<i32>) {
    let p = Params::new(wx, hx, DX as f32);
    let cols = (0..wx * hx)
        .map(|_| {
            let mut h = [0; LAYERS];
            h[WATER] = units(2.0);
            Column { rock: units(0.0), h, kind: 0 }
        })
        .collect();
    let tiles = (wx / SIDE) as usize * (hx / SIDE) as usize;
    (p, cols, vec![0; tiles])
}

/// Island in the spirit of `matter island`: hill, sand ring, mudflat, snow
/// cap, lake, lava vent. Returns params, columns, floors, spawn top, vent cells.
fn build_world() -> (Params, Vec<Column>, Vec<i32>, f64, Vec<u32>) {
    let p = Params::new(N, N, DX as f32);
    let cols: Vec<Column> = (0..N * N)
        .map(|i| {
            let (x, y) = ((i % N) as f64 * DX - 16.0, (i / N) as f64 * DX - 16.0);
            let r = x.hypot(y);
            let mut rock = 4.5 + 5.0 * (-((r / 7.0) * (r / 7.0))).exp()
                + 0.25 * (x * 2.8).sin() * (y * 2.4).cos();
            rock -= (-(((x - 9.0) / 4.0).powi(2) + ((y + 4.0) / 3.0).powi(2))).exp() * 4.4;
            rock = rock.max(0.0); // the engine refuses negative rock: depth becomes water instead
            let mut h = [0.0; LAYERS];
            if r > 3.0 && r < 12.0 {
                h[SAND] = 0.8;
            }
            if x > -14.0 && x < -7.0 && y > -12.0 && y < -5.0 {
                h[MUD] = 0.5;
            }
            if r < 4.5 && r > 1.5 {
                h[SNOW] = 0.6;
            }
            let dv = ((x - 3.0).hypot(y - 9.0) - 2.0).max(0.0);
            if dv < 1.5 {
                h[LAVA] = 0.5 * (1.0 - dv / 1.5) + 0.1;
            }
            let top = rock + h[SAND] + h[MUD] + h[SNOW];
            h[WATER] = (5.0 - top).max(0.0);
            Column { rock: units(rock), h: h.map(units), kind: 0 }
        })
        .collect();
    // Flat sandy drill pad at spawn so plain walking works from the first step.
    let mut cols = cols;
    let sh = {
        let (sx, sy) = ((SPAWN[0] / DX as f32) as u32, (SPAWN[1] / DX as f32) as u32);
        cols[(sy * N + sx) as usize].rock
    };
    for y in 0..N {
        for x in 0..N {
            let d = ((x as f64 * DX - SPAWN[0] as f64).hypot(y as f64 * DX - SPAWN[1] as f64)) as f32;
            if d < 6.0 {
                let i = (y * N + x) as usize;
                // Blend back to the natural ground so the pad has no cliff edge:
                // a hard step stops a crate dead (open problem 06, walls that are not walls).
                let k = ((d - 2.5) / 3.5).clamp(0.0, 1.0);
                cols[i].rock = (sh as f64 * (1.0 - k as f64) + cols[i].rock as f64 * k as f64) as i32;
                if cols[i].h[SAND] > 0 {
                    cols[i].h[SAND] =
                        (units(0.3) as f64 * (1.0 - k as f64) + cols[i].h[SAND] as f64 * k as f64) as i32;
                }
                if d < 2.5 {
                    cols[i].h = [0, units(0.3), 0, 0, 0, 0];
                }
            }
        }
    }
    let (sx, sy) = (SPAWN[0] as f64, SPAWN[1] as f64);
    let si = (sy / DX) as u32 * N + (sx / DX) as u32;
    let top = metres(cols[si as usize].rock + cols[si as usize].h.iter().sum::<i32>());
    let vent: Vec<u32> = (0..N * N)
        .filter(|i| {
            let (x, y) = ((i % N) as f64 * DX - 16.0, (i / N) as f64 * DX - 16.0);
            (x - 3.0).hypot(y - 9.0) < 1.0
        })
        .collect();
    let tiles = (N / SIDE) as usize * (N / SIDE) as usize;
    (p, cols, vec![0; tiles], top, vent)
}

fn player_thing(top: f64) -> Thing {
    Thing::new(SPAWN, top, BODY, BODY_KG).tall(bodyquery::BODY_H as f32)
}

/// Heights (m) of the ground and of the water on it, in the nearest column to a world-xz point.
fn ground_and_water(cols: &[Column], x: f32, z: f32) -> (f32, f32) {
    let cx = (x / DX as f32).floor().clamp(0.0, (N - 1) as f32) as usize;
    let cz = (z / DX as f32).floor().clamp(0.0, (N - 1) as f32) as usize;
    let c = &cols[cz * N as usize + cx];
    let all = c.rock + c.h.iter().sum::<i32>();
    (metres(all - c.h[WATER]) as f32, metres(all) as f32)
}

/// The columns as one sees them. The engine keeps the water that a body pushes aside as a load on the columns under it, so they
/// read too low by the room it takes. What one sees there is body, with the level of the water round it.
fn seen(cols: &[Column], at: [f32; 2]) -> Vec<Column> {
    let mut v = cols.to_vec();
    let cell = |x: f32| ((x / DX as f32).floor() as i32).clamp(0, N as i32 - 1);
    let (x0, x1, y0, y1) = (cell(at[0] - BODY[0] / 2.0), cell(at[0] + BODY[0] / 2.0), cell(at[1] - BODY[1] / 2.0), cell(at[1] + BODY[1] / 2.0));
    let (mut sum, mut n) = (0i64, 0i64);
    let all = |c: &Column| c.rock + c.h.iter().sum::<i32>();
    for y in (y0 - 1).max(0)..=(y1 + 1).min(N as i32 - 1) {
        for x in (x0 - 1).max(0)..=(x1 + 1).min(N as i32 - 1) {
            let c = &cols[(y * N as i32 + x) as usize];
            if !(x0..=x1).contains(&x) || !(y0..=y1).contains(&y) { if c.h[WATER] > units(0.01) { sum += all(c) as i64; n += 1; } }
        }
    }
    if n > 0 {
        for y in y0..=y1 { for x in x0..=x1 {
            let c = &mut v[(y * N as i32 + x) as usize];
            if c.h[WATER] > 0 { c.h[WATER] += ((sum / n) as i32 - all(c)).max(0); }
        } }
    }
    v
}

/// Dig a scoop off the top loose layer in a 3x3 around `pat`, by real edit
/// list (the engine-sanctioned way to lift matter out). Books every unit.
fn do_dig(gpu: &Gpu, world: &mut World, cols: &[Column], pat: [f32; 2], carry: &mut f64, taken: &mut f64) {
    let (cx, cy) = ((pat[0] / DX as f32) as i32, (pat[1] / DX as f32) as i32);
    let mut list = vec![];
    let mut got = 0.0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (x, y) = (cx + dx, cy + dy);
            if x < 0 || y < 0 || x >= N as i32 || y >= N as i32 {
                continue;
            }
            let i = (y as u32 * N + x as u32) as usize;
            let mut e = Edit::new(i as u32);
            // Top loose layer first: snow, mud, sand. Never rock, water, lava.
            let mut t = 0;
            for k in [SNOW, MUD, SAND] {
                if cols[i].h[k] > 0 {
                    t = cols[i].h[k].min(units(0.05));
                    e.h[k] = -t;
                    break;
                }
            }
            if t > 0 {
                got += metres(t);
                list.push(e);
            }
        }
    }
    if list.is_empty() {
        println!("nothing loose to dig here");
        return;
    }
    let ed = world.edits(gpu, &list);
    world.run(gpu, &[&ed], &[], 1);
    *carry += got;
    *taken += got;
    println!("dug {got:.2} m of ground (carrying {carry:.2})");
}

/// Drop everything carried, spread as loose sand over the 3x3 around `pat`.
fn do_drop(gpu: &Gpu, world: &mut World, pat: [f32; 2], carry: &mut f64, added: &mut f64) {
    if *carry <= 0.0 {
        println!("hands empty");
        return;
    }
    let (cx, cy) = ((pat[0] / DX as f32) as i32, (pat[1] / DX as f32) as i32);
    let mut list = vec![];
    let mut put = 0.0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (x, y) = (cx + dx, cy + dy);
            if x < 0 || y < 0 || x >= N as i32 || y >= N as i32 {
                continue;
            }
            let share = units(*carry / 9.0).max(1);
            list.push(Edit { cell: (y as u32 * N + x as u32), h: [0, share, 0, 0, 0, 0], ..Edit::new(0) });
            put += metres(share);
        }
    }
    let ed = world.edits(gpu, &list);
    world.run(gpu, &[&ed], &[], 1);
    *carry = 0.0;
    *added += put;
    println!("dropped {put:.2} m of sand");
}

/// Print the full column stack under the player: the underground, in metres.
fn print_strata(cols: &[Column], pat: [f32; 2]) {
    let cx = (pat[0] / DX as f32).floor().clamp(0.0, (N - 1) as f32) as usize;
    let cz = (pat[1] / DX as f32).floor().clamp(0.0, (N - 1) as f32) as usize;
    let c = &cols[cz * N as usize + cx];
    let names = ["rubble", "sand", "mud", "lava", "water", "snow"];
    let mut s = format!("column ({cx},{cz}) rock {:.2} m", metres(c.rock));
    for k in 0..LAYERS {
        if c.h[k] > 0 {
            s += &format!(" | {} {:.2}", names[k], metres(c.h[k]));
        }
    }
    println!("{s}");
}

/// Headless check: build the world, shove the crate, report where it ends up.
fn smoke() {
    let gpu = Gpu::new();
    println!("gpu: {}", gpu.name);
    let (p, cols, floors, top, vent) = build_world();
    let mut w = World::raised(&gpu, p, &floors, &cols);
    let m0 = w.mass(&gpu);
    w.place(&gpu, &[player_thing(top)]);
    let feed: Vec<Edit> = vent.iter().map(|&c| Edit::new(c).with(LAVA, 0.0005)).collect();
    let vent_edits = w.edits(&gpu, &feed);
    let t0 = std::time::Instant::now();
    w.place(&gpu, &[Thing { stride: [1.4, 0.0], ..player_thing(top) }]);
    w.run(&gpu, &[], &[&vent_edits], 240);
    let step_ms = t0.elapsed().as_secs_f64() * 1e3 / 240.0;
    let t = w.things(&gpu)[0];
    println!(
        "walker after 2 s at 1.4 m/s: at ({:.1}, {:.1}), height {:.2} m, speed {:.2} m/s",
        t.at[0], t.at[1], t.height(), t.speed[0].hypot(t.speed[1])
    );
    let t1 = std::time::Instant::now();
    let _ = w.columns(&gpu);
    println!("step: {step_ms:.3} ms; one columns() readback: {:.3} ms", t1.elapsed().as_secs_f64() * 1e3);
    println!("mass conserved: {} (started {})", w.mass(&gpu), m0);
    // Dig and drop through the same edit-list path as the E/Q keys.
    let (mut carry, mut taken, mut added) = (0.0, 0.0, 0.0);
    let here = { let t = w.things(&gpu)[0]; t.at };
    let cols_now = w.columns(&gpu);
    do_dig(&gpu, &mut w, &cols_now, here, &mut carry, &mut taken);
    do_drop(&gpu, &mut w, here, &mut carry, &mut added);
    let l = w.ledger(&gpu);
    println!("ledger: took {taken:.3} m by edits, put back {added:.3} m, hands hold {carry:.3}");
    // `added` also counts the lava vent feed running every step; `refused` is the one that must stay 0.
    println!("engine ledger refused {} edit-columns", l.refused);
    println!("mass still conserved: {} (started {})", w.mass(&gpu), m0);
    println!("tiles awake: {}", w.awake(&gpu));
    // The same strides in the lake: float, dive, swim, come up.
    w.place(&gpu, &[Thing { at: LAKE, z: units(3.4), ..player_thing(top) }]);
    for (what, stride, up) in [("float", 0.0, 0.0), ("dive", 0.0, -STROKE_N), ("swim down there", 1.4, -STROKE_N), ("come up", 1.4, STROKE_N), ("rest", 0.0, 0.0)] {
        let t = w.things(&gpu)[0];
        w.place(&gpu, &[Thing { stride: [0.0, stride], push: [0.0, 0.0, up], ..t }]);
        w.run(&gpu, &[], &[&vent_edits], 300);
        let t = w.things(&gpu)[0];
        let c = seen(&w.columns(&gpu), t.at);
        let (ground, water) = ground_and_water(&c, t.at[0], t.at[1]);
        println!("{what:16} eyes {:+.2} m from the surface, feet {:.2} m over the bed, at ({:.1}, {:.1})", t.height() as f32 + EYES - water, t.height() as f32 - ground, t.at[0], t.at[1]);
    }
}

/// Pictures without a window, in `screenshot/`: the lake from above, a swimmer from the side, up and along from under water.
fn shots() {
    use wgpu::util::DeviceExt;
    const W: u32 = 960;
    const H: u32 = 600;
    let gpu = Gpu::new();
    let (p, cols, floors, top, _) = build_world();
    let mut world = World::raised(&gpu, p, &floors, &cols);
    world.place(&gpu, &[Thing { at: LAKE, z: units(3.3), ..player_thing(top) }]);
    world.run(&gpu, &[], &[], 600);
    let t = world.things(&gpu)[0];
    let cols = seen(&world.columns(&gpu), t.at);
    let (d, q) = (&gpu.device, &gpu.queue);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (layout, solid, water) = pipes(d, format);
    let buffer = |b: &[u8], usage| d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: b, usage });
    let (cv, ci) = cube_verts();
    let ti = terrain_indices();
    let (vertex, index) = (wgpu::BufferUsages::VERTEX, wgpu::BufferUsages::INDEX);
    let ground = (buffer(bytemuck::cast_slice(&terrain_verts(&cols)), vertex), buffer(bytemuck::cast_slice(&ti), index), ti.len() as u32);
    let sea = buffer(bytemuck::cast_slice(&water_verts(&cols)), vertex);
    let man = (buffer(bytemuck::cast_slice(&cv), vertex), buffer(bytemuck::cast_slice(&ci), index), ci.len() as u32);
    let (x, h, y) = (t.at[0], t.height() as f32, t.at[1]);
    let size = wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 };
    std::fs::create_dir_all("screenshot").unwrap();
    for (name, eye, look) in [("above", [x + 7.0, h + 7.0, y + 6.0], [x, h + 1.0, y]), ("surface", [x + 2.5, h + 2.3, y + 2.0], [x, h + 1.5, y]), ("under", [x + 2.5, h + 0.2, y + 1.5], [x, h + 1.0, y]), ("up", [x + 1.0, h - 0.2, y + 1.0], [x - 0.6, h + 1.9, y - 0.4])] {
        let (land, level) = ground_and_water(&cols, eye[0], eye[2]);
        let under = if eye[1] < level { 1.0 } else { 0.0 };
        println!("{name}: eye at {:.2} m, ground {land:.2}, water {level:.2}", eye[1]);
        let vp = mat_mul(&perspective(1.0, W as f32 / H as f32, 0.05, 200.0), &look_at(eye, look, [0.0, 1.0, 0.0]));
        let model = mat_mul(&translation([x, h, y]), &scale_yaw([1.5, bodyquery::BODY_H as f32 / 0.88, 1.5], 0.8));
        let make = |format, usage| d.create_texture(&wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[] });
        let picture = make(format, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        let depth = make(wgpu::TextureFormat::Depth24Plus, wgpu::TextureUsages::RENDER_ATTACHMENT);
        let (pv, dv) = (picture.create_view(&Default::default()), depth.create_view(&Default::default()));
        let binds: Vec<_> = [vp, mat_mul(&vp, &model)].iter().map(|m| {
            let mut u = m.to_vec();
            u.extend([eye[0], eye[1], eye[2], under]);
            let b = buffer(bytemuck::cast_slice(&u), wgpu::BufferUsages::UNIFORM);
            d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: b.as_entire_binding() }] })
        }).collect();
        let row = (W * 4).next_multiple_of(256);
        let out = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * H) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = d.create_command_encoder(&Default::default());
        {
            let clear = if under > 0.5 { wgpu::Color { r: 0.03, g: 0.17, b: 0.24, a: 1.0 } } else { wgpu::Color { r: 0.02, g: 0.03, b: 0.05, a: 1.0 } };
            let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &pv, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &dv, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
                timestamp_writes: None, occlusion_query_set: None,
            });
            for (pipe, bind, v, i, n) in [(&solid, &binds[0], &ground.0, &ground.1, ground.2), (&solid, &binds[1], &man.0, &man.1, man.2), (&water, &binds[0], &sea, &ground.1, ground.2)] {
                pass.set_pipeline(pipe);
                pass.set_bind_group(0, bind, &[]);
                pass.set_vertex_buffer(0, v.slice(..));
                pass.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..n, 0, 0..1);
            }
        }
        e.copy_texture_to_buffer(picture.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &out, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, size);
        q.submit([e.finish()]);
        out.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
        d.poll(wgpu::Maintain::Wait);
        let data = out.slice(..).get_mapped_range();
        let px: Vec<u8> = data.chunks(row as usize).flat_map(|r| r[..W as usize * 4].to_vec()).collect();
        image::RgbaImage::from_raw(W, H, px).unwrap().save(format!("screenshot/{name}.png")).unwrap();
    }
}

struct View {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    depth: wgpu::TextureView,
    pipeline: wgpu::RenderPipeline,
    water_pipe: wgpu::RenderPipeline,
    water_v: wgpu::Buffer,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
    terrain_v: wgpu::Buffer,
    terrain_i: wgpu::Buffer,
    terrain_n: u32,
    cube_v: wgpu::Buffer,
    cube_i: wgpu::Buffer,
    cube_n: u32,
    slice_v: wgpu::Buffer,
    slice_i: wgpu::Buffer,
}

/// One axis-aligned box appended to a mesh (y-up). Winding is free: no culling.
fn push_box(v: &mut Vec<Vert>, idx: &mut Vec<u32>, x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32, col: [f32; 3]) {
    let c = [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]];
    let faces: [([usize; 4], [f32; 3]); 6] = [
        ([0, 1, 5, 4], [0.0, -1.0, 0.0]), ([3, 7, 6, 2], [0.0, 1.0, 0.0]),
        ([0, 4, 7, 3], [-1.0, 0.0, 0.0]), ([1, 2, 6, 5], [1.0, 0.0, 0.0]),
        ([0, 3, 2, 1], [0.0, 0.0, -1.0]), ([4, 5, 6, 7], [0.0, 0.0, 1.0]),
    ];
    for (q, n) in faces {
        let b = v.len() as u32;
        for &ci in &q {
            v.push(Vert { pos: c[ci], nrm: n, col });
        }
        idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
}

/// Layer-cake slice of one column row: rock + every live layer as boxes.
/// This is the underground the heightfield cannot show. Capacity: 7 boxes
/// per column (rock + six layers).
const SLICE_MAX_BOXES: usize = N as usize * 7;

fn slice_verts(cols: &[Column], row: usize) -> (Vec<Vert>, Vec<u32>) {
    let w = N as usize;
    let layer_col = |k: usize| match k {
        RUBBLE => [0.53, 0.47, 0.43], SAND => [0.87, 0.77, 0.53], MUD => [0.38, 0.27, 0.18],
        LAVA => [0.9, 0.35, 0.1], WATER => [0.16, 0.41, 0.65], _ => [0.96, 0.97, 1.0],
    };
    let mut v = Vec::with_capacity(SLICE_MAX_BOXES * 24);
    let mut idx = Vec::with_capacity(SLICE_MAX_BOXES * 36);
    for x in 0..w {
        let c = &cols[row * w + x];
        let (x0, x1) = (x as f32 * DX as f32, (x + 1) as f32 * DX as f32);
        let (z0, z1) = (row as f32 * DX as f32, (row + 1) as f32 * DX as f32);
        let mut y = 0.0;
        let rh = metres(c.rock) as f32;
        if rh > 0.001 {
            push_box(&mut v, &mut idx, x0, x1, 0.0, rh, z0, z1, [0.37, 0.36, 0.37]);
            y = rh;
        }
        for k in 0..LAYERS {
            let d = metres(c.h[k]) as f32;
            if d > 0.0005 {
                push_box(&mut v, &mut idx, x0, x1, y, y + d, z0, z1, layer_col(k));
                y += d;
            }
        }
    }
    (v, idx)
}

fn depth_view(device: &wgpu::Device, w: u32, h: u32) -> wgpu::TextureView {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("depth"), size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[],
    }).create_view(&Default::default())
}

/// How ground and water are drawn: the same on the screen and in the shots.
fn pipes(device: &wgpu::Device, format: wgpu::TextureFormat) -> (wgpu::BindGroupLayout, wgpu::RenderPipeline, wgpu::RenderPipeline) {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("play3d"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("vp layout"), entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: Some(80.try_into().unwrap()) },
            count: None,
        }],
    });
    let pipe_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("pipe layout"), bind_group_layouts: &[&layout], push_constant_ranges: &[] });
    let vlayout = wgpu::VertexBufferLayout {
        array_stride: 36, step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 12, shader_location: 1 },
            wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 24, shader_location: 2 },
        ],
    };
    let pipe = |fs: &str, solid: bool| device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("play3d"), layout: Some(&pipe_layout),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), buffers: &[vlayout.clone()], compilation_options: Default::default() },
        primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth24Plus, depth_write_enabled: solid,
            depth_compare: wgpu::CompareFunction::Less,
            stencil: wgpu::StencilState {
                front: wgpu::StencilFaceState::IGNORE,
                back: wgpu::StencilFaceState::IGNORE,
                read_mask: 0,
                write_mask: 0,
            },
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module, entry_point: Some(fs), compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format: format, blend: Some(if solid { wgpu::BlendState::REPLACE } else { wgpu::BlendState::ALPHA_BLENDING }), write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview: None, cache: None,
    });
    let (solid, water) = (pipe("fs", true), pipe("water", false));
    (layout, solid, water)
}

impl View {
    fn new(window: Arc<winit::window::Window>) -> Self {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let surface = instance.create_surface(window).expect("no surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface), force_fallback_adapter: false,
        })).expect("no adapter");
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default(), None)).expect("no device");
        let caps = surface.get_capabilities(&adapter);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT, format: caps.formats[0],
            width: size.width.max(1), height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync, alpha_mode: caps.alpha_modes[0],
            view_formats: vec![], desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        let depth = depth_view(&device, config.width, config.height);
        let (layout, pipeline, water_pipe) = pipes(&device, config.format);
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("vp"), size: 80, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vp bind"), layout: &layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        let usage = wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST;
        let terrain_idx = terrain_indices();
        let terrain_v = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("terrain"), size: ((N + 1) * (N + 1) * 36) as u64, usage, mapped_at_creation: false,
        });
        let water_v = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("water"), size: ((N + 1) * (N + 1) * 36) as u64, usage, mapped_at_creation: false,
        });
        let terrain_i = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("terrain idx"), contents: bytemuck::cast_slice(&terrain_idx), usage: wgpu::BufferUsages::INDEX,
        });
        let (cv, ci) = cube_verts();
        let cube_v = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("cube"), contents: bytemuck::cast_slice(&cv), usage,
        });
        let cube_i = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("cube idx"), contents: bytemuck::cast_slice(&ci), usage: wgpu::BufferUsages::INDEX,
        });
        let slice_v = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("slice"), size: (SLICE_MAX_BOXES * 24 * 36) as u64, usage, mapped_at_creation: false,
        });
        let slice_i = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("slice idx"), size: (SLICE_MAX_BOXES * 36 * 4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
        });
        View {
            device, queue, surface, config, depth, pipeline, water_pipe, water_v, uniform, bind,
            terrain_v, terrain_i, terrain_n: terrain_idx.len() as u32,
            cube_v, cube_i, cube_n: ci.len() as u32,
            slice_v, slice_i,
        }
    }

    fn resize(&mut self, w: u32, h: u32) {
        self.config.width = w.max(1);
        self.config.height = h.max(1);
        self.surface.configure(&self.device, &self.config);
        self.depth = depth_view(&self.device, self.config.width, self.config.height);
    }

    /// Ground, walker, then the water over both. `eye`: place, and 1 in the last if it is under water.
    fn draw(&self, vp_terrain: &[f32; 16], vp_crate: &[f32; 16], eye: [f32; 4], cutaway: bool, slice_n: u32, walker: bool) {
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost) => return,
            Err(e) => panic!("surface: {e:?}"),
        };
        let view = frame.texture.create_view(&Default::default());
        let clear = if eye[3] > 0.5 { wgpu::Color { r: 0.03, g: 0.17, b: 0.24, a: 1.0 } } else { wgpu::Color { r: 0.02, g: 0.03, b: 0.05, a: 1.0 } };
        // One submit per pass: queue writes only order against submits, so a
        // matrix must not be written until the pass before it is submitted.
        for part in 0..3 {
            if (part == 1 && !walker) || (part == 2 && cutaway) { continue; }
            self.queue.write_buffer(&self.uniform, 0, bytemuck::cast_slice(if part == 1 { vp_crate } else { vp_terrain }));
            self.queue.write_buffer(&self.uniform, 64, bytemuck::cast_slice(&eye));
            let mut e = self.device.create_command_encoder(&Default::default());
            let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(["ground", "walker", "water"][part]),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view, resolve_target: None,
                    ops: wgpu::Operations { load: if part == 0 { wgpu::LoadOp::Clear(clear) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations { load: if part == 0 { wgpu::LoadOp::Clear(1.0) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None, occlusion_query_set: None,
            });
            pass.set_pipeline(if part == 2 { &self.water_pipe } else { &self.pipeline });
            pass.set_bind_group(0, &self.bind, &[]);
            let (v, i, n) = match (part, cutaway) {
                (0, true) => (&self.slice_v, &self.slice_i, slice_n),
                (0, false) => (&self.terrain_v, &self.terrain_i, self.terrain_n),
                (1, _) => (&self.cube_v, &self.cube_i, self.cube_n),
                _ => (&self.water_v, &self.terrain_i, self.terrain_n),
            };
            pass.set_vertex_buffer(0, v.slice(..));
            pass.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..n, 0, 0..1);
            drop(pass);
            self.queue.submit([e.finish()]);
        }
        frame.present();
    }
}

fn main() {
    if std::env::args().any(|a| a == "--smoke") {
        return smoke();
    }
    if std::env::args().any(|a| a == "--shots") {
        return shots();
    }
    let event_loop = EventLoop::new().expect("event loop");
    let window = Arc::new(
        winit::window::WindowBuilder::new()
            .with_title("play3d — walk on live matter")
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 800.0))
            .build(&event_loop)
            .expect("window"),
    );

    let gpu = Gpu::new();
    let (p, cols, floors, top, vent) = build_world();
    let mut params = p;
    let mut world = World::raised(&gpu, params, &floors, &cols);
    world.place(&gpu, &[player_thing(top)]);
    let spawn_top = top;
    let feed: Vec<Edit> = vent.iter().map(|&c| Edit::new(c).with(LAVA, 0.0005)).collect();
    let vent_edits = world.edits(&gpu, &feed);
    let mut view = View::new(window.clone());

    let mut keys: HashSet<KeyCode> = HashSet::new();
    let mut yaw: f32 = 0.8;
    let mut pitch: f32 = 0.85;
    let mut dist: f32 = 9.0;
    let mut cutaway = false;
    let mut dragging = false;
    let mut last_mouse: Option<(f64, f64)> = None;
    let mut pat = SPAWN;
    let mut last_cols = cols.clone();
    let (mut carry, mut taken, mut added) = (0.0, 0.0, 0.0);
    let mut frame: u64 = 0;
    let mut first_person = false;
    let mut last_time = std::time::Instant::now();
    let mut owed = 0.0f32; // time the matter has yet to be stepped through
    let mut in_water = 0.0f32;
    let mut anim: f32 = 0.0;
    let mut cam_h = spawn_top as f32 + 1.0;
    let mut last_q: Option<bodyquery::BodyQuery> = None;
    // §15 lab controls: freeze time, advance it one step, change gravity.
    let mut paused = false;
    let mut step_once = false;
    let gravities = [9.81f32, 3.71, 1.62, 24.79];
    let gravity_names = ["Earth", "Mars", "Moon", "Jupiter"];
    let mut gravity_idx = 0usize;
    let _ = event_loop.run(move |event, elwt| {
        match event {
            Event::Resumed => elwt.set_control_flow(ControlFlow::Poll),
            Event::NewEvents(_) => window.request_redraw(),
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => elwt.exit(),
                WindowEvent::Resized(s) => view.resize(s.width, s.height),
                WindowEvent::KeyboardInput { event: KeyEvent { physical_key: PhysicalKey::Code(code), state, repeat, .. }, .. } => {
                    match state {
                        ElementState::Pressed => {
                            keys.insert(code);
                            if !repeat {
                                match code {
                                    KeyCode::KeyR => {
                                        world.place(&gpu, &[player_thing(spawn_top)]);
                                        carry = 0.0;
                                    }
                                    KeyCode::KeyE => do_dig(&gpu, &mut world, &last_cols, pat, &mut carry, &mut taken),
                                    KeyCode::KeyQ => do_drop(&gpu, &mut world, pat, &mut carry, &mut added),
                                    KeyCode::KeyP => {
                                        paused = !paused;
                                        println!("time: {}", if paused { "paused (N steps one)" } else { "running" });
                                    }
                                    KeyCode::KeyN => {
                                        if paused {
                                            step_once = true;
                                        }
                                    }
                                    KeyCode::KeyG => {
                                        gravity_idx = (gravity_idx + 1) % gravities.len();
                                        params.g = gravities[gravity_idx];
                                        world.set(&gpu, params);
                                        println!("gravity: {} ({:.2} m/s²)", gravity_names[gravity_idx], params.g);
                                    }
                                    KeyCode::KeyC => {
                                        print_strata(&last_cols, pat);
                                        // Live field probe: water velocity through the
                                        // player's column, plus the contact force the
                                        // engine reports on the body. Read-only.
                                        let t = world.things(&gpu)[0];
                                        let ci = (((pat[1] / DX as f32) as u32).min(N - 1) * N
                                            + ((pat[0] / DX as f32) as u32).min(N - 1)) as usize;
                                        let sp = world.speeds(&gpu)[ci];
                                        println!(
                                            "probe: bears {:.0} N (weight {:.0} N), water vel +x {:.2} / +y {:.2} m/s",
                                            t.bears, t.mass * params.g,
                                            sp[0][WATER], sp[1][WATER],
                                        );
                                        if let Some(q) = last_q {
                                            println!(
                                                "body: sub {:.0}%, buoy {:.0}/{:.0} N, contact {:.3} m², overlap {:.4} m³, normal {:.2},{:.2},{:.2}",
                                                q.submerged_frac * 100.0, q.buoyancy_n, q.weight_n,
                                                q.contact_area, q.solid_overlap_vol,
                                                q.ground_normal[0], q.ground_normal[1], q.ground_normal[2],
                                            );
                                            for (k, v) in q.displaced {
                                                if v > 1e-6 {
                                                    println!("  displaces {:.3} m³ of layer {k}", v);
                                                }
                                            }
                                        }
                                    }
                                    KeyCode::KeyF => {
                                        first_person = !first_person;
                                        pitch = if first_person { 0.1 } else { 0.85 };
                                    }
                                    KeyCode::KeyV => {
                                        cutaway = !cutaway;
                                        println!("view: {}", if cutaway { "cutaway (A/D move, W/S in-out)" } else { "surface" });
                                    }
                                    _ => {}
                                }
                            }
                        }
                        ElementState::Released => {
                            keys.remove(&code);
                        }
                    }
                    if code == KeyCode::Escape {
                        elwt.exit();
                    }
                }
                WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                    dragging = state == ElementState::Pressed;
                    if !dragging {
                        last_mouse = None;
                    }
                }
                WindowEvent::CursorMoved { position, .. } => {
                    // FPS convention: drag right = look right, drag down = look down.
                    if dragging {
                        if let Some((lx, ly)) = last_mouse {
                            yaw += (position.x - lx) as f32 * 0.006;
                            pitch = (pitch + (position.y - ly) as f32 * 0.006).clamp(if first_person { -1.4 } else { -0.5 }, 1.4);
                        }
                        last_mouse = Some((position.x, position.y));
                    }
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    let y = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(p) => p.y as f32 / 50.0,
                    };
                    dist = (dist * 1.15f32.powf(-y)).clamp(1.5, 25.0);
                }
                WindowEvent::RedrawRequested => {
                    frame += 1;
                    let passed = last_time.elapsed().as_secs_f32().min(0.1);
                    last_time = std::time::Instant::now();
                    let down = |c| keys.contains(&c) as u8 as f32;
                    // FPS convention: left means look left.
                    if keys.contains(&KeyCode::ArrowLeft) {
                        yaw -= 2.4 * passed;
                    }
                    if keys.contains(&KeyCode::ArrowRight) {
                        yaw += 2.4 * passed;
                    }
                    // In cutaway the camera sits at fixed azimuth: A/D strafe
                    // along the slice, W/S go into/out of it.
                    let yaw_eff = if cutaway { std::f32::consts::FRAC_PI_2 } else { yaw };
                    let (cy, sy) = (yaw_eff.cos(), yaw_eff.sin());
                    let (fx, fz) = (-cy, -sy);
                    let (rx, rz) = (sy, -cy);
                    // The same wish in any matter: how fast feet or strokes try to go.
                    // What comes of it is the engine's answer.
                    let fw = down(KeyCode::KeyW) - down(KeyCode::KeyS);
                    let st = down(KeyCode::KeyD) - down(KeyCode::KeyA);
                    let ix = fx * fw + rx * st;
                    let iz = fz * fw + rz * st;
                    let l = (ix * ix + iz * iz).sqrt().max(1.0);
                    let shift = keys.contains(&KeyCode::ShiftLeft) || keys.contains(&KeyCode::ShiftRight);
                    let pace = if shift { 4.0 } else { 1.4 };
                    let up = down(KeyCode::Space) - down(KeyCode::ControlLeft);
                    owed += passed;
                    let steps = if paused { std::mem::take(&mut step_once) as u32 } else { ((owed / STEP) as u32).min(MOST_STEPS) };
                    owed = if paused { 0.0 } else { (owed - steps as f32 * STEP).min(STEP) };
                    if steps > 0 {
                        let was = world.things(&gpu)[0];
                        // Legs push off from what bears them, arms from what they are in.
                        let legs = if up > 0.0 && was.bears > 0.0 { LEGS_N } else { 0.0 };
                        world.place(&gpu, &[Thing { stride: [ix / l * pace, iz / l * pace], push: [0.0, 0.0, legs + up * STROKE_N * in_water], ..was }]);
                        world.run(&gpu, &[], &[&vent_edits], steps);
                    }
                    let t = world.things(&gpu)[0];
                    pat = t.at;
                    let raw = world.columns(&gpu);
                    let cols = seen(&raw, pat);
                    // Drawn where it is by now, a part of a step past the last one.
                    let (tx, ty, th) = (t.at[0] + t.speed[0] * owed, t.at[1] + t.speed[1] * owed, t.height() as f32);
                    // The walker bobs on waves; the camera need not. Ease the
                    // follow height toward it instead of tracking it rigidly.
                    cam_h += (th + 1.0 - cam_h) * (1.0 - (-5.0 * passed).exp());
                    let aspect = view.config.width as f32 / view.config.height as f32;
                    let (vp, slice_n, eye) = if cutaway {
                        let row = (ty / DX as f32).floor().clamp(0.0, (N - 1) as f32) as usize;
                        let (sv, si) = slice_verts(&cols, row);
                        view.queue.write_buffer(&view.slice_v, 0, bytemuck::cast_slice(&sv));
                        view.queue.write_buffer(&view.slice_i, 0, bytemuck::cast_slice(&si));
                        let row_z = (row as f32 + 0.5) * DX as f32;
                        let target = [tx, th + 0.5, row_z];
                        let eye = [tx, th + 1.5, row_z + 14.0];
                        (mat_mul(&perspective(0.7, aspect, 0.1, 200.0), &look_at(eye, target, [0.0, 1.0, 0.0])), si.len() as u32, [eye[0], eye[1], eye[2], 0.0])
                    } else {
                        view.queue.write_buffer(&view.terrain_v, 0, bytemuck::cast_slice(&terrain_verts(&cols)));
                        view.queue.write_buffer(&view.water_v, 0, bytemuck::cast_slice(&water_verts(&cols)));
                        let look = [-pitch.cos() * cy, -pitch.sin(), -pitch.cos() * sy];
                        let mut eye = if first_person { [tx, th + EYES, ty] } else { [tx - dist * look[0], cam_h - dist * look[1], ty - dist * look[2]] };
                        // Not inside a hill. Under water is fine.
                        let (ground, water) = ground_and_water(&cols, eye[0], eye[2]);
                        eye[1] = eye[1].max(ground + if first_person { 0.1 } else { 0.4 });
                        let target = if first_person { [eye[0] + look[0], eye[1] + look[1], eye[2] + look[2]] } else { [tx, cam_h, ty] };
                        let under = if eye[1] < water { 1.0 } else { 0.0 };
                        (mat_mul(&perspective(1.0, aspect, 0.05, 200.0), &look_at(eye, target, [0.0, 1.0, 0.0])), 0, [eye[0], eye[1], eye[2], under])
                    };
                    last_cols = raw;
                    // Volumetric read-out: what the body shares with matter.
                    let q = query_body(&cols, N, DX, pat, BODY, t.height(), BODY_KG);
                    last_q = Some(q);
                    in_water = q.submerged_frac as f32;
                    let sp = t.speed[0].hypot(t.speed[1]);
                    anim += sp * passed;
                    // Walk-cycle bob, driven by measured speed only — no medium flag.
                    let bob = if sp > 0.3 { (anim * 9.0).sin() * 0.03 } else { 0.0 };
                    let face = if sp > 0.3 { (-t.speed[1]).atan2(t.speed[0]) } else { yaw_eff + std::f32::consts::PI };
                    let model = mat_mul(
                        &translation([tx, th + bob, ty]),
                        &mat_mul(&scale_yaw([1.5, bodyquery::BODY_H as f32 / 0.88, 1.5], face), &lean(q.ground_normal, 0.5 * (1.0 - in_water))),
                    );
                    view.draw(&vp, &mat_mul(&vp, &model), eye, cutaway, slice_n, cutaway || !first_person);
                    if frame % 30 == 0 {
                        window.set_title(&format!(
                            "play3d {}{}g{:.2} — sub {:.0}%, b/w {:.2}, sup {:.2} m², h {th:.1} m, v {sp:.1} m/s",
                            if cutaway { "[cutaway]" } else { "" },
                            if paused { "[paused]" } else { "" },
                            params.g,
                            q.submerged_frac * 100.0,
                            q.buoyancy_n / q.weight_n.max(1e-9f64),
                            q.contact_area,
                        ));
                    }
                }
                _ => {}
            },
            _ => {}
        }
    });
}


// ---- tiny column-major mat4 kit (no extra deps) ----

fn mat_mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut o = [0.0; 16];
    for i in 0..4 {
        for j in 0..4 {
            o[i + j * 4] = (0..4).map(|k| a[i + k * 4] * b[k + j * 4]).sum();
        }
    }
    o
}

fn perspective(fovy: f32, aspect: f32, near: f32, far: f32) -> [f32; 16] {
    // Column-major clip. +Y here puts sky above the horizon in the readback
    // (spawn_frame_composition); -Y renders the world upside down.
    let f = 1.0 / (fovy / 2.0).tan();
    [f / aspect, 0.0, 0.0, 0.0,
     0.0, f, 0.0, 0.0,
     0.0, 0.0, far / (near - far), -1.0,
     0.0, 0.0, far * near / (near - far), 0.0]
}

#[cfg(test)]
mod emergence_tests {
    use super::*;
    /// Drop a passive crate from 1 m above the ground and let the engine
    /// decide what happens. No pushes, no modes: immersion, support and
    /// sinking must emerge. Returns mean height and speed over the last
    /// second, plus mass conservation across the fall.
    fn drop_settle(gpu: &Gpu, at: [f32; 2], top: f64, drop_m: f64) -> (f64, f64, bool, [f32; 2], Vec<Column>) {
        let (p, cols, floors, _t, vent) = build_world();
        let mut w = World::raised(gpu, p, &floors, &cols);
        let m0 = w.mass(gpu);
        w.place(gpu, &[Thing::new(at, top + drop_m, [0.4, 0.4], 80.0).tall(1.0)]);
        let feed: Vec<Edit> = vent.iter().map(|&c| Edit::new(c).with(LAVA, 0.0005)).collect();
        let vent_edits = w.edits(gpu, &feed);
        let (mut hs, mut vs) = (vec![], vec![]);
        for _ in 0..20 {
            w.run(gpu, &[], &[&vent_edits], 30);
            let t = w.things(gpu)[0];
            hs.push(t.height());
            vs.push(t.speed[0].hypot(t.speed[1]));
        }
        let n = hs.len();
        let mh = hs[n - 4..].iter().sum::<f64>() / 4.0;
        let mv = vs[n - 4..].iter().map(|v| *v as f64).sum::<f64>() / 4.0;
        let end = w.things(gpu)[0];
        // Mass is measured before the crate is placed, and placing must not
        // create or destroy matter (matches --smoke, where mass is identical
        // with a crate walking around).
        (mh, mv, w.mass(gpu) == m0, end.at, w.columns(gpu))
    }

    fn col_top(cols: &[Column], x: f32, y: f32) -> (f64, f64, f64) {
        // (solid top excluding water, water depth, full top)
        let i = ((y / DX as f32) as u32 * N + (x / DX as f32) as u32) as usize;
        let c = &cols[i];
        let solid = metres(c.rock + c.h[RUBBLE] + c.h[SAND] + c.h[MUD] + c.h[SNOW]);
        let water = metres(c.h[WATER]);
        (solid, water, solid + water + metres(c.h[LAVA]))
    }

    #[test]
    fn water_holds_body_below_its_surface() {
        let (p, cols, floors, _t, _v) = build_world();
        let _ = (p, floors);
        let (solid, water, surface) = col_top(&cols, 25.0, 12.0);
        assert!(water > 0.6, "needs deep water, got {water:.2}");
        let (mh, mv, conserved, _, _) = drop_settle(&Gpu::new(), [25.0, 12.0], surface, 1.0);
        assert!(mh < surface - 0.2, "floating body must sit below the surface, got {mh:.2} vs {surface:.2}");
        assert!(mh > solid, "floating body must not fall through the bed, got {mh:.2} vs bed {solid:.2}");
        assert!(mv < 1.0, "settled body must be near rest, got {mv:.2}");
        assert!(conserved, "the fall must conserve mass");
    }

    #[test]
    fn ground_bears_body_on_its_surface() {
        let (p, cols, floors, _t, _v) = build_world();
        let _ = (p, floors);
        let (_solid, _water, surface) = col_top(&cols, 10.0, 22.0);
        let (mh, _mv, conserved, _, _) = drop_settle(&Gpu::new(), [10.0, 22.0], surface, 1.0);
        // Reported height hides contact-spring sag (see open problem 14), so
        // allow two decimetres above the surface, none below it.
        assert!(mh > surface - 0.05 && mh < surface + 0.2, "resting body stays on top, got {mh:.2} vs {surface:.2}");
        assert!(conserved, "the fall must conserve mass");
    }

    #[test]
    fn mud_swallows_partway_not_wholly() {
        // (20,12): mud over sand, no snow cap above it (r > 4.5), so this is
        // mud bearing alone rather than a stacked collapse.
        let (p, cols, floors, _t, _v) = build_world();
        let _ = (p, floors);
        let (_solid, _water, surface) = col_top(&cols, 20.0, 12.0);
        // Set down gently (2 cm), not dropped: this asks about bearing, while
        // the 1 m drops above ask about impact. References come from the
        // columns under the final position, so a downhill slide cannot fake
        // a penetration reading.
        let (mh, _mv, conserved, end_at, end_cols) = drop_settle(&Gpu::new(), [20.0, 12.0], surface, 0.02);
        let moved = (end_at[0] - 20.0).hypot(end_at[1] - 12.0);
        let (solid_end, _, _) = col_top(&end_cols, end_at[0], end_at[1]);
        println!("mud: settled at ({:.1},{:.1}), drifted {moved:.2} m", end_at[0], end_at[1]);
        assert!(mh < surface - 0.05, "mud must take the body below its surface, got {mh:.2} vs {surface:.2}");
        assert!(mh > solid_end - 0.15, "mud must hold the body above its own solids (slid {moved:.2} m), got {mh:.2} vs {solid_end:.2}");
        assert!(conserved, "the fall must conserve mass");
    }
}

#[cfg(test)]
mod coupling_tests {
    use super::*;
    fn layer_sums(cols: &[Column]) -> [i64; 7] {
        let mut s = [0i64; 7];
        for c in cols {
            s[0] += c.rock as i64;
            for k in 0..LAYERS {
                s[1 + k] += c.h[k] as i64;
            }
        }
        s
    }
    /// Full books for one world: layer sums, pore/silt water held between
    /// grains, and the phase-change ledger. Column layers alone do not tell
    /// where water goes: it also lives in SOAK, SILT and steam.
    fn books(gpu: &Gpu, w: &World, cols: &[Column]) -> ([i64; 7], i64, i64, Ledger) {
        let layers = layer_sums(cols);
        let (mut soak, mut silt) = (0i64, 0i64);
        for q in w.held(gpu) {
            soak += q[SOAK] as i64;
            silt += q[SILT] as i64;
        }
        (layers, soak, silt, w.ledger(gpu))
    }

    /// Two-way coupling, body -> fluid direction: a crate settling into the
    /// lake must move water, not just ride it. Runs a twin world with no
    /// crate as the control, because settled worlds still breathe (pore
    /// water, steam, background slosh). The crate's signal is whatever the
    /// twin cannot explain. Fluid -> body is already covered by the
    /// float/glide emergence tests.
    #[test]
    fn body_displaces_water() {
        let gpu = Gpu::new();
        let mkvent = |w: &mut World, vent: &[u32]| w.edits(&gpu, &vent.iter().map(|&c| Edit::new(c).with(LAVA, 0.0005)).collect::<Vec<_>>());
        // Twin A: settle 600 steps, drop the crate in, run 300 more.
        let (pa, colsa, floorsa, _t, vent) = build_world();
        let mut a = World::raised(&gpu, pa, &floorsa, &colsa);
        let vent_a = mkvent(&mut a, &vent);
        a.run(&gpu, &[], &[&vent_a], 600);
        let base_a = a.columns(&gpu);
        let ci = (48u32 * N + 100) as usize;
        let surface = metres(base_a[ci].rock + base_a[ci].h.iter().sum::<i32>());
        a.place(&gpu, &[Thing::new([25.0, 12.0], surface, [0.4, 0.4], 80.0).tall(1.0)]);
        let m0 = a.mass(&gpu);
        a.run(&gpu, &[], &[&vent_a], 300);
        let t = a.things(&gpu)[0];
        let after_a = a.columns(&gpu);
        // Twin B: the same 900 steps with no crate, for background motion.
        let (pb, colsb, floorsb, _t, _) = build_world();
        let mut b = World::raised(&gpu, pb, &floorsb, &colsb);
        let vent_b = mkvent(&mut b, &vent);
        b.run(&gpu, &[], &[&vent_b], 600);
        let base_b = b.columns(&gpu);
        b.run(&gpu, &[], &[&vent_b], 300);
        let after_b = b.columns(&gpu);
        // Same 5x5 window (the crate barely drifts), both twins. Absolute
        // deltas so displacement within the window cannot cancel out.
        let (fx, fy) = ((t.at[0] / DX as f32) as i32, (t.at[1] / DX as f32) as i32);
        let motion = |before: &[Column], after: &[Column]| {
            let mut m = 0i64;
            for dy in -2..=2 {
                for dx in -2..=2 {
                    let (x, y) = (fx + dx, fy + dy);
                    if x < 0 || y < 0 || x >= N as i32 || y >= N as i32 {
                        continue;
                    }
                    let i = (y as u32 * N + x as u32) as usize;
                    m += ((after[i].h[WATER] - before[i].h[WATER]) as i64).abs();
                }
            }
            m
        };
        let (ma, mb) = (motion(&base_a, &after_a), motion(&base_b, &after_b));
        println!("5x5 water motion: with crate {ma} units, control {mb} units; crate at ({:.1},{:.1}) h={:.2}", t.at[0], t.at[1], t.height());
        let (la, sa, sia, lal) = books(&gpu, &a, &after_a);
        let (_lb, _sb, _sib, lbl) = books(&gpu, &b, &after_b);
        println!("A layers rock/sand/mud/lava/water/snow: {:?}", [la[0], la[2], la[3], la[4], la[5], la[6]]);
        println!("A soak {sa} silt {sia} steam {} melted {} frozen {}", lal.steam, lal.melted, lal.frozen);
        println!("B steam {} melted {}", lbl.steam, lbl.melted);
        assert_eq!(m0, a.mass(&gpu), "total mass must be conserved while a body enters water");
        // Measured 429,492 units over three identical runs; the bound sits at
        // a quarter of that and well above the 80,000-unit static displacement.
        assert!(ma > mb + 100_000, "the crate must move more water than background slosh: {ma} vs {mb}");
        assert!(t.height() < surface, "crate floats below the surface it disturbed");
    }
}

#[cfg(test)]
mod granular_tests {
    use super::*;
    const GN: u32 = 64;
    const GDX: f64 = 0.25;

    /// Flat bed: rock at `rock_m` with one uniform loose layer `deep_m` of
    /// `layer` everywhere. A clean bench for bearing and rutting.
    fn flat_world(rock_m: f64, layer: usize, deep_m: f64) -> (Params, Vec<Column>, Vec<i32>) {
        let p = Params::new(GN, GN, GDX as f32);
        let cols = (0..GN * GN)
            .map(|_| {
                let mut h = [0; LAYERS];
                h[layer] = units(deep_m);
                Column { rock: units(rock_m), h, kind: 0 }
            })
            .collect();
        let tiles = (GN / SIDE) as usize * (GN / SIDE) as usize;
        (p, cols, vec![0; tiles])
    }

    fn pore_water(w: &World, gpu: &Gpu) -> f64 {
        w.held(gpu).iter().map(|q| q[SOAK] as i64).sum::<i64>() as f64 / 1e6
    }

    /// Grip vs saturation (§11): damp sand grips MOST, not least.
    /// Same 0.5 m sand bed, same 80 kg crate, same 800 N shove over the first
    /// 210 steps; wet runs get 0.05/0.10/0.18 m of pore water per column
    /// (fill fractions ~0.25/0.50/0.90 of sand's 0.4 porosity — nothing
    /// ponds, inventory reads back exactly). Two engine mechanisms compete
    /// (`matter.wgsl`): `wet_grip` unloads grains by buoyancy and falls
    /// monotonically with fill, while `strength()` adds a capillary-like
    /// cohesion ~ (1 − fill) that peaks at partial saturation and vanishes
    /// when full. Measured net: mid-saturation grips hardest (shortest
    /// travel), near-full loosens again — the sandcastle curve, emerging
    /// from the two terms with no moisture-mode flag anywhere.
    ///
    /// Detours documented so nobody repeats them: static bearing cannot
    /// discriminate (dry/soaked sinks identical at 0.000 m on sand AND
    /// rubble at 320 kg — dense granular capacity is far above 20 kPa, and
    /// the load-following cap `a.most = 3.0*slab` bars static punch-through
    /// anyway); mud cannot be the bed (it `acts_as = "paste"`, porosity is
    /// grains-only, so soak exfiltrates: measured 0.00 retained,
    /// +0.10 m ponded — correct for an impermeable paste).
    #[test]
    fn damp_sand_grips_most() {
        let gpu = Gpu::new();
        let mut travels = Vec::new();
        for &soak in &[0.0, 0.05, 0.10, 0.18] {
            let (p, cols, floors) = flat_world(2.0, SAND, 0.5);
            let mut w = World::raised(&gpu, p, &floors, &cols);
            if soak > 0.0 {
                let list: Vec<Edit> = (0..GN * GN)
                    .map(|c| {
                        let mut e = Edit::new(c);
                        e.soak = units(soak);
                        e
                    })
                    .collect();
                let e = w.edits(&gpu, &list);
                w.run(&gpu, &[&e], &[], 300);
                let after = w.columns(&gpu);
                let top = after.iter().map(|c| metres(c.rock + c.h.iter().sum::<i32>())).fold(0.0f64, f64::max);
                assert!(top < 2.52, "soak {soak:.2} must stay in the pores, not pond: peak {top:.3}");
                println!("soak {soak:.2}: retained {}/col, peak surface {top:.3} m", pore_water(&w, &gpu) / (GN * GN) as f64);
            }
            // Mass baseline AFTER the soak: added pore water is inventory.
            let m0 = w.mass(&gpu);
            w.place(&gpu, &[Thing::new([2.0, 8.0], 2.52, [0.4, 0.4], 80.0)]);
            // 800 N beats static friction (mu 0.6 × 785 N = 471 N); 300 N
            // sticks on every bed and discriminates nothing. Short window:
            // at full skate the crate nears the far wall, so compare the
            // first 210 steps.
            w.push(&gpu, 0, [800.0, 0.0, 0.0]);
            for _ in 0..7 {
                w.run(&gpu, &[], &[], 30);
            }
            let t = w.things(&gpu)[0];
            assert_eq!(m0, w.mass(&gpu), "soak {soak:.2} run must conserve mass");
            assert!(t.at[0] < 14.0, "soak {soak:.2} run hit the wall, shorten the window");
            travels.push(t.at[0] - 2.0);
        }
        println!("800 N/210 steps travel by soak [0/.05/.10/.18]: {travels:.2?} m");
        // U-shape (inverted: grip peaks mid-range, so travel dips): dry and
        // near-full both outrun the mid-saturation minimum.
        assert!(
            travels[2] < travels[0] - 0.5,
            "half-saturated sand must grip harder than dry: {travels:.2?}"
        );
        assert!(
            travels[3] > travels[2] + 0.3,
            "near-full sand must loosen again vs mid: {travels:.2?}"
        );
    }

    /// Sand holds moderate loads with no measurable sink (80 kg and 320 kg
    /// crates, ~5 and ~20 kPa, both settle to exactly 0.000 m). Dense sand
    /// really is strong, but zero settlement to the millimetre plus zero drag
    /// marks a rigid-like regime: no yielding, no plowing under these loads.
    /// Characterization, not a pass/fail on correctness — if the engine
    /// gains granular yielding, this bound should be revisited.
    #[test]
    fn sand_rigid_like_under_20kpa() {
        let gpu = Gpu::new();
        let (p, cols, floors) = flat_world(2.0, SAND, 0.5);
        let m0 = {
            let w = World::raised(&gpu, Params::new(GN, GN, GDX as f32), &floors, &cols);
            w.mass(&gpu)
        };
        let mut w = World::raised(&gpu, p, &floors, &cols);
        w.place(
            &gpu,
            &[
                Thing::new([2.0, 8.0], 2.5 + 0.02, [0.4, 0.4], 80.0),
                Thing::new([5.0, 8.0], 2.5 + 0.02, [0.4, 0.4], 320.0),
            ],
        );
        for _ in 0..20 {
            w.run(&gpu, &[], &[], 30);
        }
        let got = w.things(&gpu);
        for (t, m) in got.iter().zip([80.0f32, 320.0]) {
            let sink = 2.5 - t.height();
            println!("{m} kg static sink on sand: {sink:.3} m");
            assert!(sink < 0.005, "{m} kg should hold near-rigid on sand, sank {sink:.3}");
        }
        assert_eq!(m0, w.mass(&gpu), "settling must conserve mass");
    }

    /// A crate pushed sideways on mud stays or slides, and does not sink much for it. It used to drill through all of the
    /// 0.5 m of mud at any push, as every step beside it over 0.15 m was a wall. Mass stays exact.
    #[test]
    fn a_push_does_not_drill_through_mud() {
        let gpu = Gpu::new();
        let (_, cols, floors) = flat_world(2.0, MUD, 0.5);
        let m0 = World::raised(&gpu, Params::new(GN, GN, GDX as f32), &floors, &cols).mass(&gpu);
        for f in [50.0f32, 150.0, 800.0] {
            let mut w = World::raised(
                &gpu,
                Params::new(GN, GN, GDX as f32),
                &floors,
                &cols,
            );
            w.place(&gpu, &[Thing::new([2.0, 8.0], 2.5 + 0.02, [0.4, 0.4], 80.0)]);
            w.push(&gpu, 0, [f, 0.0, 0.0]);
            for _ in 0..40 {
                w.run(&gpu, &[], &[], 30);
            }
            let t = w.things(&gpu)[0];
            let after = w.columns(&gpu);
            assert_eq!(m0, w.mass(&gpu), "{f} N push must conserve mass");
            let row = (t.at[1] / GDX as f32) as u32;
            let mud_at: Vec<f64> = (0..GN)
                .map(|x| metres(after[(row * GN + x) as usize].h[MUD]))
                .collect();
            let hole = mud_at.iter().cloned().fold(f64::INFINITY, f64::min);
            let rim = mud_at[(((t.at[0] + 2.0) / GDX as f32) as usize).min(GN as usize - 1)]; // 800 N slides it to the end of the world
            println!(
                "{f} N: travel {:.2} m, sink {:.3} m, hole {hole:.2} m, +2 m ahead {rim:.2} m",
                t.at[0] - 2.0,
                2.5 - t.height()
            );
            assert!(2.5 - t.height() < 0.3 && hole > 0.1, "{f} N should not drill to the rock");
            assert!(t.at[0] > 4.0 || (rim - 0.5).abs() < 0.05, "{f} N should leave the mud ahead alone, rim {rim:.2}");
        }
    }

    /// Angle of repose: a tall narrow sand tower must slump to a pile whose
    /// steepest flank approximates the material's own friction angle
    /// atan(mu). Analytical reference read straight from the engine's
    /// material table — no gameplay threshold, just the pile vs the number
    /// the engine claims for sand.
    #[test]
    fn sand_pile_relaxes_to_repose() {
        let gpu = Gpu::new();
        let p = Params::new(GN, GN, GDX as f32);
        let mu = p.mats[SAND].mu;
        let mut cols = (0..GN * GN)
            .map(|_| Column { rock: units(0.0), h: [0; LAYERS], kind: 0 })
            .collect::<Vec<_>>();
        for y in 0..GN {
            for x in 28..36 {
                cols[(y * GN + x) as usize].h[SAND] = units(3.0);
            }
        }
        let tiles = (GN / SIDE) as usize * (GN / SIDE) as usize;
        let floors = vec![0; tiles];
        let w = World::raised(&gpu, p, &floors, &cols);
        let m0 = w.mass(&gpu);
        for _ in 0..40 {
            w.run(&gpu, &[], &[], 30);
        }
        assert_eq!(m0, w.mass(&gpu), "slumping must conserve mass");
        let after = w.columns(&gpu);
        let row = GN / 2;
        let tops: Vec<f64> = (0..GN)
            .map(|x| metres(after[(row * GN + x) as usize].rock + after[(row * GN + x) as usize].h.iter().sum::<i32>()))
            .collect();
        let peak = tops.iter().cloned().fold(0.0f64, f64::max);
        println!("sand mu {mu:.3}, atan(mu) {:.1}°", mu.atan().to_degrees());
        println!(
            "profile: {}",
            tops.iter().step_by(2).map(|t| format!("{t:.2}")).collect::<Vec<_>>().join(" ")
        );
        assert!(peak < 1.8, "tower must slump, peak {peak:.2}");
        let mut steep = 0.0f64;
        for i in 1..GN as usize {
            steep = steep.max((tops[i] - tops[i - 1]).abs() / GDX);
        }
        println!("steepest flank {steep:.3} ({:.1}°)", steep.atan().to_degrees());
        // Measured 0.568 vs mu 0.600 (0.95×): the pile holds essentially the
        // material's own friction angle. Band pins the regime with margin.
        assert!(steep > 0.8 * mu as f64, "pile must hold a slope, got {steep:.3} vs mu {mu:.3}");
        assert!(steep < 1.2 * mu as f64, "pile must not stand past friction, got {steep:.3} vs mu {mu:.3}");
    }

    /// Load-dependent sinking: four crates of 40–160 kg set gently on 2 m of
    /// mud. Sinks must grow with load and no crate may reach the rock.
    #[test]
    fn bearing_deepens_with_load() {
        let gpu = Gpu::new();
        let (p, cols, floors) = flat_world(1.0, MUD, 2.0);
        let mut w = World::raised(&gpu, p, &floors, &cols);
        let m0 = w.mass(&gpu);
        let spots = [4.0f32, 7.0, 10.0, 13.0];
        let masses = [40.0f32, 80.0, 120.0, 160.0];
        let things: Vec<Thing> = spots.iter().zip(&masses).map(|(&x, &m)| Thing::new([x, 8.0], 3.02, [0.4, 0.4], m).tall(1.0)).collect();
        w.place(&gpu, &things);
        for _ in 0..20 {
            w.run(&gpu, &[], &[], 30);
        }
        let got = w.things(&gpu);
        let sinks: Vec<f64> = got.iter().map(|t| 3.0 - t.height()).collect();
        println!("sinks for 40/80/120/160 kg: {:.3?}", sinks);
        for i in 1..4 {
            assert!(sinks[i] > sinks[i - 1] - 0.02, "heavier must sink deeper: {sinks:.3?}");
        }
        for (s, m) in sinks.iter().zip(&masses) {
            assert!(*s > 0.02, "{m} kg must sink into mud, got {s:.3}");
            assert!(*s < 1.9, "{m} kg must not reach the rock, got {s:.3}");
        }
        assert_eq!(m0, w.mass(&gpu), "settling must conserve mass");
    }
}

#[cfg(test)]
mod float_tests {
    use super::*;
    const GN: u32 = 64;
    const GDX: f64 = 0.25;
    /// Dead-flat 2 m deep water over flat rock. Surface at 2.0 m.
    fn deep_water() -> (Params, Vec<Column>, Vec<i32>) {
        deep_pool(GN, GN)
    }


    /// Float curve: identical-footprint crates of 20–120 kg set gently on
    /// deep water. Archimedes says draft d = m / (rho * A): for A = 0.16 m²
    /// that is 6.25 mm/kg, i.e. 0.125/0.25/0.50/0.75 m. A 400 kg crate needs
    /// 2.5 m of draft in a 2 m pool, so it must end grounded on the rock.
    ///
    /// The crates are 1 m high. Without a height they floated at 0.6 of this depth.
    #[test]
    fn float_draft_tracks_displaced_weight() {
        let gpu = Gpu::new();
        let (_, cols, floors) = deep_water();
        let m0 = World::raised(&gpu, Params::new(GN, GN, GDX as f32), &floors, &cols).mass(&gpu);
        let masses = [20.0f32, 40.0, 80.0, 120.0, 400.0];
        let area = 0.16; // m² footprint
        let mut drafts = Vec::new();
        for &m in &masses {
            // One crate per world: five crates sharing a pool couple through
            // each other's displacement waves, which swamps the light end.
            let mut w = World::raised(&gpu, Params::new(GN, GN, GDX as f32), &floors, &cols);
            w.place(&gpu, &[Thing::new([8.0, 8.0], 2.02, [0.4, 0.4], m).tall(1.0)]);
            for _ in 0..36 {
                w.run(&gpu, &[], &[], 30);
            }
            // Mean underside over the last 120 steps: the crate porpoises on
            // its own displacement waves, so a single read catches a phase.
            let mut hs = Vec::new();
            for _ in 0..4 {
                w.run(&gpu, &[], &[], 30);
                hs.push(w.things(&gpu)[0].height());
            }
            let under = hs.iter().sum::<f64>() / hs.len() as f64;
            assert_eq!(m0, w.mass(&gpu), "{m} kg floating must conserve mass");
            // Local surface: displaced water piles around the hull, so draft
            // below the UNDISTURBED plane (2.0) understates true submergence.
            let after = w.columns(&gpu);
            let (cx, cy) = ((8.0 / GDX as f32) as u32, (8.0 / GDX as f32) as u32);
            let mut local = 0.0f64;
            for dy in -2..=2 {
                for dx in -2..=2 {
                    let i = ((cy as i32 + dy) as u32 * GN + (cx as i32 + dx) as u32) as usize;
                    local = local.max(metres(after[i].rock + after[i].h.iter().sum::<i32>()));
                }
            }
            let draft = 2.0 - under;
            let true_draft = local - under;
            drafts.push(draft);
            let pred = (m as f64) / (1000.0 * area);
            println!("{m} kg: under {under:.3} (n=4, spread {:.3}), local surface {local:.3}, draft {draft:.3}, true {true_draft:.3}, Archimedes {pred:.3}",
                hs.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - hs.iter().cloned().fold(f64::INFINITY, f64::min));
        }
        // Strictly deeper with load, and the heaviest grounded on rock.
        for i in 1..4 {
            assert!(drafts[i] > drafts[i - 1] + 0.02, "draft must deepen with load: {drafts:.3?}");
        }
        for (d, m) in drafts[..4].iter().zip(&masses[..4]) {
            let pred = (*m as f64) / (1000.0 * area);
            assert!((d - pred).abs() < 0.1 * pred, "{m} kg: draft {d:.3}, Archimedes {pred:.3}");
        }
        assert!(drafts[4] > 1.9, "400 kg must ground on the rock, draft {:.3}", drafts[4]);
    }

    /// Drag curve: the return path of two-way coupling. A floating 80 kg
    /// crate under a constant horizontal push F must settle at a terminal
    /// velocity where water resistance balances F. Quadratic (inertial) drag
    /// gives v ~ sqrt(F); linear (viscous) drag gives v ~ F; the engine's
    /// contact `Hold` carries both a `thick` term and a `0.25*liquid*side*|v|`
    /// term (`matter.wgsl` sideways solve), so the measured curve tells us
    /// which regime a driven body actually lives in.
    #[test]
    fn drag_curve_terminal_velocity() {
        let gpu = Gpu::new();
        // 32 × 16 m pool: in the 16 m pool the bow wave laps the far wall and
        // comes back inside the measurement window. Cruise window is the
        // middle 18 m, walls 4+ m from either end of it.
        const WX: u32 = 128;
        let (_, cols, floors) = deep_pool(WX, GN);
        let m0 = World::raised(&gpu, Params::new(WX, GN, GDX as f32), &floors, &cols).mass(&gpu);
        let mut vterms = Vec::new();
        for &f in &[250.0f32, 500.0, 1000.0, 2000.0] {
            // Fresh pool per force: wakes from an earlier run are still
            // sloshing when the next would start.
            let mut w = World::raised(&gpu, Params::new(WX, GN, GDX as f32), &floors, &cols);
            w.place(&gpu, &[Thing::new([2.0, 8.0], 2.02, [0.4, 0.4], 80.0).tall(1.0)]);
            for _ in 0..10 {
                w.run(&gpu, &[], &[], 30);
            }
            w.push(&gpu, 0, [f, 0.0, 0.0]);
            let (mut vs, mut hs) = (Vec::new(), Vec::new());
            for _ in 0..120 {
                w.run(&gpu, &[], &[], 30);
                let t = w.things(&gpu)[0];
                if (6.0..24.0).contains(&t.at[0]) {
                    vs.push(t.speed[0].hypot(t.speed[1]) as f64);
                    hs.push(t.height());
                }
                if t.at[0] > 26.0 {
                    break;
                }
            }
            assert_eq!(m0, w.mass(&gpu), "{f} N run must conserve mass");
            assert!(vs.len() >= 5, "{f} N: crate never crossed the window ({} samples)", vs.len());
            // Second half of the window samples: early ones still accelerating.
            let head = &vs[..vs.len() / 2];
            let tail = &vs[vs.len() / 2..];
            let vh = head.iter().sum::<f64>() / head.len() as f64;
            let vt = tail.iter().sum::<f64>() / tail.len() as f64;
            let spread = tail.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
                - tail.iter().cloned().fold(f64::INFINITY, f64::min);
            let ride = hs.iter().sum::<f64>() / hs.len() as f64;
            println!("{f} N: cruise {vh:.3} -> {vt:.3} m/s (spread {spread:.3}, n={}), ride height {ride:.3} m", vs.len());
            vterms.push(vt);
        }
        for i in 1..4 {
            assert!(vterms[i] > vterms[i - 1] * 1.1, "faster push must mean faster cruise: {vterms:.3?}");
        }
        // 8× force → ~2.8× speed brackets quadratic (inertial) drag and
        // excludes linear (8×) or fully saturated (~1×). Band is wide because
        // the cruise is unsteady (see spreads); it pins the regime, not a
        // coefficient.
        let ratio = vterms[3] / vterms[0];
        assert!((2.0..4.0).contains(&ratio), "8× force should give ~2.8× speed (quadratic), got {ratio:.2}×");
    }

    /// Drag law from the acceleration phase: drag(v) = F − m·a, measured
    /// from rest in calm water before the wake builds. Two runs (1000 N and
    /// 2000 N) must collapse onto one drag-vs-speed curve if resistance is a
    /// true function of speed through water; the bin-to-bin growth then says
    /// whether it is linear (2× per doubling) or quadratic (4×). Tall
    /// 1 m bodies: measured 20/147/428/983 N at v 0.5–3.5 m/s, ratios
    /// 7.4/2.9/2.3× per bin step vs v²-theory 9.0/2.8/2.0×, and
    /// k ≈ 65–80 N/(m/s)² vs ½·ρ·1·A ≈ 80 — the engine's shape-number-1
    /// quadratic drag, confirmed from the outside. (Flat plates saturated
    /// instead; see findings.) 3-step sampling: tall bodies launch hard at
    /// rest, jumping whole bins between 15-step reads.
    #[test]
    fn drag_law_from_acceleration() {
        let gpu = Gpu::new();
        const WX: u32 = 128;
        const MASS: f64 = 80.0;
        let (_, cols, floors) = deep_pool(WX, GN);
        let m0 = World::raised(&gpu, Params::new(WX, GN, GDX as f32), &floors, &cols).mass(&gpu);
        // Per run: mean drag in 1 m/s bins up to 4 m/s.
        let mut curves: Vec<Vec<(f64, f64)>> = Vec::new();
        for &f in &[1000.0f32, 2000.0] {
            let mut w = World::raised(&gpu, Params::new(WX, GN, GDX as f32), &floors, &cols);
            w.place(&gpu, &[Thing::new([2.0, 8.0], 2.02, [0.4, 0.4], MASS as f32).tall(1.0)]);
            for _ in 0..20 {
                w.run(&gpu, &[], &[], 30);
            }
            w.push(&gpu, 0, [f, 0.0, 0.0]);
            // (v_mid, drag) pairs from finite-differenced 3-step samples.
            // Tall bodies launch hard (v² drag is near zero at rest), so a
            // 15-step cadence jumps whole 1 m/s bins between reads.
            let mut pairs: Vec<(f64, f64)> = Vec::new();
            let mut prev = 0.0f64;
            let dt = 3.0 / 120.0; // 3 steps at 120 Hz
            for _ in 0..200 {
                w.run(&gpu, &[], &[], 3);
                let t = w.things(&gpu)[0];
                if t.at[0] > 12.0 {
                    break;
                }
                let v = t.speed[0].hypot(t.speed[1]) as f64;
                let a = (v - prev) / dt;
                let vmid = (v + prev) / 2.0;
                prev = v;
                pairs.push((vmid, f as f64 - MASS * a));
            }
            assert_eq!(m0, w.mass(&gpu), "{f} N run must conserve mass");
            let mut bins = vec![(0.0f64, 0u32); 4];
            for (v, d) in &pairs {
                let b = (*v as usize).min(3);
                bins[b].0 += *d;
                bins[b].1 += 1;
            }
            let curve: Vec<(f64, f64)> = bins
                .iter()
                .enumerate()
                .map(|(i, (s, n))| (i as f64 + 0.5, if *n > 0 { s / *n as f64 } else { f64::NAN }))
                .collect();
            println!(
                "{f} N drag bins (v_mid: mean drag): {}",
                curve.iter().map(|(v, d)| format!("{v:.1}: {d:.0} N")).collect::<Vec<_>>().join(", ")
            );
            curves.push(curve);
        }
        // The 2000 N run can cross the 0–1 m/s bin in under one 15-step
        // sample; empty bins read NaN and are skipped, not filled.
        for (r, curve) in curves.iter().enumerate() {
            let full: Vec<(f64, f64)> = curve.iter().filter(|(_, d)| d.is_finite()).cloned().collect();
            assert!(full.len() >= 3, "run {r}: need populated bins, got {curve:.0?}");
            for (_, d) in &full {
                assert!(*d > 0.0, "run {r}: drag must oppose motion, got {full:.0?}");
            }
            for i in 1..full.len() {
                assert!(full[i].1 > full[i - 1].1, "run {r}: drag must grow with speed: {full:.0?}");
            }
        }
        // Collapse: both runs must see the same water at the same speed.
        for i in 0..4 {
            let (a, b) = (curves[0][i].1, curves[1][i].1);
            if !a.is_finite() || !b.is_finite() {
                continue;
            }
            let ratio = (a / b).max(b / a);
            assert!(ratio < 2.5, "bin {i}: 1000 N sees {a:.0} N but 2000 N sees {b:.0} N");
        }
    }
}

#[cfg(test)]
mod fracture_tests {
    use super::*;
    const GN: u32 = 64;
    /// ICE heat per unit water, `matter.wgsl:86`: full freeze of a 2 m
    /// column needs WARM = −3.34 × water units. Seeded directly via
    /// `Edit.warm` — pre-frozen pool, no waiting on air cooling (air is also
    /// set below zero so it stays frozen).
    const ICE_HEAT: f64 = 3.34;
    fn frozen_pool(gpu: &Gpu) -> (Params, World, i128) {
        let (mut p, cols, floors) = deep_pool(GN, GN);
        p.air_c = -5.0;
        let water_units = cols[0].h[WATER] as f64;
        let list: Vec<Edit> = (0..GN * GN)
            .map(|c| {
                let mut e = Edit::new(c);
                e.warm = -(ICE_HEAT * water_units) as i32;
                e
            })
            .collect();
        let w = World::raised(gpu, p, &floors, &cols);
        let e = w.edits(gpu, &list);
        w.run(gpu, &[&e], &[], 60);
        let m0 = w.mass(gpu);
        (p, w, m0)
    }

    /// §12 fragile layer over liquid: a frozen pool top must carry a light
    /// crate like a solid plate, then fail under load. Tall bodies displace
    /// water under a rigid lid, so breakthrough is violent: the crate is
    /// ejected upward (400 kg ends perched at 2.97, frozen in — see below)
    /// before settling into rubble/refrozen support. Support, fracture and
    /// the aftermath all come out of the same contact solve, no scripted
    /// breakthrough. One crate per world so failures don't couple.
    #[test]
    fn ice_sheet_holds_then_breaks() {
        let gpu = Gpu::new();
        let mut heights = Vec::new();
        for &m in &[80.0f32, 200.0, 400.0, 800.0] {
            let (_, mut w, m0) = frozen_pool(&gpu);
            w.place(&gpu, &[Thing::new([8.0, 8.0], 2.02, [0.4, 0.4], m).tall(1.0)]);
            let mut traj = Vec::new();
            for i in 0..80 {
                w.run(&gpu, &[], &[], 30);
                if i % 4 == 3 {
                    traj.push(w.things(&gpu)[0].height());
                }
            }
            let t = w.things(&gpu)[0];
            assert_eq!(m0, w.mass(&gpu), "{m} kg run must conserve mass");
            // Mean WARM in the 5×5 around the crate: still frozen (negative)
            // or failed/thawed? Full freeze seeded at −3.34 × water units.
            let held = w.held(&gpu);
            let (cx, cy) = (32i32, 32i32);
            let mut qw = 0i64;
            let mut nqw = 0i64;
            for dy in -2..=2 {
                for dx in -2..=2 {
                    qw += held[((cy + dy) as u32 * GN + (cx + dx) as u32) as usize][WARM] as i64;
                    nqw += 1;
                }
            }
            println!(
                "{m} kg on ice: underside {:.3} m, traj {}..., 5×5 mean WARM {}",
                t.height(),
                traj.iter().map(|h| format!("{h:.2}")).collect::<Vec<_>>().join(" "),
                qw / nqw.max(1)
            );
            heights.push(t.height());
        }
        // Light ones ride the plate. The heavy ones break through, get
        // ejected, and end frozen into the ice: 400 kg perched at 2.97 m,
        // 800 kg converged to a 1.50 m hang after bouncing 1.1–3.0 m. How
        // far is not ordered by weight; the end states are stable and
        // deterministic, so they are pinned, with the ejection mechanism
        // (ice-jacking vs spring-launch artifact) flagged for the engine.
        assert!((heights[0] - 2.0).abs() < 0.02, "80 kg must ride the plate: {heights:.3?}");
        assert!((heights[1] - 2.0).abs() < 0.02, "200 kg must ride the plate: {heights:.3?}");
        assert!((heights[2] - 2.97).abs() < 0.25, "400 kg must end frozen in high: {heights:.3?}");
        assert!((heights[3] - 1.50).abs() < 0.25, "800 kg must converge to a hang: {heights:.3?}");
    }

    // The jump-window mechanism now lives in the engine suite as
    // `known_fault_breakthrough_teleports_by_hidden_sag` (ignored until the
    // contact stops keeping the sag): per-step anchor/teleport/give trace
    // showed z 0.334 → 3.027 in 10 steps while falling, then a 3.5 m sag
    // holding the weight with the anchor buried — see the findings doc.
}

#[cfg(test)]
mod seiche_tests {
    use super::*;
    const WX: u32 = 128;
    const HX: u32 = 64;
    const GDXF: f64 = 0.25;
    /// Longitudinal seiche in a 32 × 16 m, 2 m deep flat pool against the
    /// shallow-water fundamental T1 = 2L / sqrt(g·h) = 14.45 s. The tilt is
    /// built into the initial columns (+0.25 m over the left quarter,
    /// −0.25 m over the right), so release is exact and mass is conserved
    /// by construction — no edits, no bodies, no forcing.
    #[test]
    fn seiche_period_matches_shallow_water() {
        let gpu = Gpu::new();
        let (p, mut cols, floors) = deep_pool(WX, HX);
        let up = units(0.25);
        for y in 0..HX {
            for x in 0..WX {
                let i = (y * WX + x) as usize;
                if x < WX / 4 {
                    cols[i].h[WATER] += up;
                } else if x >= 3 * WX / 4 {
                    cols[i].h[WATER] -= up;
                }
            }
        }
        let w = World::raised(&gpu, p, &floors, &cols);
        let m0 = w.mass(&gpu);
        // Surface at the right-wall antinode, every 30 steps for 9000 steps
        // (~5 fundamental periods). The release transient (collapsing tilt,
        // higher modes) takes ~2 swings to settle into the standing wave,
        // so the period comes from the LAST two up-crossings.
        let probe = (HX / 2 * WX + (WX - 2)) as usize;
        let mut surf = Vec::new();
        for _ in 0..300 {
            w.run(&gpu, &[], &[], 30);
            let c = w.columns(&gpu)[probe];
            surf.push(metres(c.rock + c.h.iter().sum::<i32>()));
        }
        assert_eq!(m0, w.mass(&gpu), "seiche must conserve mass");
        // 11-point smoothing plus a minimum 20-sample (5 s) gap: kills the
        // paired crossings from fast ripple riding the fundamental.
        let sm: Vec<f64> = surf
            .windows(11)
            .map(|s| s.iter().sum::<f64>() / 11.0 - 2.0)
            .collect();
        let mut cross = Vec::new();
        for i in 1..sm.len() {
            if sm[i - 1] < 0.0 && sm[i] >= 0.0 && cross.last().is_none_or(|&l| i - l >= 20) {
                cross.push(i);
            }
        }
        assert!(cross.len() >= 4, "need settled periods, crossings at {cross:?}");
        let step_s = 30.0 / 120.0;
        let n = cross.len();
        let t1 = (cross[n - 1] - cross[n - 2]) as f64 * step_s;
        let theory = 2.0 * (WX as f64 * GDXF) / (9.81f64 * 2.0).sqrt();
        // Damping check (reported, not asserted): peak |level| in the first
        // vs the last full swing.
        let amp = |a: usize, b: usize| sm[a..b].iter().map(|v| v.abs()).fold(0.0f64, f64::max);
        println!(
            "seiche crossings at {cross:?}; T1 {t1:.2} s vs shallow-water {theory:.2} s; amplitude first/last {:.3}/{:.3} m",
            amp(cross[0], cross[1]),
            amp(cross[n - 2], cross[n - 1])
        );
        assert!((t1 / theory - 1.0).abs() < 0.20, "T1 {t1:.2} s should match {theory:.2} s within 20%");
    }
}

#[cfg(test)]
mod swim_tests {
    use super::*;
    /// Drop the crate mid-lake, shove, then let go: print how water treats
    /// speed and height vs the lakebed. First run informs; asserts lock it in.
    #[test]
    fn swim_probe() {
        let gpu = Gpu::new();
        let (p, cols, floors, _top, vent) = build_world();
        let mut w = World::raised(&gpu, p, &floors, &cols);
        let feed: Vec<Edit> = vent.iter().map(|&c| Edit::new(c).with(LAVA, 0.0005)).collect();
        let vent_edits = w.edits(&gpu, &feed);
        let (lx, ly) = (25.0f32, 12.0f32);
        let ci = ((ly / DX as f32) as u32 * N + (lx / DX as f32) as u32) as usize;
        let c = cols[ci];
        let water_d = metres(c.h[WATER]);
        let bed: i32 = c.rock + c.h.iter().enumerate().filter(|(k, _)| *k != WATER).map(|(_, h)| h).sum::<i32>();
        let (bed_m, top) = (metres(bed), metres(c.rock + c.h.iter().sum::<i32>()));
        println!("lake centre: water {water_d:.2} m over bed {bed_m:.2} m, top {top:.2} m");
        w.place(&gpu, &[Thing::new([lx, ly], top, [0.4, 0.4], 80.0).tall(1.0)]);
        w.push(&gpu, 0, [500.0, 0.0, 0.0]);
        for b in 1..=8 {
            w.run(&gpu, &[], &[&vent_edits], 30);
            let t = w.things(&gpu)[0];
            println!("push t={:.2}s v={:.2} h={:.2} (floats {:.2} over bed)", b as f32 * 0.25, t.speed[0].hypot(t.speed[1]), t.height(), t.height() - bed_m);
        }
        w.push(&gpu, 0, [0.0, 0.0, 0.0]);
        for b in 1..=8 {
            w.run(&gpu, &[], &[&vent_edits], 30);
            let t = w.things(&gpu)[0];
            println!("glide t={:.2}s v={:.2}", b as f32 * 0.25, t.speed[0].hypot(t.speed[1]));
        }
        assert!(water_d > 0.6, "lake must float a 0.5 m draft, got {water_d:.2} m of water");
    }
}

#[cfg(test)]
mod projection_tests {
    use super::*;
    /// Copy a texture back to host RGB bytes: texture -> staging -> mapped read.
    fn grab(gpu: &Gpu, target: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
        let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("staging"), size: (w * h * 4) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false,
        });
        let read = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("read"), size: (w * h * 4) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
        });
        let mut e = gpu.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: target, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &staging, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) } },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        e.copy_buffer_to_buffer(&staging, 0, &read, 0, (w * h * 4) as u64);
        gpu.queue.submit([e.finish()]);
        read.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        gpu.device.poll(wgpu::Maintain::Wait);
        let px4: Vec<u8> = read.slice(..).get_mapped_range().to_vec();
        read.unmap();
        px4.chunks(4).flat_map(|c| [c[0], c[1], c[2]]).collect()
    }

    /// Lean keeps frames orthonormal and is identity on flat ground.
    #[test]
    fn lean_stays_orthonormal() {
        for n in [[0.0f32, 1.0, 0.0], [0.3, 0.9, 0.2], [-0.5, 0.7, -0.4]] {
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            let n = [n[0] / l, n[1] / l, n[2] / l];
            let m = lean(n, 0.5);
            // Columns must stay unit and mutually perpendicular.
            let col = |j: usize| [m[j * 4], m[j * 4 + 1], m[j * 4 + 2]];
            for j in 0..3usize {
                let c = col(j);
                let len = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
                assert!((len - 1.0).abs() < 1e-5, "column {j} unit, got {len}");
                for k in (j + 1)..3 {
                    let d = col(k);
                    let dot = c[0] * d[0] + c[1] * d[1] + c[2] * d[2];
                    assert!(dot.abs() < 1e-5, "columns {j},{k} perpendicular, got {dot}");
                }
            }
        }
        let id = lean([0.0, 1.0, 0.0], 0.5);
        for (i, v) in id.iter().enumerate() {
            let want = if i % 5 == 0 { 1.0 } else { 0.0 };
            assert!((v - want).abs() < 1e-6, "flat ground leans nowhere");
        }
    }

    /// A point above the look target must land at positive NDC Y (which the
    /// framebuffer readback shows at the top of the screen), and depth must
    /// stay inside [0, 1]. Guards the upside-down regression.
    #[test]
    fn up_is_top_and_depth_in_range() {
        let vp = mat_mul(
            &perspective(1.0, 1.0, 0.1, 200.0),
            &look_at([0.0, 5.0, 5.0], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        );
        let proj = |p: [f32; 4]| {
            let o: [f32; 4] = [0, 1, 2, 3].map(|i| vp[i] * p[0] + vp[i + 4] * p[1] + vp[i + 8] * p[2] + vp[i + 12] * p[3]);
            [o[0] / o[3], o[1] / o[3], o[2] / o[3]]
        };
        let above = proj([0.0, 1.0, 0.0, 1.0]);
        let below = proj([0.0, -1.0, 0.0, 1.0]);
        assert!(above[1] > 0.0 && below[1] < 0.0, "up must map to +NDC Y: {above:?} vs {below:?}");
        assert!((0.0..=1.0).contains(&above[2]), "depth in range: {above:?}");
    }

    /// Render one frame exactly like the game does at spawn, read the pixels
    /// back, and check the composition: player near the centre, ground below
    /// the horizon, sky above it. Fails with numbers, not screenshots.
    #[test]
    fn spawn_frame_composition() {
        const TW: u32 = 640;
        const TH: u32 = 480;
        let gpu = Gpu::new();
        let (p, cols, floors, top, _vent) = build_world();
        let _world_size = (p, floors);
        let fmt = wgpu::TextureFormat::Rgba8Unorm;
        let module = gpu.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("test"), source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("vp"), size: 80,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
        });
        let layout = gpu.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("vp"), entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: Some(80.try_into().unwrap()) },
                count: None,
            }],
        });
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vp"), layout: &layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        let pipe_layout = gpu.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("t"), bind_group_layouts: &[&layout], push_constant_ranges: &[],
        });
        let vlayout = wgpu::VertexBufferLayout {
            array_stride: 36, step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 12, shader_location: 1 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 24, shader_location: 2 },
            ],
        };
        let pipe = gpu.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("t"), layout: Some(&pipe_layout),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), buffers: &[vlayout], compilation_options: Default::default() },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus, depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState { front: wgpu::StencilFaceState::IGNORE, back: wgpu::StencilFaceState::IGNORE, read_mask: 0, write_mask: 0 },
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module, entry_point: Some("fs"), compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: fmt, blend: Some(wgpu::BlendState::REPLACE), write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview: None, cache: None,
        });
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("shot"), size: wgpu::Extent3d { width: TW, height: TH, depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
            format: fmt, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[],
        });
        let depth = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("shot depth"), size: wgpu::Extent3d { width: TW, height: TH, depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth24Plus, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[],
        });
        // Same scene the game opens with: spawn pad, walker, follow camera.
        let tv = terrain_verts(&cols);
        let ti = terrain_indices();
        let tvb = gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("tv"), contents: bytemuck::cast_slice(&tv),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        let tib = gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ti"), contents: bytemuck::cast_slice(&ti), usage: wgpu::BufferUsages::INDEX,
        });
        let (cv, ci) = cube_verts();
        let cvb = gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("cv"), contents: bytemuck::cast_slice(&cv),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        let cib = gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ci"), contents: bytemuck::cast_slice(&ci), usage: wgpu::BufferUsages::INDEX,
        });
        let (tx, tyy, th) = (SPAWN[0], SPAWN[1], top as f32);
        let yaw = 0.8f32;
        let (cy, sy) = (yaw.cos(), yaw.sin());
        let dist = 9.0f32;
        let pitch = 0.85f32;
        let eye = [tx + dist * pitch.cos() * cy, th + 0.4 + dist * pitch.sin(), tyy + dist * pitch.cos() * sy];
        let vp = mat_mul(
            &perspective(1.0, TW as f32 / TH as f32, 0.1, 200.0),
            &look_at(eye, [tx, th + 0.4, tyy], [0.0, 1.0, 0.0]),
        );
        gpu.queue.write_buffer(&uniform, 0, bytemuck::cast_slice(&vp));
        let walk = mat_mul(&translation([tx, th, tyy]), &scale_yaw([1.0, 1.0, 1.0], yaw + std::f32::consts::PI));
        let vw = mat_mul(&vp, &walk);
        let view = target.create_view(&Default::default());
        let dview = depth.create_view(&Default::default());
        // Frame 1: walker alone on clear. Every non-sky pixel is the walker,
        // so no colour matching is needed to prove it renders centred.
        gpu.queue.write_buffer(&uniform, 0, bytemuck::cast_slice(&vw));
        {
            let mut e = gpu.device.create_command_encoder(&Default::default());
            let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shot walker"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view, resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.02, g: 0.03, b: 0.05, a: 1.0 }), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &dview,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None, occlusion_query_set: None,
            });
            pass.set_pipeline(&pipe);
            pass.set_bind_group(0, &bind, &[]);
            pass.set_vertex_buffer(0, cvb.slice(..));
            pass.set_index_buffer(cib.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..ci.len() as u32, 0, 0..1);
            drop(pass);
            gpu.queue.submit([e.finish()]);
        }
        let wpx = grab(&gpu, &target, TW, TH);
        {
            let (mut n, mut sx, mut syy) = (0u32, 0u64, 0u64);
            for y in 0..TH {
                for x in (0..TW).step_by(4) {
                    let i = ((y * TW + x) * 3) as usize;
                    let c = [wpx[i] as f32 / 255.0, wpx[i + 1] as f32 / 255.0, wpx[i + 2] as f32 / 255.0];
                    if !(c[0] < 0.09 && c[1] < 0.09 && c[2] < 0.12) {
                        n += 1;
                        sx += x as u64;
                        syy += y as u64;
                    }
                }
            }
            let (cx, cyy) = (sx as f32 / n.max(1) as f32, syy as f32 / n.max(1) as f32);
            println!("walker alone: {n} px at ({cx:.0},{cyy:.0})");
            assert!(n > 50, "walker must render, got {n} pixels");
            assert!((220.0..=420.0).contains(&cx) && (140.0..=340.0).contains(&cyy), "walker centred, got ({cx:.0},{cyy:.0})");
        }
        // Frame 2: terrain alone. Sky belongs above the horizon.
        gpu.queue.write_buffer(&uniform, 0, bytemuck::cast_slice(&vp));
        {
            let mut e = gpu.device.create_command_encoder(&Default::default());
            let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shot terrain"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view, resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.02, g: 0.03, b: 0.05, a: 1.0 }), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &dview,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None, occlusion_query_set: None,
            });
            pass.set_pipeline(&pipe);
            pass.set_bind_group(0, &bind, &[]);
            pass.set_vertex_buffer(0, tvb.slice(..));
            pass.set_index_buffer(tib.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..ti.len() as u32, 0, 0..1);
            drop(pass);
            gpu.queue.submit([e.finish()]);
        }
        // RGB dump for eyeballing: screenshot/test-shot.png (crate root = CWD).
        let px: Vec<u8> = grab(&gpu, &target, TW, TH);
        std::fs::create_dir_all("screenshot").unwrap();
        image::RgbImage::from_raw(TW, TH, px.clone()).unwrap().save("screenshot/test-shot.png").unwrap();
        let at = |x: u32, y: u32| {
            let i = ((y * TW + x) * 3) as usize;
            [px[i] as f32 / 255.0, px[i + 1] as f32 / 255.0, px[i + 2] as f32 / 255.0]
        };
        let is_sky = |c: [f32; 3]| c[0] < 0.09 && c[1] < 0.09 && c[2] < 0.12;
        let (mut sky_top, mut sky_bot, mut nonsky) = (0u32, 0u32, 0u32);
        for y in 0..TH {
            for x in (0..TW).step_by(4) {
                let sky = is_sky(at(x, y));
                if y < 80 && sky {
                    sky_top += 1;
                }
                if y >= TH - 80 && sky {
                    sky_bot += 1;
                }
                if !sky {
                    nonsky += 1;
                }
            }
        }
        println!("terrain: sky top {sky_top} vs bottom {sky_bot}, ground samples {nonsky}");
        assert!(nonsky > 30000, "ground must fill most of the frame, got {nonsky} samples");
        assert!(sky_top > sky_bot, "sky belongs above the horizon, top {sky_top} vs bottom {sky_bot}");
    }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
    [v[0] / l, v[1] / l, v[2] / l]
}

fn look_at(eye: [f32; 3], target: [f32; 3], up: [f32; 3]) -> [f32; 16] {
    let z = norm(sub(eye, target));
    let x = norm(cross(up, z));
    let y = cross(z, x);
    [x[0], y[0], z[0], 0.0, x[1], y[1], z[1], 0.0, x[2], y[2], z[2], 0.0,
     -(x[0] * eye[0] + x[1] * eye[1] + x[2] * eye[2]),
     -(y[0] * eye[0] + y[1] * eye[1] + y[2] * eye[2]),
     -(z[0] * eye[0] + z[1] * eye[1] + z[2] * eye[2]), 1.0]
}

fn translation(t: [f32; 3]) -> [f32; 16] {
    [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, t[0], t[1], t[2], 1.0]
}

/// Scale, then yaw around world-up (y). Column-major: R_y * S.
fn scale_yaw(s: [f32; 3], yaw: f32) -> [f32; 16] {
    let (c, q) = (yaw.cos(), yaw.sin());
    [s[0] * c, 0.0, -s[0] * q, 0.0, 0.0, s[1], 0.0, 0.0, s[2] * q, 0.0, s[2] * c, 0.0, 0.0, 0.0, 0.0, 1.0]
}

/// Lean the body's up-axis toward a ground normal by a fraction (Rodrigues,
/// column-major). Pure presentation from the measured normal.
fn lean(n: [f32; 3], amt: f32) -> [f32; 16] {
    let up = [0.0, 1.0, 0.0];
    let ax = cross(up, n);
    let s = (ax[0] * ax[0] + ax[1] * ax[1] + ax[2] * ax[2]).sqrt();
    if s < 1e-6 {
        return [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    }
    let (ux, uy, uz) = (ax[0] / s, ax[1] / s, ax[2] / s);
    let ang = (n[1]).clamp(-1.0, 1.0).acos() * amt;
    let (c, q) = (ang.cos(), ang.sin());
    let t = 1.0 - c;
    [t * ux * ux + c, t * ux * uy + q * uz, t * ux * uz - q * uy, 0.0,
     t * ux * uy - q * uz, t * uy * uy + c, t * uy * uz + q * ux, 0.0,
     t * ux * uz + q * uy, t * uy * uz - q * ux, t * uz * uz + c, 0.0,
     0.0, 0.0, 0.0, 1.0]
}

// ---- rendering ----

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vert {
    pos: [f32; 3],
    nrm: [f32; 3],
    col: [f32; 3],
}

const SHADER: &str = r#"
struct U { vp: mat4x4<f32>, eye: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VIn { @location(0) pos: vec3<f32>, @location(1) nrm: vec3<f32>, @location(2) col: vec3<f32> };
struct VOut { @builtin(position) p: vec4<f32>, @location(0) c: vec3<f32>, @location(1) n: vec3<f32>, @location(2) at: vec3<f32>, @location(3) far: f32 };
const DEEP = vec3<f32>(0.03, 0.17, 0.24);
const SKY = vec3<f32>(0.45, 0.62, 0.78);
const ABSORB = vec3<f32>(0.33, 0.068, 0.042);   // of light in water, 1/m: red goes first
@vertex fn vs(v: VIn) -> VOut {
    var o: VOut;
    o.p = u.vp * vec4<f32>(v.pos, 1.0);
    o.c = v.col; o.n = v.nrm; o.at = v.pos; o.far = o.p.w;
    return o;
}
/// What is left of a colour after `far` metres of water, and the glow of the water before it.
fn through(c: vec3<f32>, far: f32) -> vec3<f32> { return c * exp(-ABSORB * far) + DEEP * (1.0 - exp(-0.12 * far)); }
@fragment fn fs(v: VOut) -> @location(0) vec4<f32> {
    let l = normalize(vec3<f32>(0.5, 0.75, 0.35));
    let d = clamp(dot(normalize(v.n), l), 0.35, 1.05);
    return vec4<f32>(select(v.c * d, through(v.c * d, v.far), u.eye.w > 0.5), 1.0);
}
/// The surface of the water, from above and from below. `c.x` is how deep the water is there.
@fragment fn water(v: VOut) -> @location(0) vec4<f32> {
    if v.c.x < 0.01 { discard; }
    let look = normalize(v.at - u.eye.xyz); var n = normalize(v.n);
    if u.eye.w > 0.5 {
        // From below the whole sky lies in a cone of 49 degrees; past it the surface mirrors the deep.
        let up = clamp(dot(look, n), 0.0, 1.0); let bend = 1.33 * 1.33 * (1.0 - up * up);
        let sky = smoothstep(1.05, 0.85, bend);
        return vec4<f32>(through(mix(DEEP * 1.3, SKY, sky), v.far), mix(0.95, 0.6, sky));
    }
    let up = clamp(-dot(look, n), 0.02, 1.0); let mirror = 0.02 + 0.98 * pow(1.0 - up, 5.0);
    let slant = v.c.x / sqrt(1.0 - (1.0 - up * up) / 1.77);      // path of light to the bed, bent
    let murk = 1.0 - exp(-0.35 * slant);
    let sun = normalize(vec3<f32>(0.5, 0.75, 0.35)); let glint = pow(clamp(dot(reflect(look, n), sun), 0.0, 1.0), 200.0);
    let a = mix(murk, 1.0, mirror);
    return vec4<f32>(mix(DEEP * 1.6, SKY, mirror / max(a, 0.01)) + glint, clamp(a + glint, 0.0, 1.0));
}
"#;

/// Paint a column like `matter island`'s top-down pictures, as one flat colour.
fn paint(c: &Column) -> [f32; 3] {
    let m = |u: i32| metres(u) as f32;
    let (mut r, mut g, mut b) = (95.0, 92.0, 95.0);
    let over = |rgb: &mut (f32, f32, f32), ink: [f32; 3], a: f32| {
        rgb.0 += (ink[0] - rgb.0) * a;
        rgb.1 += (ink[1] - rgb.1) * a;
        rgb.2 += (ink[2] - rgb.2) * a;
    };
    let mut rgb = (r, g, b);
    over(&mut rgb, [135.0, 120.0, 110.0], (m(c.h[RUBBLE]) / 0.05).min(1.0));
    over(&mut rgb, [222.0, 196.0, 135.0], (m(c.h[SAND]) / 0.03).min(1.0));
    over(&mut rgb, [98.0, 70.0, 45.0], (m(c.h[MUD]) / 0.03).min(1.0));
    over(&mut rgb, [230.0, 90.0, 25.0], (m(c.h[LAVA]) / 0.02).min(1.0));
    over(&mut rgb, [245.0, 248.0, 255.0], (m(c.h[SNOW]) / 0.05).min(1.0));
    (r, g, b) = rgb;
    [r / 255.0, g / 255.0, b / 255.0]
}

/// Grid mesh over the ground, without the water on it: (N+1)^2 verts, corner heights averaged so the
/// surface reads as one piece. Colours come from the nearest column.
fn terrain_verts(cols: &[Column]) -> Vec<Vert> {
    let w = N as usize;
    let top = |x: usize, y: usize| {
        let x = x.min(w - 1);
        let y = y.min(w - 1);
        let c = &cols[y * w + x];
        metres(c.rock + c.h.iter().sum::<i32>() - c.h[WATER]) as f32
    };
    let mut v = Vec::with_capacity((w + 1) * (w + 1));
    for y in 0..=w {
        for x in 0..=w {
            let h = (top(x, y) + top(x.saturating_sub(1), y) + top(x, y.saturating_sub(1)) + top(x.saturating_sub(1), y.saturating_sub(1))) / 4.0;
            let dx = top(x.min(w - 1), y.min(w - 1)) - top(x.saturating_sub(1), y.min(w - 1));
            let dy = top(x.min(w - 1), y.min(w - 1)) - top(x.min(w - 1), y.saturating_sub(1));
            let n = norm([-dx / DX as f32, -dy / DX as f32, 1.0]);
            let c = &cols[y.min(w - 1) * w + x.min(w - 1)];
            let top_col = paint(c);
            // Steep walls show earthen sides, not topsoil: a dug pit reads as
            // depth, not as a painted dent. Cheap solidity for a heightfield.
            let steep = ((0.72 - n[2]) / 0.3).clamp(0.0, 1.0) * 0.85;
            let side = [0.36, 0.31, 0.27];
            let col = [
                top_col[0] * (1.0 - steep) + side[0] * steep,
                top_col[1] * (1.0 - steep) + side[1] * steep,
                top_col[2] * (1.0 - steep) + side[2] * steep,
            ];
            v.push(Vert { pos: [x as f32 * DX as f32, h, y as f32 * DX as f32], nrm: [n[0], n[2], n[1]], col });
        }
    }
    v
}

/// The surface of the water on the same grid. The colour carries its depth; where there is none it is not drawn.
fn water_verts(cols: &[Column]) -> Vec<Vert> {
    let w = N as usize;
    let mut v = Vec::with_capacity((w + 1) * (w + 1));
    for y in 0..=w {
        for x in 0..=w {
            // Mean level of the wet columns round this corner, and its fall across them.
            let (mut n, mut level, mut deep, mut fall) = (0.0f32, 0.0f32, 0.0f32, [0.0f32; 2]);
            let mut ground = 0.0f32;
            for (a, b) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1)] {
                let c = &cols[(y + b).saturating_sub(1).min(w - 1) * w + (x + a).saturating_sub(1).min(w - 1)];
                let d = metres(c.h[WATER]) as f32;
                let top = metres(c.rock + c.h.iter().sum::<i32>()) as f32;
                ground = ground.max(top - d);
                if d > 0.01 {
                    n += 1.0; level += top; deep += d;
                    fall[0] += if a == 1 { top } else { -top };
                    fall[1] += if b == 1 { top } else { -top };
                }
            }
            let full = n > 3.5;
            let nrm = if full { norm([-fall[0] / (2.0 * DX as f32), 1.0, -fall[1] / (2.0 * DX as f32)]) } else { [0.0, 1.0, 0.0] };
            // At the shore the sheet runs out into the ground at its own level.
            let h = if n > 0.0 { level / n } else { ground };
            v.push(Vert { pos: [x as f32 * DX as f32, h, y as f32 * DX as f32], nrm, col: [deep / 4.0, 0.0, 0.0] });
        }
    }
    v
}

fn terrain_indices() -> Vec<u32> {
    let w = N as usize;
    let mut idx = Vec::with_capacity(w * w * 6);
    for y in 0..w {
        for x in 0..w {
            let a = (y * (w + 1) + x) as u32;
            let b = a + 1;
            let c = a + (w + 1) as u32;
            let d = c + 1;
            idx.extend([a, c, b, b, c, d]);
        }
    }
    idx
}

/// A small walker: body + head + eyes, feet at y=0, facing +x (y-up).
/// Three boxes, no textures — the cheapest thing that reads as a character.
fn cube_verts() -> (Vec<Vert>, Vec<u32>) {
    let mut v = vec![];
    let mut idx = vec![];
    push_box(&mut v, &mut idx, -0.17, 0.17, 0.0, 0.55, -0.13, 0.13, [0.2, 0.6, 0.55]);
    push_box(&mut v, &mut idx, -0.13, 0.13, 0.60, 0.88, -0.12, 0.12, [0.95, 0.78, 0.62]);
    push_box(&mut v, &mut idx, 0.13, 0.15, 0.68, 0.76, -0.06, 0.06, [0.12, 0.1, 0.1]);
    (v, idx)
}


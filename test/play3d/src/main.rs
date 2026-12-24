//! play3d: walk a real engine `Thing` on a live matter `World`, drawn in 3D.
//! Movement, sinking, floating and heat all come from the engine's own laws:
//! the crate is weight on the columns under it (`Thing`, `press()`), pushed
//! with `World::push` and stepped with `World::run`.

use matter::*;
use std::collections::HashSet;
use winit::event::{ElementState, Event, KeyEvent, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};

const N: u32 = 128; // columns per side (multiple of 16); world is N*DX metres
const DX: f64 = 0.25;
const STEPS_PER_FRAME: u32 = 2; // engine dt is 1/120 s: 2 steps per 60 Hz frame
const SPAWN: [f32; 2] = [10.0, 22.0];

/// Island in the spirit of `matter island`: hill, sand ring, mudflat, snow
/// cap, lake, lava vent. Returns params, columns, floors, spawn top, vent cells.
fn build_world() -> (Params, Vec<Column>, Vec<i32>, f64, Vec<u32>) {
    let p = Params::new(N, N, DX as f32);
    let cols: Vec<Column> = (0..N * N)
        .map(|i| {
            let (x, y) = ((i % N) as f64 * DX - 16.0, (i / N) as f64 * DX - 16.0);
            let r = x.hypot(y);
            let mut rock = 1.5 + 5.0 * (-((r / 7.0) * (r / 7.0))).exp()
                + 0.25 * (x * 2.8).sin() * (y * 2.4).cos();
            rock -= (-(((x - 9.0) / 4.0).powi(2) + ((y + 4.0) / 3.0).powi(2))).exp() * 2.0;
            let mut h = [0.0; LAYERS];
            if r > 3.0 && r < 12.0 {
                h[SAND] = 0.8;
            }
            if x > -2.0 && x < 6.0 && y > -8.0 && y < 0.0 {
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
            h[WATER] = (2.0 - top).max(0.0);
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
            if d < 2.5 {
                let i = (y * N + x) as usize;
                cols[i].rock = sh;
                cols[i].h = [0, units(0.3), 0, 0, 0, 0];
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
    Thing::new(SPAWN, top, [0.4, 0.4], 80.0)
}

/// Headless check: build the world, shove the crate, report where it ends up.
fn smoke() {
    let gpu = Gpu::new();
    println!("gpu: {}", gpu.name);
    let (p, cols, floors, top, vent) = build_world();
    let m0 = {
        let w = World::raised(&gpu, p, &floors, &cols);
        w.mass(&gpu)
    };
    let mut w = World::raised(&gpu, p, &floors, &cols);
    w.place(&gpu, &[player_thing(top)]);
    let vent_edits = w.edits(&gpu, &vent.iter().map(|&c| Edit::new(c).with(LAVA, 0.02)).collect::<Vec<_>>());
    w.push(&gpu, 0, [400.0, 0.0, 0.0]);
    w.run(&gpu, &[], &[&vent_edits], 240);
    let t = w.things(&gpu)[0];
    println!(
        "crate after 2 s of 400 N: at ({:.1}, {:.1}), height {:.2} m, speed {:.2} m/s",
        t.at[0], t.at[1], t.height(), t.speed[0].hypot(t.speed[1])
    );
    println!("mass conserved: {} (started {})", w.mass(&gpu), m0);
    println!("tiles awake: {}", w.awake(&gpu));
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
    let f = 1.0 / (fovy / 2.0).tan();
    [f / aspect, 0.0, 0.0, 0.0, 0.0, f, 0.0, 0.0, 0.0, 0.0, (far + near) / (near - far), -1.0, 0.0, 0.0, 2.0 * far * near / (near - far), 0.0]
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

// ---- rendering ----

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vert {
    pos: [f32; 3],
    nrm: [f32; 3],
    col: [f32; 3],
}

const SHADER: &str = r#"
struct U { vp: mat4x4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VIn { @location(0) pos: vec3<f32>, @location(1) nrm: vec3<f32>, @location(2) col: vec3<f32> };
struct VOut { @builtin(position) p: vec4<f32>, @location(0) c: vec3<f32>, @location(1) n: vec3<f32> };
@vertex fn vs(v: VIn) -> VOut {
    var o: VOut;
    o.p = u.vp * vec4<f32>(v.pos, 1.0);
    o.c = v.col; o.n = v.nrm;
    return o;
}
@fragment fn fs(@location(0) c: vec3<f32>, @location(1) n: vec3<f32>) -> @location(0) vec4<f32> {
    let l = normalize(vec3<f32>(0.5, 0.35, 0.75));
    let d = clamp(dot(normalize(n), l), 0.35, 1.05);
    return vec4<f32>(c * d, 1.0);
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
    over(&mut rgb, [40.0, 105.0, 165.0], (m(c.h[WATER]) / 0.5).min(0.85));
    over(&mut rgb, [245.0, 248.0, 255.0], (m(c.h[SNOW]) / 0.05).min(1.0));
    (r, g, b) = rgb;
    [r / 255.0, g / 255.0, b / 255.0]
}

/// Grid mesh over the columns: (N+1)^2 verts, corner heights averaged so the
/// surface reads as one piece. Colours come from the nearest column.
fn terrain_verts(cols: &[Column]) -> Vec<Vert> {
    let w = N as usize;
    let top = |x: usize, y: usize| {
        let x = x.min(w - 1);
        let y = y.min(w - 1);
        let c = &cols[y * w + x];
        metres(c.rock + c.h.iter().sum::<i32>()) as f32
    };
    let mut v = Vec::with_capacity((w + 1) * (w + 1));
    for y in 0..=w {
        for x in 0..=w {
            let h = (top(x, y) + top(x.saturating_sub(1), y) + top(x, y.saturating_sub(1)) + top(x.saturating_sub(1), y.saturating_sub(1))) / 4.0;
            let dx = top(x.min(w - 1), y.min(w - 1)) - top(x.saturating_sub(1), y.min(w - 1));
            let dy = top(x.min(w - 1), y.min(w - 1)) - top(x.min(w - 1), y.saturating_sub(1));
            let n = norm([-dx / DX as f32, -dy / DX as f32, 1.0]);
            let c = &cols[y.min(w - 1) * w + x.min(w - 1)];
            v.push(Vert { pos: [x as f32 * DX as f32, h, y as f32 * DX as f32], nrm: [n[0], n[2], n[1]], col: paint(c) });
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

/// One cube, unit size centred at the origin, for the crate (y-up).
fn cube_verts() -> (Vec<Vert>, Vec<u32>) {
    let corners = [
        [-0.5, -0.5, -0.5], [0.5, -0.5, -0.5], [0.5, 0.5, -0.5], [-0.5, 0.5, -0.5],
        [-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5],
    ];
    // (face verts, normal); winding is irrelevant: the pipeline culls nothing.
    let faces: [([usize; 4], [f32; 3]); 6] = [
        ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
        ([3, 7, 6, 2], [0.0, 1.0, 0.0]),
        ([0, 4, 7, 3], [-1.0, 0.0, 0.0]),
        ([1, 2, 6, 5], [1.0, 0.0, 0.0]),
        ([0, 3, 2, 1], [0.0, 0.0, -1.0]),
        ([4, 5, 6, 7], [0.0, 0.0, 1.0]),
    ];
    let mut v = vec![];
    let mut idx = vec![];
    for (q, n) in faces {
        let base = v.len() as u32;
        for &ci in &q {
            let p = corners[ci];
            v.push(Vert { pos: p, nrm: n, col: [1.0, 0.84, 0.42] });
        }
        idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    (v, idx)
}


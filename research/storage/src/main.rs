//! Lab: one workload, five ways to store it. Every material flows to its neighbours; arrivals and departures change what a column holds.
use matter::Gpu;
use wgpu::util::DeviceExt;
const W: u32 = 2048;
const M: usize = 8;
const HEAD: &str = "
const W = 2048u; const T = 128u;
struct Top { used: atomic<u32>, most: atomic<u32>, pad: vec2<u32> }
@group(0) @binding(0) var<storage, read_write> a: array<i32>;
@group(0) @binding(1) var<storage, read_write> b: array<i32>;
@group(0) @binding(2) var<storage, read_write> ha: array<u32>;   // headers: per tile, or per column
@group(0) @binding(3) var<storage, read_write> hb: array<u32>;
@group(0) @binding(4) var<storage, read_write> top: Top;
var<workgroup> fresh: array<array<i32, 8>, 256>;
var<workgroup> has: atomic<u32>;
var<workgroup> base: u32;
var<workgroup> lens: array<atomic<u32>, 17>;
fn tile(c: vec2<u32>) -> u32 { return (c.y / 16u) * T + c.x / 16u; }
fn loc(c: vec2<u32>) -> u32 { return (c.y % 16u) * 16u + c.x % 16u; }
fn flow(x: i32, y: i32) -> i32 { return (x - y) / 8; }
";
const CORE: &str = "
@compute @workgroup_size(16, 16) fn step(@builtin(workgroup_id) g: vec3<u32>, @builtin(local_invocation_id) l: vec3<u32>, @builtin(local_invocation_index) j: u32) {
    let c = g.xy * 16u + l.xy; let o = load(c); var s = o;
    if c.x + 1u < W { let e = load(c + vec2(1u, 0u)); for (var k = 0u; k < 8u; k++) { s[k] -= flow(o[k], e[k]); } }
    if c.x > 0u { let e = load(c - vec2(1u, 0u)); for (var k = 0u; k < 8u; k++) { s[k] += flow(e[k], o[k]); } }
    if c.y + 1u < W { let e = load(c + vec2(0u, 1u)); for (var k = 0u; k < 8u; k++) { s[k] -= flow(o[k], e[k]); } }
    if c.y > 0u { let e = load(c - vec2(0u, 1u)); for (var k = 0u; k < 8u; k++) { s[k] += flow(e[k], o[k]); } }
    var m = 0u; for (var k = 0u; k < 8u; k++) { m |= select(0u, 1u << k, s[k] != 0); }
    SAVE
}";
fn kinds() -> Vec<(&'static str, String, usize, usize, bool)> {
    // name, code, words per column (capacity), headers, needs allocation
    let put = |load: &str, save: &str| format!("{HEAD}{load}{}", CORE.replace("SAVE", save));
    vec![
    ("fixed slots, together", put("fn load(c: vec2<u32>) -> array<i32, 8> { let i = (c.y * W + c.x) * 8u; return array(a[i], a[i+1u], a[i+2u], a[i+3u], a[i+4u], a[i+5u], a[i+6u], a[i+7u]); }",
        "let i = (c.y * W + c.x) * 8u; for (var k = 0u; k < 8u; k++) { b[i + k] = s[k]; }"), 8, 16384, false),
    ("fixed planes, with notes", put("fn load(c: vec2<u32>) -> array<i32, 8> { let t = tile(c); let m = ha[t]; let i = t * 2048u + loc(c); var r: array<i32, 8>; for (var k = 0u; k < 8u; k++) { if (m >> k & 1u) != 0u { r[k] = a[i + k * 256u]; } } return r; }",
        "if (m & ~atomicLoad(&has)) != 0u { atomicOr(&has, m); } workgroupBarrier(); let all = atomicLoad(&has); let t = tile(c); let i = t * 2048u + loc(c); for (var k = 0u; k < 8u; k++) { if (all >> k & 1u) != 0u { b[i + k * 256u] = s[k]; } } if j == 0u { hb[t] = all; }"), 8, 16384, false),
    ("tile pool, exact planes", put("fn load(c: vec2<u32>) -> array<i32, 8> { let t = tile(c); let h = ha[t]; let m = h & 255u; let i = (h >> 8u) * 256u + loc(c); var r: array<i32, 8>; for (var k = 0u; k < 8u; k++) { if (m >> k & 1u) != 0u { r[k] = a[i + countOneBits(m & ((1u << k) - 1u)) * 256u]; } } return r; }",
        "if (m & ~atomicLoad(&has)) != 0u { atomicOr(&has, m); } workgroupBarrier(); if j == 0u { let n = countOneBits(atomicLoad(&has)); let at = atomicAdd(&top.used, n); base = at; hb[tile(c)] = at << 8u | atomicLoad(&has); } let at = workgroupUniformLoad(&base); let all = atomicLoad(&has); let i = at * 256u + loc(c); for (var k = 0u; k < 8u; k++) { if (all >> k & 1u) != 0u { b[i + countOneBits(all & ((1u << k) - 1u)) * 256u] = s[k]; } }"), 8, 16384, true),
    ("tile pool, classes 1 2 4 8", put("fn load(c: vec2<u32>) -> array<i32, 8> { let t = tile(c); let h = ha[t]; let m = h & 255u; let n = countOneBits(m); var w = 1u; if n > 4u { w = 8u; } else if n > 2u { w = 4u; } else if n > 1u { w = 2u; } let i = (h >> 8u) * 256u + loc(c) * w; var r: array<i32, 8>; for (var k = 0u; k < 8u; k++) { if (m >> k & 1u) != 0u { r[k] = a[i + countOneBits(m & ((1u << k) - 1u))]; } } return r; }",
        "if (m & ~atomicLoad(&has)) != 0u { atomicOr(&has, m); } workgroupBarrier(); let all = atomicLoad(&has); let n = countOneBits(all); var w = 1u; if n > 4u { w = 8u; } else if n > 2u { w = 4u; } else if n > 1u { w = 2u; } if j == 0u { let at = atomicAdd(&top.used, w); base = at; hb[tile(c)] = at << 8u | all; } let at = workgroupUniformLoad(&base); let i = at * 256u + loc(c) * w; for (var k = 0u; k < 8u; k++) { if (all >> k & 1u) != 0u { b[i + countOneBits(all & ((1u << k) - 1u))] = s[k]; } }"), 8, 16384, true),
    ("packed columns", put("fn load(c: vec2<u32>) -> array<i32, 8> { let h = ha[c.y * W + c.x]; let m = h & 255u; let i = h >> 8u; var r: array<i32, 8>; for (var k = 0u; k < 8u; k++) { if (m >> k & 1u) != 0u { r[k] = a[i + countOneBits(m & ((1u << k) - 1u))]; } } return r; }",
        "atomicAdd(&lens[l.y], countOneBits(m)); fresh[j][0] = i32(m); workgroupBarrier(); if j == 0u { var n = 0u; for (var y = 0u; y < 16u; y++) { let q = atomicLoad(&lens[y]); atomicStore(&lens[y], n); n += q; } base = atomicAdd(&top.used, n); } var i = workgroupUniformLoad(&base) + atomicLoad(&lens[l.y]); for (var x = 0u; x < l.x; x++) { i += countOneBits(u32(fresh[l.y * 16u + x][0])); } hb[c.y * W + c.x] = i << 8u | m; for (var k = 0u; k < 8u; k++) { if (m >> k & 1u) != 0u { b[i + countOneBits(m & ((1u << k) - 1u))] = s[k]; } }"), 8, 1 << 22, true),
    ]
}
/// Island-like: water beside land, a little of everything else in patches. `spread` 0 keeps every tile's mix alike.
fn start() -> Vec<[i32; M]> {
    (0..W * W)
        .map(|i| {
            let (x, y) = ((i % W) as f64, (i / W) as f64);
            let mut h = [0; M];
            let r = ((x % 256.0 - 128.0).hypot(y % 256.0 - 128.0)) / 4.0;
            if r > 17.0 {
                h[1] = 800_000;
            }
            if r > 20.0 {
                h[4] = (r * 30_000.0) as i32;
            }
            if r < 11.0 && r > 2.0 {
                h[5] = 600_000;
            }
            if y % 256.0 > 184.0 && r < 24.0 {
                h[2] = 300_000;
            }
            if r < 6.0 {
                h[3] = 900_000;
            }
            if (x % 256.0) < 40.0 && (y % 256.0) < 40.0 {
                h[7] = 500_000;
            }
            h
        })
        .collect()
}
pub fn go(gpu: &Gpu) {
    let d = &gpu.device;
    let cells = (W * W) as usize;
    let first = start();
    let mass: i64 = first.iter().flatten().map(|&v| v as i64).sum();
    let mut want = None;
    for (name, code, words, heads, pooled) in kinds() {
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST;
        let (mut data, mut head, mut used) = (vec![0i32; cells * words], vec![0u32; heads], 0usize);
        let lay = |data: &mut Vec<i32>, head: &mut Vec<u32>, used: &mut usize| {
            for t in 0..16384usize {
                let at = |j: usize| (t / 128 * 16 + j / 16) * W as usize + t % 128 * 16 + j % 16;
                let m = (0..256).fold(0u32, |m, j| (0..M).fold(m, |m, k| m | ((first[at(j)][k] != 0) as u32) << k));
                let n = m.count_ones() as usize;
                let w = n.max(1).next_power_of_two();
                let list: Vec<usize> = (0..M).filter(|k| m >> k & 1 == 1).collect();
                match name {
                    "fixed slots, together" => {
                        for j in 0..256 {
                            for k in 0..M {
                                data[at(j) * 8 + k] = first[at(j)][k];
                            }
                        }
                    }
                    "fixed planes, with notes" => {
                        head[t] = m;
                        for j in 0..256 {
                            for k in 0..M {
                                data[t * 2048 + k * 256 + j] = first[at(j)][k];
                            }
                        }
                    }
                    "tile pool, exact planes" => {
                        head[t] = (*used as u32) << 8 | m;
                        for j in 0..256 {
                            for (r, k) in list.iter().enumerate() {
                                data[(*used + r) * 256 + j] = first[at(j)][*k];
                            }
                        }
                        *used += n;
                    }
                    "tile pool, classes 1 2 4 8" => {
                        head[t] = (*used as u32) << 8 | m;
                        for j in 0..256 {
                            for (r, k) in list.iter().enumerate() {
                                data[*used * 256 + j * w + r] = first[at(j)][*k];
                            }
                        }
                        *used += w;
                    }
                    _ => {
                        for j in 0..256 {
                            let h = first[at(j)];
                            let m = (0..M).fold(0u32, |m, k| m | ((h[k] != 0) as u32) << k);
                            head[at(j)] = (*used as u32) << 8 | m;
                            for k in 0..M {
                                if h[k] != 0 {
                                    data[*used] = h[k];
                                    *used += 1;
                                }
                            }
                        }
                    }
                }
            }
        };
        lay(&mut data, &mut head, &mut used);
        let buf = |x: &[u8]| d.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: x, usage });
        let (a, b, ha, hb, top) = (
            buf(bytemuck::cast_slice(&data)),
            buf(bytemuck::cast_slice(&vec![0i32; data.len()])),
            buf(bytemuck::cast_slice(&head)),
            buf(bytemuck::cast_slice(&head)),
            buf(&[0; 16]),
        );
        let m = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(unroll(code).into()),
        });
        let e = |i: u32| wgpu::BindGroupLayoutEntry {
            binding: i,
            visibility: wgpu::ShaderStages::COMPUTE,
            count: None,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        };
        let gl = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &(0..5).map(e).collect::<Vec<_>>(),
        });
        let pl = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&gl],
            push_constant_ranges: &[],
        });
        let p = d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: Some(&pl),
            module: &m,
            entry_point: Some("step"),
            compilation_options: Default::default(),
            cache: None,
        });
        let bind = |l: [&wgpu::Buffer; 5]| {
            d.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &gl,
                entries: &l
                    .iter()
                    .enumerate()
                    .map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() })
                    .collect::<Vec<_>>(),
            })
        };
        let sets = [bind([&a, &b, &ha, &hb, &top]), bind([&b, &a, &hb, &ha, &top])];
        let n = 300u32;
        let set = d.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: 2 * n });
        let to = d.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: n as u64 * 16,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        for i in 0..n {
            let mut c = d.create_command_encoder(&Default::default());
            c.clear_buffer(&top, 0, None);
            {
                let mut q = c.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: None,
                    timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                        query_set: &set,
                        beginning_of_pass_write_index: Some(2 * i),
                        end_of_pass_write_index: Some(2 * i + 1),
                    }),
                });
                q.set_pipeline(&p);
                q.set_bind_group(0, &sets[i as usize % 2], &[]);
                q.dispatch_workgroups(128, 128, 1);
            }
            gpu.queue.submit([c.finish()]);
        }
        let mut c = d.create_command_encoder(&Default::default());
        c.resolve_query_set(&set, 0..2 * n, &to, 0);
        gpu.queue.submit([c.finish()]);
        let t: Vec<u64> = gpu.read(&to);
        let mut v: Vec<f64> =
            t.chunks(2).map(|t| (t[1] - t[0]) as f64 * gpu.queue.get_timestamp_period() as f64 * 1e-6).collect();
        v.sort_by(f64::total_cmp);
        // Back to plain columns. n is even, so the answer is in a.
        let (data, head, tops): (Vec<i32>, Vec<u32>, Vec<u32>) = (gpu.read(&a), gpu.read(&ha), gpu.read(&top));
        let mut end = vec![[0i32; M]; cells];
        for (i, out) in end.iter_mut().enumerate() {
            let (x, y) = (i % W as usize, i / W as usize);
            let (t, j) = (y / 16 * 128 + x / 16, y % 16 * 16 + x % 16);
            for k in 0..M {
                let rank = |m: u32| (m & ((1 << k) - 1)).count_ones() as usize;
                let on = |m: u32| m >> k & 1 == 1;
                out[k] = match name {
                    "fixed slots, together" => data[i * 8 + k],
                    "fixed planes, with notes" => {
                        if on(head[t]) {
                            data[t * 2048 + k * 256 + j]
                        } else {
                            0
                        }
                    }
                    "tile pool, exact planes" => {
                        if on(head[t] & 255) {
                            data[((head[t] >> 8) as usize + rank(head[t] & 255)) * 256 + j]
                        } else {
                            0
                        }
                    }
                    "tile pool, classes 1 2 4 8" => {
                        if on(head[t] & 255) {
                            let w = (head[t] & 255).count_ones().next_power_of_two() as usize;
                            data[(head[t] >> 8) as usize * 256 + j * w + rank(head[t] & 255)]
                        } else {
                            0
                        }
                    }
                    _ => {
                        if on(head[i] & 255) {
                            data[(head[i] >> 8) as usize + rank(head[i] & 255)]
                        } else {
                            0
                        }
                    }
                };
            }
        }
        let same = want.get_or_insert_with(|| end.clone()) == &end;
        let off = end.iter().flatten().map(|&v| v as i64).sum::<i64>() - mass;
        let unit = if name == "packed columns" { 4.0 } else { 1024.0 };
        let bytes = if pooled { tops[0] as f64 * unit / cells as f64 } else { 32.0 };
        println!(
            "{name:28} {:.3} / {:.3} / {:.3} / {:.3} / {:.3} ms   {bytes:.1} B a column   same end: {same}, mass off by {off}",
            v[15], v[150], v[285], v[297], v[299]
        );
    }
    let e = want.unwrap();
    let mut n = [0; 9];
    for c in &e {
        n[c.iter().filter(|&&v| v != 0).count()] += 1;
    }
    println!("materials in a column at the end, 0..8: {n:?}");
}
/// Writes out every loop over k.
fn unroll(mut s: String) -> String {
    let key = "for (var k = 0u; k < 8u; k++) {";
    while let Some(a) = s.find(key) {
        let from = a + key.len();
        let (mut deep, mut i) = (1, from);
        let b = s.as_bytes();
        while deep > 0 {
            deep += match b[i] {
                b'{' => 1,
                b'}' => -1,
                _ => 0,
            };
            i += 1;
        }
        let body = s[from..i - 1].to_string();
        let mut all = String::new();
        for k in 0..8 {
            let mut t = String::from("{");
            let c: Vec<char> = body.chars().collect();
            for (j, ch) in c.iter().enumerate() {
                let word = |x: Option<&char>| x.map_or(false, |x| x.is_alphanumeric() || *x == '_');
                if *ch == 'k' && !word(if j > 0 { c.get(j - 1) } else { None }) && !word(c.get(j + 1)) {
                    t += &format!("{k}u");
                } else {
                    t.push(*ch);
                }
            }
            all += &t;
            all += "}\n";
        }
        s.replace_range(a..i, &all);
    }
    s
}

fn main() {
    go(&Gpu::new())
}

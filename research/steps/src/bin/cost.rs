//! What a step costs beyond the matter it moves: a world of water, with ever fewer tiles awake. And one sweep of a pressure
//! solve, the smallest thing an implicit step would repeat. GPU times, median of 60, in ms.
use matter::*;
const N: u32 = 1024;
fn median(mut v: Vec<f64>) -> f64 { v.sort_by(f64::total_cmp); v[v.len() / 2] }
fn main() {
    let gpu = Gpu::new(); println!("{}", gpu.name);
    for part in [0.0, 0.0156, 0.0625, 0.25, 0.5, 0.75, 0.875, 1.0] {
        let p = Params::new(N, N, 0.25); let wet = (N as f64 * part) as usize;
        // Water waves on the left, bare rock on the right. Rows of tiles without water sleep.
        let cols: Vec<Column> = (0..(N * N) as usize).map(|i| { let (x, y) = (i % N as usize, i / N as usize); let mut h = [0; LAYERS]; if y < wet { h[WATER] = units(2.0 + 0.1 * (x as f64 * 0.05).sin() * (y as f64 * 0.05).cos()); } Column { rock: units(if y < wet { 1.0 } else { 5.0 }), h, kind: 0 } }).collect();
        let w = World::new(&gpu, p, &cols); w.run(&gpu, &[], &[], 200); gpu.wait();
        let t = w.profile(&gpu, &[], 60); let each: Vec<(&str, f64)> = t.into_iter().map(|(n, v)| (n, median(v))).collect(); let sum: f64 = each.iter().map(|e| e.1).sum();
        println!("awake {:5} of {} tiles: {sum:.4} ms | {}", w.awake(&gpu), N * N / 256, each.iter().map(|(n, t)| format!("{n} {t:.4}")).collect::<Vec<_>>().join(", "));
    }
    // One sweep over the whole field: new = (b + k-weighted neighbours) / diagonal, with the last two answers mixed (Chebyshev).
    let code = "@group(0) @binding(0) var<storage, read> k: array<vec2<f32>>; @group(0) @binding(1) var<storage, read> b: array<f32>; @group(0) @binding(2) var<storage, read> x: array<f32>; @group(0) @binding(3) var<storage, read_write> y: array<f32>;
    const N = 1024u; @compute @workgroup_size(16, 16) fn sweep(@builtin(global_invocation_id) c: vec3<u32>) { let i = c.y * N + c.x; if c.x == 0u || c.y == 0u || c.x == N - 1u || c.y == N - 1u { y[i] = b[i]; return; }
      let r = k[i]; let l = k[i - 1u].x; let u = k[i - N].y; let next = (b[i] + r.x * x[i + 1u] + r.y * x[i + N] + l * x[i - 1u] + u * x[i - N]) / (1.0 + r.x + r.y + l + u); y[i] = 1.3 * (next - y[i]) + y[i]; }";
    let d = &gpu.device; let module = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(code.into()) });
    let pipe = d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("sweep"), compilation_options: Default::default(), cache: None });
    let make = |bytes: u64| d.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }); let n = (N * N) as u64;
    let (k, b, x, y) = (make(8 * n), make(4 * n), make(4 * n), make(4 * n)); let bind = |x: &wgpu::Buffer, y: &wgpu::Buffer| d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pipe.get_bind_group_layout(0), entries: &[&k, &b, x, y].iter().enumerate().map(|(i, b)| wgpu::BindGroupEntry { binding: i as u32, resource: b.as_entire_binding() }).collect::<Vec<_>>() });
    let sets = [bind(&x, &y), bind(&y, &x)]; let q = d.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: 2 }); let to = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false }); let mut times = vec![];
    for _ in 0..60 { let mut e = d.create_command_encoder(&Default::default()); { let mut pass = e.begin_compute_pass(&wgpu::ComputePassDescriptor { label: None, timestamp_writes: Some(wgpu::ComputePassTimestampWrites { query_set: &q, beginning_of_pass_write_index: Some(0), end_of_pass_write_index: Some(1) }) }); pass.set_pipeline(&pipe); for i in 0..20 { pass.set_bind_group(0, &sets[i % 2], &[]); pass.dispatch_workgroups(N / 16, N / 16, 1); } }
        e.resolve_query_set(&q, 0..2, &to, 0); gpu.queue.submit([e.finish()]); let t: Vec<u64> = gpu.read(&to); times.push((t[1] - t[0]) as f64 * gpu.queue.get_timestamp_period() as f64 * 1e-6 / 20.0); }
    println!("one pressure sweep, 1024 x 1024: {:.4} ms", median(times));
}

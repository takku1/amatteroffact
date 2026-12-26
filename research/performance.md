# Step-cost performance (N8, 2026-12-26)

Harness: `examples/bench_steps.rs` (release build, UWU-001,
single-threaded - the backend has no parallelism today).
20 steps timed after 3 warmup steps, dt = 1/240.

| Path | n = 1,000 | n = 4,096 | n = 17,576 | n = 64,000 |
| --- | --- | --- | --- | --- |
| Elastic MPM (step_mpm) | 2.71 ms | 12.08 ms | 64.35 ms | 284.03 ms |
| Liquid projection (full step) | 3.19 ms | 15.28 ms | 79.03 ms | 383.33 ms |
| Elastic, us/particle/step | 2.71 | 2.95 | 3.66 | 4.44 |
| Liquid, us/particle/step | 3.19 | 3.73 | 4.50 | 5.99 |

Reading:
- Scaling is near-linear in particle count; the mild
  superlinearity (per-particle cost up ~1.6x from 1k to 64k)
  is consistent with HashMap grid storage outgrowing cache.
- The projection path costs ~1.2-1.35x the elastic path at
  equal count (the CG solve on full cells dominates the
  difference).
- At 64k particles a step costs ~0.3-0.4 s: roughly 100x
  slower than real time at dt = 1/240. Interactive use is a
  ~5-10k particle budget on this implementation; the
  planet-scale target discussed for Gaia (~16.8M columns) is
  four-plus orders of magnitude beyond the CPU reference and
  is a GPU/architecture problem, not a tuning problem (see
  research/gpu_readiness.md).
- Nothing here is parallelized: the stress loop, transfers,
  and CG are all single-threaded. Rayon-style parallelism
  over particles is the cheapest large CPU win (the transfer
  scatter needs atomics or a two-pass coloring), est. 4-8x on
  this machine class, and it does not change any numerics
  except summation order.

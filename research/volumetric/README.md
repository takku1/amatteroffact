# Volumetric laboratory

Isolated experiments toward generalized volumetric matter. The column solver
is the reduced-order reference; nothing here becomes a second engine without
the justification doc 25 demands.

## Rules

- Every fixture runs on every candidate solver with identical initial
  conditions; results are numbers, never pictures.
- Parameter sweeps, not material demos. Vary one axis at a time (§6 of the
  contract); artificial combinations are labelled as such.
- Classification per capability: researched → implemented → reproduced →
  numerically verified → physically validated → integrated → unsupported.
- Retirement ledger at the bottom of this file for superseded mechanisms.

## Benchmark fixtures (contract §6)

| # | Fixture | Column reference (exists today) | Volumetric target |
|---|---|---|---|
| 1 | Hydrostatic equilibrium | engine dams/scenes | pressure linear in depth, quiescent |
| 2 | Density buoyancy sweep | `floats_by_the_room_it_takes` | draft = displaced weight, any density |
| 3 | Full/partial immersion + displacement | play3d twin-displacement | equal/opposite momentum, no teleport |
| 4 | Granular penetration and burial | bearing curve, bog bench | f4 PASS: light rests on sand, heavy buries 0.30→0.264, separation 0.207, same contact stack, no new branches |
| 5 | Elastic deformation + energy return | moduli sweep | f5 PASS: soft min center 0.111 vs stiff 0.128 (ordering); rebounds 0.266/0.394 (return through constitutive law, inelastic wall) |
| 6 | Plastic yield + cutting | wgsparkl elastic_cut | yield surface, CPIC discontinuity |
| 7 | Viscous resistance | play3d drag law (k ≈ 65–80) | v² scaling from first principles |
| 8 | Yield stress | — (gap) | Bingham stop/go vs stress |
| 9 | Fracture | ice breakthrough bench | strength-gated, no hidden-sag launch |
| 10 | Contact engage/release | teleport regression (ignored) | bounded release, sag < 0.5 m |
| 11 | Layered/mixed arrangements | atlas scenes | same bits, any stacking |
| 12 | Partition invariance | doc 19 bench | rename-proof response |
| 13 | Rotation / gravity orientation | — (gap) | identical outcomes, rotated frame |
| 14 | Transport + thermal evolution | soak/infiltration benches | enthalpy-led, identity-preserving |
| 15 | Phase change | ice freeze/melt | coexistence, latent heat, no delete-and-create |

## External references (read-only, Z:\external)

- `wgsparkl@d857579` — MLS-MPM on WebGPU; P2G/G2P + CDF (cutting), Drucker-Prager,
  Neo-Hookean, rigid impulses via fixed-point integer atomics, sparse
  active-block grid with linked particle lists. wgpu 23, naga_oil composed
  shaders, git-fork deps (parry, encase, wgmath, rapier uber_physics_context).
- `slosh@e0daf89` — same lineage in Rust + Slang, 2D/3D examples
  (cantilever, cut, sand, heightfield, non-reflecting bounds).

## Inspection record (24 Dec 2026, read-only + build, no edits)

- wgsparkl@d857579, Apache-2.0. `cargo build --example sand3` OK (1m34s;
  pulls git forks: parry, encase, wgmath, rapier `uber_physics_context`;
  needs network at build time). `cargo test -p wgsparkl3d`: 20/20 shader
  compilation tests pass. Repro: clone, `cargo build --example sand3`,
  `cargo test -p wgsparkl3d`. Examples are interactive testbeds (bevy UI
  shell — frontend only, solver stays headless-computable).
- Transfers: block-shared workgroup P2G staging + per-node particle linked
  lists (sparse activation by active block); G2P standard; CDF
  (colored-distance-field, CPIC) variants of both for cutting/discontinuities.
- Accumulation: fixed-point integer atomics (`flt2int` + `atomicAdd`) for
  body impulses; integer atomics elsewhere. The pattern doc 24 predicted.
- Constitutive: linear elasticity, Neo-Hookean, Drucker-Prager; rigid
  impulses accumulated matter→body, body velocities feed grid update
  (two-way shape present; conservation quality unmeasured — fixtures 3/10).
- slosh@e0daf89 cloned, not yet built (needs Slang SDK download; deferred).
- Nexus not cloned (heavy dev, one-way coupling per its own docs — inspect
  after wgsparkl benchmarks speak).
- Not verified: any conservation residual, determinism, timing, or physical
  validity of the above. Running code proves it runs.

## Prototype status

24 Dec 2026: `research/volumetric/mpm` all green — f0 exact (2.78e-19);
f0/f1/f3 green @24 (f1 also @32/16000); f2 RED with jacket mechanism (floater 0.346, sinker 0.281); f3 ledger
settled-window 2.56e−2, extra share halo-only; displacement gates on baseline-corrected diff (quiet − pre = submerged, exact). f2 PASS (run F, sinker residual noted). See doc 26.

## Retirement ledger

Superseded mechanisms go here with the evidence that replaced them —
never silently, never as a second engine.

- Grid clamp → rigid added-mass blowup, light bodies yanked ~10×g (26 §2).
- Teleport contact → active pump, trapped shell compression,
  path-dependent hover 0.263 vs 0.169 (26 §5).
- Imposed −V·grad(p) buoyancy → double-counted the contact patch (26 §3).
- Shell-reaction drag → co-moving jacket, ~100× overdamping (26 §5).
- Max-y / upper-mean / absolute-0.5 datums → spikes and bias (26 §9–10).
- Penalty spring → fought rigid prescription, ran pressure to NaN (26 §15, runs D/E).
- Deviatoric-only traction → superseded by full traction + distributed reaction (26 §15, run F).
- Full velocity prescription → explicit added-mass NaN at density ratio ~2 (26 §15, run D).
- Ghost mass splat → slaved inertia pumps; stress-only completion kept (26 §15, run F). Pool-uniform reaction → nonlocal per review; compact support (Rc = r + 4dx) adopted, f2 still green (26 §21).
- Instant sampling → seiche aliasing ±30–50% (26 §8, §10).
- Sticky walls → numerical Janssen support, worse at fine dx (26 §11).
- Folded stencils → kinked gradients, pinned-force compression (26 §11b: ghosts).
- Collider walls → particle penalty rang at stability limit, fountained mm-penetration into m/s kicks (26 §11b).
- mcut-gated contact → skipped exactly the fringe-mass contact layer (26 §14, briefly tried).
- Stokes/quadratic couple() drag → masked the transmission deficit, booked permanent non-physical share; ablation shows correct directions with no drag law (26 §14).
- 1/dx wall-divergence claim → overturned: KE series shows transient + breaking burst + decay; 32 PASSES at 16000 steps; refinement scales settling time, not the floor (26 §11b).

# 20 What driving a crate in 3D showed

## Forced-behavior audit of play3d (responding to the interaction master prompt)

Every place `test/play3d/src/main.rs` substitutes a decision for physics,
checked line by line. The rule applied: actuation and staging may be arbitrary
(a lab needs knobs); the medium's *response* may not be.

- **Removed: swim-mode push.** The water-depth flag used to cut the push from
  1000 N to 450 N while afloat. That is exactly a gameplay mode standing in
  for a mechanism, so it is gone: one push (1000 N, 2500 N with Shift, 1400 N
  hop) in every medium, and the engine's drag, buoyancy and contact decide
  what happens. The water-depth read now feeds only the title-bar label.
- **Removed: swim-specific animation.** The bob had a water branch; it is now
  driven by measured speed alone.
- **Kept, presentation-only:** `[SWIMMING]`/`[wading]` title labels (observed
  state classified afterward, never fed back into forces), walk-cycle bob and
  facing (animation from measured velocity), smoothed follow-camera height and
  terrain clamp (view never touches the sim), cutaway slice and `C` strata
  print (visualisation of live columns).
- **Kept, laboratory tooling:** `R` respawn (re-place at zero velocity),
  `E`/`Q` dig and drop (real edit lists, ledger-balanced), lava vent feed,
  `--smoke` and the `swim_probe` / `spawn_frame_composition` tests.
- **Kept, world staging:** the flattened spawn pad with its blended ring
  (labelled in-code as staging, not physics).
- **No teleport movement, no position snapping, no per-material cases** anywhere
  in the interaction path. The walker is a plain `Thing`, pushed and stepped.

Black-box engine observations for whoever owns the solver (untouched source):

- Why the walker *looked* like it stood on water: in shallows it stands on
  the bed (correct — a submerged body with support), and mid-lake it floats
  1.02 m over the bed while porpoising ±0.5 m (measured in `swim_probe`).
  There is no invisible solid plane; the visual offence was rigid camera
  tracking plus zero swim feedback, both demo-side and fixed above.
- Push vs grip is quantitatively exact (100 N → 0.03, 500 N → 0.36,
  2000 N → ~19 m/s² on dry sand: capacity ≈ grip × weight), so small pushes
  legitimately crawl — not a defect, but any character controller must know it.
- Full `columns()` readback costs ~4 ms steady-state (77 ms first call);
  per-frame mesh refresh from it is the frame budget, not the ~0.1 ms step.

## Emergence: passive bodies settle correctly with zero actuation

`emergence_tests` drops an 80 kg crate with no pushes and asserts what the
engine does with it — the closest play3d gets to proving the force path is
surface-free:

- **Water** (1.03 m deep): settles floating below the surface, above the bed,
  near rest. No invisible plane, no falling through.
- **Sand pad**: rests on the surface (reported height hides spring sag, so the
  bound is asymmetric: nothing below, +0.2 m above).
- **Mud** (set down gently): sinks below the surface and is held above its
  own solids — bearing works quasi-statically. Two subtleties this caught:
  the crate slides ~0.75 m downhill as it sinks (mud grip 0.15 vs hill
  slopes), so references are taken under the *final* position or a slide
  reads as penetration; and an earlier snow-capped mud point collapsed all
  the way to rock, which is either progressive bearing failure through a deep
  loose stack or a solver gap — flagged for the solver owner, with the
  observation, not a verdict.
- Every scenario conserves mass exactly across the fall.

## Two-way coupling: the body moves water, conservatively

`body_displaces_water` runs twin worlds — one with a crate settling into the
lake, one without — and subtracts the control, because settled worlds still
breathe. Measured, three identical runs, bit-for-bit deterministic:

- The crate moves **429,492 units (~0.43 m³)** more water than background
  slosh in the 5×5 around it — five times its static displacement, the entry
  being dynamic. The bound sits at a quarter of that.
- The lake never rests: background slosh alone moves 2.85 M units per 300
  steps in the same window. A no-control displacement assert would have
  measured weather, not the body.
- Full books for the crate's world: **4.87 M units of pore water (SOAK)**,
  silt, steam (1,912), melted (37,685), frozen (6,475) — identical in the
  control. Column layers alone undercount water; SOAK and steam balance the
  difference while `mass()` stays exact to the unit. Anyone auditing water
  conservation from `h[WATER]` alone will chase a leak that is actually
  infiltration and evaporation.
- Total mass is exactly conserved through the whole entry.

## Volumetric body queries (play3d-side, `src/bodyquery.rs`)

The demo now asks the columns what a body shares with matter instead of
reading one surface height: per-column overlap of the body box with solid and
liquid bands gives submerged fraction, per-liquid displaced volumes,
hydrostatic buoyancy vs weight, contact area, interpenetration volume and a
ground normal from the solid-top gradient. Tilt of the walker and the
waterline tint both come from this query; the title bar shows `sub %`,
buoyancy/weight and support area as numbers, never as mode labels.

What the columns cannot answer (engine gaps, for the solver owner):

- No matter velocities, pressures, stresses or temperatures come back, so the
  query estimates hydrostatics only — no drag, no pore pressure, no strength.
- Layer stacking order is assumed (solids below, liquids on top, following
  the renderer's top convention), not observed.
- At 0.25 m cells under a 0.4 m body the footprint covers 1–4 columns;
  contact area and normals are coarse by construction.
- The engine reports a Thing's underside, mass and planar velocity — not its
  vertical extent, orientation, angular velocity or inertia — so the query
  assumes an upright 0.9 m box. Anything the body does while tipped is
  invisible to the demo.
- Buoyancy here is rho × g × displaced volume from densities in
  `earth.toml`; if the solver's effective displaced volume differs (wakes,
  trapped gas, saturated pores), the title-bar ratio and the engine will
  honestly disagree — that disagreement is itself the experiment.

24 December 2026. Notes from `test/play3d`, a tiny 3D demo that walks a real
engine `Thing` on a live `World` (128 × 128 columns, 0.25 m cells, RTX 4090,
Vulkan). **Nothing in `src/matter` was changed for any of this.** All numbers
below are measured with the demo's `--smoke` check (`cargo run --release --
--smoke` in `test/play3d`).

## Engine contract notes (not bugs)

- **Rock and layers may never go below zero.** A lake basin carved 0.75 m under
  the tile floor panics at `lib.rs:376` (`negative depth`). The demo clamps
  `rock >= 0` and lets water take the depth instead. The panic names neither
  the column nor the offending value, so a world-gen bug takes a while to find.
- **A push below grip × weight only creeps.** 80 kg crate on dry sand
  (grip 0.6, capacity ≈ 471 N): 100 N → 0.03 m/s², 500 N → 0.36 m/s²,
  2000 N → ≈ 19 m/s². All three match capacity-minus-push over mass. Anyone
  wiring a controller to `World::push` should know the first few hundred
  newtons do almost nothing on sand.

## Digging, verified end to end

- `E` takes up to 0.05 m off the top loose layer in a 3×3 (snow, mud, sand;
  never rock, water, lava) through a real `Edits` list; `Q` drops the load
  back as loose sand. Smoke test: took 0.427 m, put back 0.427 m, hands
  empty, `refused` 0, mass still exact. Pits render because the mesh is rebuilt
  from `columns()` every frame.
- `V` switches to a cutaway slice: the crate's column row drawn as a
  rock-plus-layers layer cake, rebuilt live. This is the only view of the
  underground — the heightfield shows surfaces, never strata.
- `C` prints the full column stack (rock + live layer depths) under the crate.
- Swimming measured (`swim_probe` test): 1.03 m of lake water floats the
  80 kg crate; 500 N shoves it to ~5 m/s in 2 s; released, it glides
  5.2 → 0.6 m/s over 2 s. The crate also porpoises ±0.5 m on the waves while
  doing it — emergent, and the reason the follow camera now eases toward the
  crate's height instead of tracking it rigidly.
- The walker is three boxes (body, head, eyes) with a speed-scaled walk bob —
  the cheapest thing that reads as a character; no textures, no rig.
- Pits read as depth because steep mesh faces are painted as earthen sides
  instead of topsoil. The heightfield is still a surface: all true strata
  visibility comes from the cutaway slice.

## Reproduced open problems

- **A hard terrain step stops a crate dead (open problem 06).** A 2000 N shove
  into the demo's unblended 2.5 m pad edge ended with speed exactly 0.000 at
  the step face. Blending rock and sand over a 3.5 m ring lets the crate walk
  out on its own. Repro: flat pad with a hard edge + a shove along the pad.

## Granular bearing and lateral load (Dec 2026, tests in `granular_tests`)

Flat-bed bench: uniform loose layer over flat rock, crates set down gently,
600-1200 steps each. All runs conserve mass exactly.

- **Static bearing on mud is load-dependent and sane.** 40/80/120/160 kg on
  2 m of mud sink 0.087/0.166/0.224/0.442 m: monotonic, no rock contact.
  Test: `bearing_deepens_with_load`.
- **Sand holds ~5 and ~20 kPa with zero measurable sink.** 80 kg and 320 kg
  crates on 0.5 m of sand both settle to exactly 0.000 m, and a dragged crate
  crosses 13.8 m leaving no trace. Dense sand really is strong, but
  millimetre-zero settlement plus zero drag reads as a rigid-like regime
  with no reachable yielding under these loads. Characterization, flagged
  for revisit if the engine gains granular yielding.
  Test: `sand_rigid_like_under_20kpa`.
- **Any sustained lateral push drills the crate to bedrock in place.**
  50 N, 150 N and 800 N on an 80 kg crate on 0.5 m mud give IDENTICAL
  endpoints: 0.17 m travel, 0.486 m sink (full bed depth), a single-column
  0.01 m hole, neighbours pristine at 0.50 m, no ejecta pile at 1 cm
  resolution. Force-independence (0.06 g vs 1 g, same outcome) smells like a
  stick/slip threshold engaging a one-way ratchet, not a proportional
  process. Physical expectation would be slide-or-stick with a bow wave and
  a trailing rut; observed is vertical drilling under horizontal forcing.
  Read-only audit suspects for the engine owner (`matter.wgsl`, `press`):
  the bearing cap `a.most = 3.0 * slab` scales ground strength WITH the load
  (static overload can never punch through, yet lateral forcing does), and
  the vertical bisection has no lateral coupling besides slope, so matter
  squeezed out from under the creeping leading edge (SOFT_PUSH) likely never
  flows back. Test: `pushed_crate_bogs_down_in_place` pins this regime
  (stall + drill + hole + no pile + conservation) until true plowing lands,
  with the suspects cited in-code.

## Float curve vs Archimedes (Dec 2026, test `float_draft_tracks_displaced_weight`)

Dead-flat 2 m pool over flat rock, one 0.16 m² crate per world (five crates
sharing a pool couple through each other's displacement waves — the shared
run even inverted the light end, 40 kg floating higher than 20 kg). Heights
are 4-sample means over the last 120 of 1200 steps; mass conserved exactly.

- **Draft is linear in load but ~0.6× Archimedes.** Measured/predicted:
  20 kg 0.66, 40 kg 0.65, 80 kg 0.58, 120 kg 0.64. Strictly monotonic, and a
  400 kg crate (2.5 m of draft needed, 2 m available) grounds on the rock.
- **No pile-up around the hull.** Local surface reads 2.00 m in the full
  5×5 neighbourhood, so the shallow float is excess support, not a datum
  error. Suspect: the `press` solve counts neighbouring cells ("what presses
  on its sides too", `matter.wgsl` ~1011) and the touch rank-fade spreads
  load, making the effective bearing area ~1.6× the footprint.
- **The pool never rests.** The 80 kg crate still porpoises ±8 cm after 1080
  steps (4-sample spread 0.159 m); single reads catch a phase, hence the
  means. Same family as the earlier lake-seiche finding.
- **Audit consequence for the master prompt (§4, §7):** `Thing` carries
  footprint + mass but no volume or height ("weight on whatever is under
  it"), and the `press` solve has no submerged-geometry term — equilibrium
  is spring-sag on a yielding substrate, not displacement. It mimics
  Archimedes linearly but off-slope and noisy, and no choice of crate mass
  can probe displaced volume because volume is not an input. The prompt's
  80 kg / 82 L buoyancy experiment is currently unrepresentable.

## Drag curve: the return path of two-way coupling (Dec 2026, `drag_curve_terminal_velocity`)

Constant push on a floating 80 kg crate in a 32 × 16 m pool (the 16 m pool
folded wall reflections into the window), fresh water per force, cruise
measured over the middle 18 m. Mass conserved exactly; runs are
bit-identical across repeats (deterministic engine, same inputs).

- **Cruise scales ~quadratically: 8× force → 3.07× speed** (250/500/1000/
  2000 N → 1.53/2.09/2.69/4.68 m/s), bracketing inertial v ~ sqrt(F) and
  excluding linear (8×) or saturated (1×) drag. The test pins the wide band
  2.0–4.0×, a regime not a coefficient.
- **The cruise is unsteady, increasingly so with speed.** In-window speed
  spreads: 0.90/1.10/2.99/7.71 m/s against means 1.5–4.7 m/s. The 1000 N run
  decelerates mid-window (3.63 → 2.69 m/s); the 2000 N cruise sits at
  ~4.7 m/s, right at the shallow-water hull speed sqrt(9.81·2) ≈ 4.4 m/s,
  where wave-making resistance peaks — so some of this may be genuine
  trans-critical unsteadiness rather than pure numerical noise. Untangling
  the two needs the acceleration-phase drag law (drag(v) = F − m·a from rest
  in calm water), left as the next bench.
- Ride height stays near the static float line (1.43–1.72 m underside vs
  ~1.62 m at rest): no strong planing or digging-in at cruise.

## Drag law from the acceleration phase (Dec 2026, `drag_law_from_acceleration`)

drag(v) = F − m·a from finite-differenced 15-step speed samples, two runs
(1000 N, 2000 N) from rest in calm 32 m pools, binned per 1 m/s. Mass
conserved exactly.

- **Both runs collapse onto one curve within ~2×.** Shared populated bins
  agree to 1.47/2.07/2.01× — resistance is approximately a true function of
  speed through water, not of applied force. Test pins positivity,
  monotonic growth, and the 2.5× collapse band.
- **Shape is neither linear nor quadratic: steep rise, then saturation.**
  1000 N bins: 280 → 827 → 915 → 963 N at v 0.5–3.5 m/s; 2000 N bins:
  (empty) → 563 → 1896 → 1938 N. Drag triples from 0.5 to 1.5 m/s, then
  flattens against F — the crate surges and stalls against its own wake
  rather than settling to a steady acceleration. Mean-a ≈ 0 bins at
  below-cruise speeds confirm the motion is surge/stall cycles, which is the
  same unsteadiness the cruise test sees from the other end.
- **Method note:** the 2000 N run crosses 0–1 m/s in under one sample, so
  that bin is empty (NaN, skipped — never filled). Finer sampling would
  resolve the light end; the shape conclusion rests on bins 1–3.
- For the master prompt (§7): the fluid→body path exists and is roughly a
  speed law, but without a displaced-volume term on the body side there is
  still no way to separate form drag, skin friction, or wave-making — the
  next bench after the drag law is decomposing *why* the curve saturates.

## §15 lab controls (Dec 2026, in the live demo, not the tests)

- **`P` pauses time, `N` steps one engine step.** Rendering and camera keep
  going while matter freezes — the world mesh is re-read every frame, so a
  paused frame is provably the same state, not a stale picture.
- **`G` cycles gravity Earth → Mars → Moon → Jupiter** through the engine's
  own runtime parameter path (`World::set`), shown in the title bar. World
  contents are preserved; only the parameter changes.
- **`C` now prints a live field probe**: engine-reported contact force on
  the body (`bears`, N) vs body weight, and the water face-velocity through
  the player's column (`World::speeds`). Density comes from the printed
  strata plus the engine's material table; pressure has no read API, so it
  is reported as unsupported rather than fabricated.
- All three are demo-side only (a dozen lines each); no engine changes.

## §16 analytical case: pool seiche (Dec 2026, `seiche_period_matches_shallow_water`)

Longitudinal seiche in a 32 × 16 m, 2 m deep flat pool, released from a
built-in ±0.25 m tilt (exact, mass-conserving by construction — no bodies,
no edits, no forcing). Surface sampled at the wall antinode every 30 steps
for 9000 steps; period from the last two up-crossings after the release
transient settles.

- **Measured T1 = 14.50 s vs shallow-water 2L/√(gh) = 14.45 s (1.003×).**
  Crossings evenly spaced from the first swing; the ±20% test band is deliberately
  looser than this single geometry earns, so a different pool shape can still pass.
- **Weak damping: 0.248 → 0.200 m amplitude over four swings** (~5% per
  cycle, reported not asserted). Same family as the never-resting lake and
  the porpoising floaters — long gravity waves persist.
- Early swings carry fast ripple that double-trips naive zero-crossing
  detectors (paired crossings ~2 samples apart); the test uses 11-point
  smoothing plus a 5 s minimum gap. A future field-viz overlay could show
  this standing wave live; currently it is numbers on the console.

## §16 analytical case: sand angle of repose (Dec 2026, `sand_pile_relaxes_to_repose`)

A 2 m wide, 3 m tall sand tower on flat rock, released with no forcing,
1200 steps. Reference read from the engine's own material table:
mu = 0.600 → friction angle 31.0°.

- **Measured steepest flank 0.568 = 29.6° (0.95× mu).** The pile holds
  essentially the material's own friction angle; symmetric cone, peak
  slumped 3.0 → 1.2 m, mass conserved exactly. Test pins 0.8–1.2× mu.
- This is the lab's second sub-5% analytical match (with the seiche) and
  its first for granular statics — slope stability emerges from the contact
  law rather than being imposed. Next of kin still open: saturated-vs-dry
  bearing (pore-pressure coupling, §11) and the plowing ratchet from the
  bog-down bench, which this result sharpens — static granular friction is
  quantitatively right, so the drilling-under-lateral-load pathology is
  unlikely to be a friction-coefficient problem and likelier the one-way
  squeeze-out ratchet already suspected in `press`.

## §11 porous coupling: grip vs saturation (Dec 2026, `damp_sand_grips_most`)

Same sand bed, same 80 kg crate, same 800 N shove over the first 210 steps;
soak 0/0.05/0.10/0.18 m per column (fill ~0/0.25/0.50/0.90 of the 0.4
porosity — inventory reads back exactly, zero ponding). Travel:
**[6.35, 3.41, 4.61, 9.66] m**. Grip peaks at quarter saturation and collapses
near full — the sandcastle curve, with no moisture-mode flag anywhere: it
falls out of two competing engine terms (`matter.wgsl`), buoyancy-unloading
`wet_grip` (falls monotonically with fill) against a capillary-like cohesion
~ (1 − fill) that peaks early and vanishes when full. The minimum sits at
0.05 not 0.10 because the cohesion term saturates its rise at
soak/(0.1·cap) ≥ 1 and then only the (1 − fill) decay is left. Test pins
mid < dry − 0.5 and full > mid + 0.3.

Detours, measured and closed: static bearing cannot discriminate (dry/soaked
sinks 0.000 m on sand AND rubble at 320 kg — dense granular capacity sits
far above 20 kPa, and the load-following `3.0*slab` cap bars static
punch-through regardless); mud cannot hold pore water at all (paste family
has no porosity number — soak exfiltrates: 0.00 retained, +0.10 m ponded),
which is correct impermeable-paste behavior, not a bug. A 300 N shove sticks
on every bed (below the 471 N static threshold) and discriminates nothing —
the 800 N protocol exists because of that null.

Re-verified 20/20 green against the 24 Dec engine commits (materials carry
units/sources, duplicate-sand merge); every pinned band in this file still
holds.

## Tall bodies: lab migration to the `tall` engine (24 Dec 2026, engine `941337a`)

The engine gave bodies height (`Thing::tall`), displaced-volume lift, v²
drag with added mass, and stride actuation; play3d's walker uses all three.
Every bench crate went from flat plate to 1 m tall, and every pin was
re-measured. Full suite 21/21 green, both suites warning-free.

- **Float 0.6× retired → Archimedes within ±10%.** The shallow-float finding
  (drafts ~0.6× theory) was a flat-plate artifact: with volume, the press
  solve recovers displaced-weight buoyancy. The old band is superseded, not
  deleted — it records what the spring-sag regime did.
- **Mud bearing deepens 1.6–2×, stays sane.** 40/80/120/160 kg sinks move
  0.087/0.166/0.224/0.442 → **0.137/0.331/0.525/0.670** m: monotonic, no
  rock contact. Displacement now engages the strength terms ("stuck by
  weight, room and strength") instead of pure spring sag.
- **Drag law goes cleanly quadratic.** Tall-body bins: 20/147/428/983 N at
  v 0.5–3.5 m/s, step ratios 7.4/2.9/2.3× vs v²-theory 9.0/2.78/1.96×,
  k ≈ 65–80 N/(m/s)² vs ½·ρ·1·A ≈ 80 — the engine's shape-number-1 drag
  confirmed from outside. The old saturating curve is retired as a plate
  artifact. Cruise spreads collapse ~10× (0.09–0.83 vs 0.9–7.7 m/s);
  8× force → 3.35× speed, slightly steeper than √8 because the 2000 N
  cruise planes ~0.1 m high. Sampling moved to 3-step cadence: tall bodies
  launch hard at rest and jump whole bins between 15-step reads.
- **Ice breakthrough turns violent, then refreezes.** Plates hung stably in
  the sheet; tall bodies displace water under a rigid lid: 400 kg ends
  perched at **2.97 m** (fully out of the water, surroundings still frozen —
  ice-jacking or spring-launch artifact, open), 800 kg bounces 1.1–3.0 m
  then converges to a **1.50 m** hang near the old plate value. End states
  stable and deterministic; transients pinned only as over.
- **Unchanged:** damp-grip U-curve (solid contact, tall irrelevant),
  repose 0.95× mu, seiche 1.003× theory, swim probe ballpark. The plate-era
  bog-down drill is gone at the engine level ("loose ground beside a body
  is no wall") and the lab test now asserts no-drill instead of pinning it.

## Ice ejection, mechanism closed: hidden-sag teleport (engine fault, filed)

The 400 kg perch at 2.97 m is an artifact, diagnosed to the line. Per-step
trace of the jump window (10-step cadence, anchor/sag/force/velocity/local
water):

- Step 610: underside 1.591, **anchor z 0.334, sag 1.257 m**, support 2993 N.
- Step 620: underside **3.027, z 3.027, sag 0.000**, support 0.
- The body then falls back (vz to −6.3), re-engages, and the spring winds to
  a **3.5 m sag holding ~4500 N** with the anchor buried at −0.5 and still
  creeping — reported height frozen at 2.971 while z and give drift in exact
  opposition. Local water never mounds (2.971 constant): not cryostatic lift.

Two coupled defects in `press` (`matter.wgsl:1214,1254`): (1) while a tall
body hangs in failed matter the anchor sinks without the underside, winding
an unbounded hidden sag; (2) when support hits zero, `ease_off = b.give`
releases the whole windup as an anchor teleport — z 0.334 → 3.027 in 10
steps **while the velocity points down**. Energy from nowhere, then a
3.5 m spring holding 1.15× body weight. It is the violent sibling of the
filed "bed lets go late" fault (same hidden sag) and the live instance of
doc 13 / STATUS 13–14 gauge drift.

**No engine change made, deliberately.** The cure is the P3 program (contact
without hidden sag, doc 23 dependency #2); STATUS warns rushing the contact
broke the suite twice. Instead the fault is now pinned as an ignored engine
regression test in the repo's own convention —
`known_fault_breakthrough_teleports_by_hidden_sag` (`src/matter/tests/bodies.rs`):
fails on demand (jump-past-speed 1.664 m, sag 2.694 m in the engine-harness
run), passes when the contact stops keeping the sag. `Do not loosen.`
The lab keeps the stable end-states (2.97 perch, 1.50 hang) as passing pins
so the fix has both sides to check against.
- **Lab hygiene:** 5 test-build warnings cleared (dead `mut`s, orphaned
  `pore_water` helper re-attached as a retention print, dropped unused
  const); engine test-build warnings cleared too (4× `mut`/parens in
  `things.rs`, `zz_probe.rs`).

## §12 fragile layer over liquid: ice breakthrough (Dec 2026, `ice_sheet_holds_then_breaks`)

Frozen 2 m pool (WARM seeded to −3.34 × water units per `matter.wgsl:86`,
air −5 °C so it stays frozen), one crate per world, 1200 steps, mass
conserved exactly. Undersides for 80/200/400/800 kg: **2.000 / 2.000 /
1.663 / 1.556 m**, all stable (trajectories flat from early on).

- **Plate then breakthrough.** ≤200 kg ride the sheet at exactly 2.000 m —
  full support, zero measurable sag. At 400 kg the sheet fails and the crate
  hangs INSIDE it at 1.66 m, far above the 0.0 grounding an unsupported
  floater would reach: the broken sheet still carries it (floe pack / hole
  bridging). No scripted event anywhere — support, failure and post-failure
  support all come out of the same contact solve.
- **The heavier punch is cleaner, not bigger.** 800 kg settles at 1.56 m
  with the surrounding 5×5 still at the seeded WARM (−6,680,008, bit-exact —
  zero thermal trace), while the 400 kg surroundings warmed ~9%
  (−6,090,140). Candidate reading: the light failure grinds (fracture work
  → heat, or warm-water entrainment) where the heavy one punches a clean
  plug; the engine owner should confirm against the fracture-energy
  bookkeeping. Either way the failure stays local — no far-field thaw.
- Test pins plate heights ±0.02 and hang heights ±0.20, plus monotonic
  non-increase. The exact breakthrough load (between 200 and 400 kg on a
  0.16 m² foot) is emergent and reported, not prescribed.

## Performance (single samples, release build)

- One engine step on this world: **0.08–0.2 ms**. Well inside budget.
- One full `columns()` readback: **4.4 ms** steady-state, **77 ms** on the
  first call. The demo redraws its mesh from this every frame, so the readback
  — not the simulation — is the frame cost. A real renderer wants staged or
  sub-range reads, or a slower mesh refresh than the sim rate.
- Mass is conserved to the last unit across every run (`mass()` before and
  after identical).

## Rendering bugs caught by headless pixels (all demo-side)

- **One uniform buffer, two draws, one submit: the second matrix wins both.**
  `queue.write_buffer` only orders against submits, so writing the terrain
  matrix, recording the terrain pass, writing the walker matrix and recording
  the walker pass into a single encoder showed the terrain at the walker's
  transform — world sliding off-screen, walker detached from the ground. Fix:
  one submit per pass. Regression test: `spawn_frame_composition` renders the
  spawn view headlessly and asserts walker pixels centred + sky above ground.
- **The projection matrix needs `m[11] = -1` (i.e. `w = -z_view`).** With +1
  there everything mirrors and depth leaves [0, 1], so on a strict driver
  nothing rasterises at all. Guarded by `up_is_top_and_depth_in_range`.

## Toolchain notes (for future tool authors)

- `winit 0.29.15` already uses the backported 0.30-style API: `run` takes a
  2-argument closure `(event, elwt)`, behaviour is set with
  `elwt.set_control_flow()` / `elwt.exit()`, and `ControlFlow::Exit` is gone.
- `wgpu 24.0.5` has no `depth_slice` on `RenderPassColorAttachment`, and its
  `StencilState` still wants `read_mask` / `write_mask`.

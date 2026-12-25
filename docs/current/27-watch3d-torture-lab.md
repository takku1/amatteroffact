# 22 Watch3D torture laboratory

**Date:** 2026-12-24. **Code:** [test/watch3d](../../test/watch3d),
`src/catalog.rs` + `src/main.rs`. Follows [20](20-play3d-findings.md)
(forced-behavior audit format) and [21](21-watch3d-findings.md) (findings
adjudication); the review it answers is kept as history in
[watch3d-review.md](watch3d-review.md).

## What it is

Watch3D is now a matter-torture lab, not a demo reel: **91 specified
experiments**, of which **33 run on the column backend** (29 live-loop
scenes, 4 alias refs) and **58 are declared unsupported with the missing
capability named** — never a fake green. Every entry prescribes initial
conditions and external forces, never the outcome; scene names say what is
investigated, not what the engine must produce.

Capability gates live in `catalog.rs`. The column backend provides
`Hydrostatics OpenWater Granular Slope Silt Soak Heat Phase Contact
Buoyancy Immiscible Bond GravMag Feed`. Everything else — `True3D Cavity
Overhang Gas Elastic Fracture Compact Wind GravDir Vacuum PoreLiquefy
StagedForce SlowCreep OilMat` — fails closed with the gap named.
`--list` prints the verdict per experiment; `--smoke` runs every runnable
one headless. When the volumetric backend lands, entries flip by meeting
the same gate; the combined flagships (Buried Ship, Hollow Mountain,
Volcano Island, Breaking Glacier, Flooded City, Blender, Zero-G Lab,
Unstable Valley) are already specified against it.

## How to run

```sh
cd test/watch3d
cargo run --release -- --list    # catalog with SUPPORTED / needs-X verdicts
cargo run --release -- --smoke   # all 29 runnable scenes, 240 steps each
cargo run --release -- --video [id]   # PNG sequence + logs + stitched mp4
cargo run --release -- --scene [id]   # live window (unverified here: no display)
```

Each loop is 240 frames x 8 steps (16 s of matter at 1/120 s) from a fixed
best camera. `runs/<scene>/run-<n>/` holds `record.json` (mass start/end,
refused edits), `series.csv` (`step,awake,mass,warm,hot` — means over all
columns in 100 J/m2 units), `things.csv` where bodies exist
(`step,thing,at_x,at_y,z,bears`), `limits.txt` (every numerical clamp and
what it held back), `shots/`, and `<scene>.mp4`.

## What the engine did (observed, not asserted)

| Scene | End state (16 sim-s) | Read |
| --- | --- | --- |
| dam, big-dam (128w, 48 tiles awake) | still flowing, ridge overtopped | bore transit, silt fan |
| heap (39°) | awake 16 → 0, settled | repose + grid-rotation still open (doc 21) |
| seiche + crate | still sloshing; crate z 1.62 → 1.97, bears 0 | floats; draft vs slosh needs still water |
| lava | lobe spreading, stalled crust edge, vent feeding | crust fraction unlogged |
| tsunami | wave crossed early; view frames ~20 | camera keeps the bore |
| waterfall | poured lip, falling sheet, plunge pool | lip retreat unmeasured |
| drain-vortex | visible center dimple at 0.1 m/step takes, refused 0, all limits 0 | refill matches the drain; equilibrium depth unlogged |
| underwater-jet | runs, plume invisible (surface renderer only) | needs section view, not a new forcing |
| hydraulic-jump | transition band at slope-to-pool break | depth profile would confirm the jump |
| hourglass | sand drained through neck to a crater, asleep | clean pass |
| sandcastle | bonded tower washed to a mound | bonds do not hold under wash |
| buried-extract | crate ejected (z 2 → 1307), never buried | burial does not hold tall bodies — gap, needs volumetric burial |
| cliff-collapse | rock face stands; mud face slumps to an apron | strength gate, both outcomes honest |
| landslide, rain | active, toe ponds, runoff crossing | slide distance unlogged |
| sinkhole | roof holds a clean depression, asleep | void stable at this span |
| density-sweep | 10/60 kg ride high, 120 awash, 145 marginal, 400 on bed (z → 0) | buoyancy ladder exact; light crates still rising at loop end |
| sinking-ship | z 2.2 → 0, bears ≈ weight − buoyancy | sinks, rests on bed |
| rolling-boulder | gripped at 400 N; ran full slope at 2500 N, rests at wall | friction holds, then lets go — both honest |
| muddy-river, meander | laden flow, ponding, infiltration dominates | channels/rills below visual threshold |
| freezing-lake | warm 0 → −35: nothing freezes in 16 s | correct heat inertia, null as a demo |
| melting-ice | preset −7.5M units holds, +105 units melt in 16 s | ice present but invisible: paint ignores heat |
| coastal | surf zone against the beach | retreat unlogged |
| wet-sand-drying, thin-film | subtle to invisible | soak/evaporation below visual threshold |
| zero-g | runs, heap holds, pond indefinite, awake 0 | no spurious motion; needs perturbation test |
| lunar-g | heap as under 1 g | comparative repose open |

## Torture findings (the surprises that earned their keep)

1. **Burial ejects.** A crate placed 1 m deep in sand is on the surface by
   frame 1 with 10 kN of support force, then leaves the world. Extraction
   is untestable until burial holds — this is the engine gap STATUS.md
   already names ("matter with places round a body"), now with a number.
2. **Buoyancy ladder is exact.** Five crates stratify to their predicted
   drafts (10/60 high, 120 awash at 0.48/0.6, 145 marginal, 400 sunk);
   `bears` reads 0 throughout floating, documenting the contact/buoyancy
   split. The 0.16 m draft benchmark from doc 21 is confirmed measurable.
3. **Drain reaches equilibrium.** 19 m of booked takes per center cell with
   zero refusals and zero clamp activity, yet only a shallow dimple:
   lateral refill matches the drain. `limits.txt` (all zero here) is what
   makes that statement instead of a shrug.
4. **Ice is invisible.** `paint()` reads layers, not heat: a −7.5M-unit
   frozen lake renders exactly like water. Any freezing claim must come
   from the `warm` column, now logged.
5. **Sandcastle bonds fail under wash** while the same bond call holds the
   tower pre-wash — a real strength result, not a staging artifact.

## Gaps and next steps

- Per-scene physics telemetry from doc 21 P1 mostly still open (front
  positions, repose angle, draft in still water, crust fraction, runoff
  partition); `things.csv` + `warm/hot` + `limits.txt` close the cheapest
  third of it.
- `bears` semantics need one line in the programming model: 0 N while
  floating is correct (no bed contact) but will misread as "unsupported".
- Underwater-jet and thin subsurface flows need the cutaway section view,
  not more forcing.
- Live-window path compiles but never ran here (no display); it shares the
  draw code with the verified video path.
- Longer loops: four scenes end mid-motion by design; settling needs 10×
  steps, not prettier cameras.

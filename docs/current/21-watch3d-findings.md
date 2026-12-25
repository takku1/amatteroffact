# 21 What Watch3D actually proves, and what it must still measure

A finding-by-finding adjudication of the external Watch3D review (commit
`947cc76`), checked against the engine source and the research bench, plus
the fix list. Rule applied throughout, same as doc 20: staging may be
arbitrary, the medium's response may not, and a metric that cannot fail
proves nothing.

## Adjudicated findings

### Confirmed: the visuals are 3D, the matter is 2.5D

Watch3D drives `matter::World`, the production column solver
(`test/watch3d/src/main.rs` uses only `World`, `Params`, `Column`, `Edit`,
`Thing`). The volumetric MPM bench lives separately
([26](26-volumetric-first-contact.md), `research/volumetric/`); its fixture
table already names column references for hydrostatic equilibrium, buoyancy
sweep, immersion, and burial. Watch3D scenes map onto fixtures 1–4 and 13
almost one to one, which makes the shared-backend proposal concrete rather
than aspirational. No code here claims otherwise.

### Confirmed and sharpened: zero mass drift is a tautology in open scenes

`World::mass` is documented in `src/matter/src/lib.rs` as "Mass on hand
less mass booked in … Never changes": it subtracts the ledger's
added-minus-taken bookings per layer before reporting. Rain and lava feeds
enter through booked `Edit` lists, so the reported number is constant *by
construction* whether or not the water actually arrives. The review's
suspicion is correct, and goes one step further: this metric literally
cannot fail, so it validates nothing in any scene with a feed — and only
the no-feed scenes (dam, heap, seiche) get even weak conservation evidence
from it.

The fix is the review's equation, with all four terms already available:
physical inventory from `columns()` + `held()`, in/out from
`ledger().added/taken` per layer. Log all four per scene.

### Confirmed: step labels are off by eight

`video()` runs `every` (8) steps, *then* logs the sample as `f * every`,
so the first sample is taken after 8 steps but labeled 0. Heap's first
all-asleep sample is labeled 256 and is really 264 (2.2 s at 1/120 s).
One-line fix: log before stepping, or label `(f + 1) * every`. The
underlying data is complete (241 rows after the header repair); only the
labels lie.

### Confirmed with a correction: heap settles, angle unmeasured, draft math off

- Awake 16 → 0 verified in `runs/heap/run-2/series.csv`; first/last frame
  hashes differ, so it visibly slumps then sleeps. The original 29° cone
  never waking is legitimate setup, not a defect — below repose should
  hold. The open question stands: measure the final repose angle from the
  columns (max slope over the footprint) and test grid bias by rotating the
  initial pile. Context: doc 18 finds the present sand law unsound, so a
  measured repose angle characterizes the law rather than assuming it.
- The crate-draft benchmark as stated is wrong. The crate is
  `Thing::new(at, 1.6, [0.5, 0.5], 40.0).tall(0.6)`: footprint
  0.5 × 0.5 = 0.25 m², so equilibrium draft is
  40 / (1000 × 0.25) = **0.16 m**, not 0.04 m. Measurable today from
  `world.things()` height vs. the water surface in `columns()` — add it.

### Confirmed: water rendering smooths, crate displacement not reconstructed

The renderer drops ≤1 cm water, averages wet-neighbor levels, and uses flat
up normals (`terrain_verts`/`water_verts`). No physics is touched, but the
picture can bridge dry gaps and hide small flows, and nothing draws the
water the crate displaces (the crate mesh itself is engine-positioned, but
the free surface around it is the raw column surface). Fix: a raw mode —
per-column flat quads, no threshold, true face normals — beside the pretty
default. The debugger gets no vanity.

### Agreed: per-scene telemetry, and the volumetric hookup

The CSV's `step,awake,mass` catches freezes-nothing-wrong (awake would
fall to 0 while mass holds — actually the one failure mode it *can* catch
is a total freeze, which is worth saying for it). Everything else on the
review's measurement table stands; cheapest high-value additions first:
crate draft/vertical velocity/`bears` (seiche), final repose angle
(heap), front position + silt carried (dam, via `held()[SILT]`), `HOT`
field + solidified fraction (lava), soak vs. runoff partition (rain).
For the dual-backend future, each scene gets a capability gate that
reports **unsupported** on a backend that cannot represent it (cavity,
burial, overhang) — never an approximate visual. The volumetric bench's
researched → … → unsupported classification (`research/volumetric/README.md`)
is the template.

## Fix list

P0 — correctness of the record itself:
1. Step-label off-by-eight (`video()` log order).
2. Open-system accounting: log inventory, added, taken per layer; report
   M_final vs M_init + M_in − M_out per scene.
3. Heap: log final repose angle + a 45°-rotated-pile variant run.

P1 — make each scene falsifiable:
4. Raw render mode beside the smoothed one.
5. Crate draft (expect 0.16 m), vertical velocity, `bears` time series.
6. Dam front/discharge/silt; seiche period/decay; lava HOT + crust
   fraction; rain input/runoff/soak partition.

P2 — laboratory, not demo reel:
7. Shared experiment definitions callable against the column solver and
   the volumetric bench, with per-backend capability gates.
8. Publish run videos as release artifacts: `*.mp4` is root-ignored, so no
   reviewer of the repo alone can see what the scenes look like.

## Standing ratings, with the one correction

Direction and infrastructure scores stand. Conservation telemetry stays
5/10 *at best* until P0-2 lands, for the tautology reason above: today it
is a constant printed 240 times. Scientific validation 4/10 stands, with
the heap settle-to-sleep and the corrected 0.16 m draft benchmark as the
two cheapest points on the board.

# watch3d — small non-interactive loops on live matter

Watch-only sibling of `play3d`. No walker, no digging, no swimming mode.
Each scene is a short self-contained loop built only from the MatterBaby
engine (`matter::World`, `Params`, `Column`, `Edit`, `Thing`): the picture
is drawn from `world.columns()` every frame and nothing else moves matter.

## Run

From this folder:

```sh
cargo run --release
cargo run --release -- --smoke
cargo run --release -- --scene dam
cargo run --release -- --video        # all five loops, PNG sequences
cargo run --release -- --video dam    # one loop only
```

Keys: `1-9,0` pick among the first ten loops, `N` cycles all 29,
`Esc` quit. The camera drifts on its own; there is nothing to steer.

```sh
cargo run --release -- --list   # full catalog with SUPPORTED / needs-X verdicts
```

## Loops

29 live loops across water, granular, geology, thermal, rigid bodies,
multiphase, erosion, extreme environments, and numerical stress — from
dam breaks and hourglasses to a zero-g pond and a 128-wide dam. The full
list with status lives in `src/catalog.rs` (91 specified experiments;
58 more are declared unsupported with the missing capability named).

Start here:

| Key | Scene | What to watch |
| --- | --- | --- |
| 1 | `dam` | dam break over sand, silt carried downstream |
| 2 | `heap` | tall sand cone slumps, then sleeps |
| 3 | `seiche` | slosh + a floating crate (`Thing`, no push) |
| 4 | `lava` | lava tongue into water, crust and chill |
| 5 | `rain` | rain feed soaks a slope until it slips |
| 6 | `tsunami` | long wave from a displaced mound (see early frames) |
| 7 | `waterfall` | poured lip, falling sheet, plunge pool |
| 8 | `hourglass` | sand drains through a rock neck to a crater |
| 9 | `density-sweep` | five crates: two ride high, one awash, one sunk |
| 0 | `zero-g` | pond and heap with gravity off |

Each scene resets by rebuilding its `World` from its builder — the loop is
exact, not a rewind of a recording (~24 s at 4 steps/frame).

## Video output

`--video [dam|heap|seiche|lava|rain]` renders each loop headless from its
fixed best angle (see `best_view` in `src/main.rs`) into
`runs/<scene>/run-<n>/shots/frame-XXXX.png`, plus the same `record.json`
and `series.csv` the live window writes. Stitch one loop with:

```sh
ffmpeg -framerate 30 -i runs/dam/run-1/shots/frame-%04d.png -c:v libx264 runs/dam/run-1/dam.mp4
```

## Per-scene folders

Each `scenes/<name>/` holds its `README.md` (what the engine is asked to do
and what to look for). Each run writes under `runs/<name>/run-<n>/`:

- `record.json`: scene, blurb, world size, steps, mass start/end, refused edits
- `series.csv`: `step,awake,mass,warm,hot` (heat as mean 100 J/m2 units)
- `things.csv`: `step,thing,at_x,at_y,z,bears` (only when bodies exist)
- `limits.txt`: every numerical clamp and what it held back
- `shots/`: PNG sequence (only with `--video`)

Nothing here invents physics: rain is an `Edit` list, floating is the
engine's `press` contact on a `Thing`, lava heat is the engine's own field.

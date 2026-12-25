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

Keys: `1-5` pick a loop, `N` next loop, `Esc` quit. The camera drifts on its
own; there is nothing to steer.

## Loops

| Key | Folder | What to watch |
| --- | --- | --- |
| 1 | `scenes/dam/` | dam break over sand, silt carried downstream |
| 2 | `scenes/heap/` | tall sand heap slumps to its angle of rest |
| 3 | `scenes/seiche/` | seiche wave + a floating crate (`Thing`, no push) |
| 4 | `scenes/lava/` | lava tongue into water, crust and chill |
| 5 | `scenes/rain/` | rain feed soaks a slope until it slips |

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

- `record.json`: scene, blurb, world size, steps, mass start/end
- `series.csv`: step, awake tiles, mass
- `shots/`: PNG sequence (only with `--video`)

Nothing here invents physics: rain is an `Edit` list, floating is the
engine's `press` contact on a `Thing`, lava heat is the engine's own field.

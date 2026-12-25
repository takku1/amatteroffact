# watch3d first review — five loops, all engine-driven

**Date:** 2026-12-24. **Viewer:** [test/watch3d](../../test/watch3d) (sibling of
`test/play3d`, watch-only: no walker, no digging, slow auto-orbit). Every loop
rebuilds its `matter::World` from a builder and steps it; rain, vent feed and
floating go through the engine's own `Edit`/`Thing` paths.

## How to watch

```sh
cd test/watch3d
cargo run --release -- --video        # all five, PNG sequences + logs
cargo run --release                   # live window, 1-5 switch loops
```

Each loop is 240 frames x 8 steps (16 s of matter at 1/120 s). Per-scene runs
live in `runs/<scene>/run-<n>/`: `record.json`, `series.csv`
(step, awake tiles, mass), `shots/frame-XXXX.png`, stitched `<scene>.mp4`
(8 s at 30 fps; `*.mp4` is git-ignored, PNGs too — logs are tracked).

## Results

| Loop | Run | Mass drift | Refused | Awake start -> end | Verdict |
| --- | --- | --- | --- | --- | --- |
| dam (ridge overtop) | run-2 | 0 | 0 | 16 -> 16 | Water overtops and cuts the ridge; still flowing at loop end |
| heap (39° cone) | run-2 | 0 | 0 | 16 -> 0 | Slumps, then sleeps — the loop visibly settles |
| seiche + crate | run-2 | 0 | 0 | 16 -> 16 | Crate floats (drawn from the live `Thing`), still sloshing |
| lava into water | run-1 | 0 | 0 | 16 -> 16 | Lobe spreads with a stalled crust edge; vent still feeding |
| rain on slope | run-2 | 0 | 0 | 16 -> 16 | Toe ponds, runoff crosses the slope; still raining |

Frames were eyeballed for dam, heap, seiche, lava and rain (last frames at
least); three camera angles were fixed after looking (dam was all sky,
seiche showed no crate, rain was all water). Heap's first render never moved
at 29° and slept at once; steepened to ~39° for run-2, which slumps then
sleeps — worth comparing against the sand law's expected rest angle.

## Known gaps in this pass

- The crate is drawn in video and live view but the water-surface
  reconstruction under it is still the play3d `seen()`-less estimate.
- series.csv gained its header only after the first renders; dam/run-2's
  first 24 stale rows were trimmed to the final 240.
- Awake-16-everywhere at loop end for four scenes means the loops reset
  mid-motion by design; longer loops would show whether each settles.

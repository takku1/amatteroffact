# Matter engine: status

**Last updated:** 23 December 2026

**Current phase:** Working prototype. All 29 tests pass; one more records a known fault and is skipped.

**Active focus:** Making layers drag each other ([04](current/04-review-findings.md#known-fault-layers-do-not-drag-each-other)), then ground temperature.

## Architecture summary

`src/matter` is a GPU engine in Rust and wgpu. The world is a grid of columns: rock under six loose layers, with heat, water, dissolved rock, cement and bonds. Fast passes move matter in tiles that are awake; slow passes run heat, minerals and groundwater everywhere. Every change moves whole units, so mass and heat are exact. Ground sleeps for as long as the motion law, asked again from rest, would leave it still.

## Key decisions

| Date | Decision | Why |
|---|---|---|
| 23 Dec 2026 | This project is a matter engine only; one version is kept | Your call |
| 23 Dec 2026 | Best quality at 120 fps, 2 ms for physics | Your call |
| 23 Dec 2026 | Shared bookkeeping, separate laws | One strength number does not fit every material ([02](current/02-mechanisms.md)) |
| 23 Dec 2026 | Sleeping ground is checked with the motion law itself, not with thresholds on strength | The thresholds missed a friction change and were fooled by healing ([04](current/04-review-findings.md)) |
| 23 Dec 2026 | Each tile has a floor height | Land can be any height; sea-level results are the same bits |
| 23 Dec 2026 | Rounding is spread evenly in time, not random | Random rounding errors piled up like a random walk |
| 23 Dec 2026 | Skip deep compaction of sand and pressure melting | Under 2% and 0.01 °C at game depths ([02](current/02-mechanisms.md#not-worth-it-at-this-scale)) |
| 23 Dec 2026 | No feature generators | Landforms must come out of the rules |

## Open problems

1. **Layers do not drag each other.** Snow on sliding sand stays where it was.
2. **Little budget left:** 1.77 to 1.93 of 2 ms with 1.1 million columns awake.
3. **Memory:** 308 bytes per column. Giving most of it only to awake tiles is not built.
4. **Erosion** has not been compared with an experiment.
5. **Open sea** never sleeps.

## Deprecated

Moved to `docs/archive/2026-12-23-before-matter-engine/`, which is kept locally and not in this repository:

- `src/layers`, the older four-material solver: replaced by `src/matter`.
- Particle, cost and budget probes: their question is answered.
- Research on games, rendering and mixing objects with particles: outside a matter engine.

## Documents

| File | What it answers |
|---|---|
| [01 Matter engine](current/01-matter-engine.md) | What it is, proof, speed, limits. **Start here** |
| [02 Mechanisms](current/02-mechanisms.md) | Every physical effect: built, next, or not worth it |
| [04 Review findings](current/04-review-findings.md) | The outside review, tested claim by claim: fixed, open, declined |
| [03 Sources](current/03-sources.md) | What was read, and how closely |

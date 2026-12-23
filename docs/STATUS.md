# Matter engine: status

**Last updated:** 23 December 2026

**Current phase:** Working prototype. All 24 tests pass.

**Active focus:** Ground temperature, then frost and heat cracking.

## Architecture summary

`src/matter` is a GPU engine in Rust and wgpu. The world is a grid of columns: rock under six loose layers, with heat, water, dissolved rock, cement and bonds. Fast passes move matter in tiles that are awake; slow passes run heat, minerals and groundwater everywhere. Every change moves whole units, so mass and heat are exact. Ground sleeps while its last answer still holds, and wakes when its strength, shape or water changes.

## Key decisions

| Date | Decision | Why |
|---|---|---|
| 23 Dec 2026 | This project is a matter engine only; one version is kept | Your call |
| 23 Dec 2026 | Best quality at 120 fps, 2 ms for physics | Your call |
| 23 Dec 2026 | Shared bookkeeping, separate laws | One strength number does not fit every material ([02](current/02-mechanisms.md)) |
| 23 Dec 2026 | One wake-up check for all causes | Matches never-sleeping ground in five tests ([01](current/01-matter-engine.md#waking-up)) |
| 23 Dec 2026 | Skip deep compaction of sand and pressure melting | Under 2% and 0.01 °C at game depths ([02](current/02-mechanisms.md#not-worth-it-at-this-scale)) |
| 23 Dec 2026 | No feature generators | Landforms must come out of the rules |

## Open problems

1. **Little budget left:** 1.89 of 2 ms with 1.1 million columns awake.
2. **Memory:** 316 bytes per column. Giving most of it only to awake tiles is not built.
3. **Erosion** has not been compared with an experiment.
4. **Open sea** never sleeps.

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
| [03 Sources](current/03-sources.md) | What was read, and how closely |

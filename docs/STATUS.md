# Matter engine: status

**Last updated:** 23 December 2026

**Main goal:** The ground is matter, not one solid hitbox. Whether you stand, sink, wade, swim, dig or chip must come from the material's properties and its state at that moment (wet, frozen, loose, cemented), never from a surface type.

**Current phase:** Working prototype. All 42 tests pass; one more records a known fault and is skipped.

**Active focus:** Layers now drag each other ([05](current/05-contacts.md)). Next: win back the time it costs when everything moves, then compare erosion with an experiment.

## Architecture summary

`src/matter` is a GPU engine in Rust and wgpu. The world is a grid of columns: rock under six loose layers, with heat, water, dissolved rock, cement and bonds. Fast passes move matter in tiles that are awake; slow passes run heat, minerals and groundwater everywhere. Every change moves whole units, so mass and heat are exact. Ground sleeps for as long as the motion law, asked again from rest, would leave it still.

## Key decisions

| Date | Decision | Why |
|---|---|---|
| 23 Dec 2026 | This project is a matter engine only; one version is kept | Your call |
| 23 Dec 2026 | Best quality at 120 fps, 2 ms for physics | Your call |
| 23 Dec 2026 | Shared bookkeeping, separate laws | One strength number does not fit every material ([02](current/02-mechanisms.md)) |
| 23 Dec 2026 | Sleeping ground is checked with the motion law itself, not with thresholds on strength | The thresholds missed a friction change and were fooled by healing ([04](current/04-review-findings.md)) |
| 23 Dec 2026 | All layers at a face are solved together, with equal and opposite pushes | Braking against the ground lost momentum. Other methods were further off ([05](current/05-contacts.md#methods-compared)) |
| 23 Dec 2026 | Four solver rounds kept, although three are faster | Correct answers before speed |
| 23 Dec 2026 | Each tile has a floor height | Land can be any height; sea-level results are the same bits |
| 23 Dec 2026 | Rounding is spread evenly in time, not random | Random rounding errors piled up like a random walk |
| 23 Dec 2026 | Skip deep compaction of sand and pressure melting | Under 2% and 0.01 °C at game depths ([02](current/02-mechanisms.md#not-worth-it-at-this-scale)) |
| 23 Dec 2026 | No feature generators | Landforms must come out of the rules |

## Open problems

0. **Nothing can stand on or push the ground yet.** The engine has the strengths and weights this needs, but no body that feels them or presses back. The main goal depends on it.
1. **Over budget when everything moves:** 2.3 to 2.8 ms for 1.0 million columns, from 1.6. With 1.1 million awake out of 16.8 it is 1.83 to 2.02 of 2 ms, and slow steps go over.
2. **Lava on mud turns square on coarse cells** ([05](current/05-contacts.md#known-faults-and-limits)).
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
| [05 Contacts](current/05-contacts.md) | How layers drag each other: rule, method, proof, cost, faults |
| [03 Sources](current/03-sources.md) | What was read, and how closely |

# Matterbaby: status

**Last updated:** 24 December 2026 (repo renamed from `amatteroffact` to `matterbaby`; old URL redirects)

**Main goal:** The ground is matter, not one solid hitbox. Whether you stand, sink, wade, swim, dig or chip must come from the material's properties and its state at that moment (wet, frozen, loose, cemented), never from a surface type.

**Long-term:** Adaptive matter. Columns are the first way of writing matter down, not the last ([09](current/09-representations.md)).

**Current phase:** Working prototype. 59 tests pass; three more record known faults and are skipped.

**Active focus:** Two investigations with separate owners. *Contact* ([10](current/10-contact-state.md)): how a body and the matter under it act on each other. *Time* ([12](current/12-time-steps.md)): how matter moves through time, energy accounts, hidden limits. Both found the same fault: the engine does not hold the true state of a body on soft ground (problem 14). Waiting behind them, in the engine: an order of layers that belongs to the place; a first try exists but splinters layers. In [`research/`](../research/README.md): the same law at every size, for changing how closely matter is worked out ([09](current/09-representations.md#next-in-this-order)).

## Architecture summary

`src/matter` is a GPU engine in Rust and wgpu. The world is a grid of columns: rock under six loose layers, with heat, water, dissolved rock, cement and bonds. Fast passes move matter in tiles that are awake, touching only the layers that are there, which are also all that takes memory; slow passes run heat, minerals and groundwater everywhere. Every change moves whole units, so mass and modelled heat are exact. Ground sleeps while the motion law would leave it still, and a solid thing is weight on the columns under the same laws.

## Key decisions

| Date | Decision | Why |
|---|---|---|
| 23 Dec 2026 | This project is a matter engine only; one version is kept | Your call |
| 23 Dec 2026 | Best quality at 120 fps, 2 ms for physics | Your call |
| 23 Dec 2026 | Shared bookkeeping, separate laws | One strength number does not fit every material ([02](current/02-mechanisms.md)) |
| 23 Dec 2026 | Sleeping ground is checked with the motion law itself, not with thresholds on strength | The thresholds missed a friction change and were fooled by healing ([04](current/04-review-findings.md)) |
| 23 Dec 2026 | All layers at a face are solved together, with equal and opposite pushes | Braking against the ground lost momentum. Other methods were further off ([05](current/05-contacts.md#methods-compared)) |
| 23 Dec 2026 | A solid thing is only weight on the columns; no surface types | One rule gives standing, sinking, floating and chipping ([06](current/06-solid-things.md)) |
| 23 Dec 2026 | The contact solver allows for slips that turn, and starts from the last step | Wrong answers fell from 0.51% to none in 100,000 real stacks ([05](current/05-contacts.md#cost)) |
| 23 Dec 2026 | Solver steps are written out, never looped over a varying count | Friction takes a third of the time: 1.21 to 0.39 ms ([07](current/07-execution.md)) |
| 23 Dec 2026 | No special programs per situation yet | They save almost nothing while moving data is the limit ([07](current/07-execution.md)) |
| 23 Dec 2026 | One plane per number, and empty layers are skipped | Same bits, 18 to 71% less time ([08](current/08-storage.md)) |
| 23 Dec 2026 | Memory comes in pages from a pool; short of room, the world pauses whole | Nothing can be lost, and results stay the same bits ([08](current/08-storage.md#the-page-pool)) |
| 23 Dec 2026 | Rules that depend on material numbers are written out when the shader is built | General at no cost; loops over all pairs made a step 14 to 40% slower |
| 23 Dec 2026 | Edit lists come in two kinds: column by column, or all or nothing | Running short of room must never be a surprise ([08](current/08-storage.md#the-page-pool)) |
| 23 Dec 2026 | Layers are never reordered by a density sort | Your call. Contact, strength and history decide ([09](current/09-representations.md)) |
| 23 Dec 2026 | Experiments live in `research/`, apart from the engine; failed methods stay as evidence | Your call: results must be checkable by others ([research](../research/README.md)) |
| 23 Dec 2026 | No other method replaces the column engine until it shows a measured gain | Your call ([09](current/09-representations.md)) |
| 23 Dec 2026 | A column is a way to store matter, not what matter is | Leaves room for gaps, repeats and volumes ([08](current/08-storage.md#the-storage-contract)) |
| 23 Dec 2026 | Keep the six layers; no separate composition model yet | Rock, sand and cemented sand already share one rock and differ by structure ([02](current/02-mechanisms.md#composition-and-structure)) |
| 23 Dec 2026 | Each tile has a floor height | Land can be any height; sea-level results are the same bits |
| 23 Dec 2026 | Rounding is spread evenly in time, not random | Random rounding errors piled up like a random walk |
| 23 Dec 2026 | Skip deep compaction of sand and pressure melting | Under 2% and 0.01 °C at game depths ([02](current/02-mechanisms.md#not-worth-it-at-this-scale)) |
| 23 Dec 2026 | No feature generators | Landforms must come out of the rules |
| 24 Dec 2026 | End-state decided: MatterBaby is a versioned library Gaia consumes, not a port source | Gaia keeps no second copy of the same mechanisms ([directive](current/reviews/2026-12-24-corrected-dynamics-directive.md)) |
| 24 Dec 2026 | Hold the corrected-dynamics line: no tolerance edits to green a fix | Tests may validate a defect, not matter; each change needs physical or numerical justification ([directive](current/reviews/2026-12-24-corrected-dynamics-directive.md)) |
| 24 Dec 2026 | The 55 m launch was the retune teleport; the residual is pit support + gauge, not damping | Relative critical damping stays: absolute damping broke pick energy and push momentum ([10](current/10-contact-state.md)) |
| 24 Dec 2026 | Serial CI; one GPU target per step; 22 m launch tracked as ignored regression | Multi-target runs flake on device contention ([ci](../../.github/workflows/ci.yml)); banked checkpoint tag `contact-p1a-teleport-cure` |
| 24 Dec 2026 | Forced-outcomes audit adopted as the refactor backlog; slot order (A1/B1) goes last | Generalize data first (A6/A8/A9, A2, A4); keeps C1–C3/C6–C7 hold the 2 ms budget ([audit](current/reviews/2026-12-24-forced-list.md)) |
| 24 Dec 2026 | Atlas verdicts stand: 22 credible, 26 partly, 9 incorrect, 3 inconclusive, 13 unsupported of 73 | Verdicts are judgements from numbers and pictures, not all against exact values ([atlas](current/experiments/README.md), `tools/experiments/assessments.json`) |
| 24 Dec 2026 | Confirmed defects graduate into regression tests; object physics before new physics | Conservation alone cannot catch added motion (exp 59); visual plausibility is not validation |
| 24 Dec 2026 | Contact and time steps have separate owners; no support force is added just to stop the hidden fall | Your call. The cure must follow from body, ground, contact shape and material law solved together ([12](current/12-time-steps.md#handoff-to-the-contact-work)) |

## Open problems

1. **Six named layers in a fixed order.** No gaps, repeats, caves or overhangs. Prototypes exist outside the engine ([09](current/09-representations.md)).
2. **Lava falling steeply onto mud spreads square,** and finer cells do not cure it ([05](current/05-contacts.md#known-faults-and-limits)).
3. **Adaptive runs do not pay yet:** coarser cells everywhere are two to three times as good at the same cost ([09](current/09-representations.md#why-the-adaptive-run-drifts)).
4. **Erosion** has not been compared with an experiment. **Total energy** is tested never to rise, but not booked: only heat is.
5. **Open sea** never sleeps.
6. **Solid things get thrown** off snow, failing sand and thawing ice, by a metre to over a kilometre. Soft ground and rock steeper than 0.6 next to them count as walls ([atlas](current/experiments/README.md), 09, 12, 46, 58 to 60).
7. **Runs with solid things do not always repeat.** They part in the last digit of a thing's sideways speed, from the same inputs, so a race is unlikely. Rounding it helped in a first test, but that is a clue and not a fix ([11](current/11-what-the-data-says.md#3-runs-that-do-not-repeat)).
8. **Ground water leaks up through mud,** as its level ignores what lies on top (atlas, 62). It is also up to 7 times too slow in coarse ground, as a limit on flow is hit without a warning ([11](current/11-what-the-data-says.md#4-ground-water-too-slow)).
9. **Tall water breaks up:** speeds stop at half a cell per step, and an 80 m dam piles into spikes (atlas, 34).
10. **Heat stays in its column,** and ice, crust and ground do not insulate or freeze (atlas, 48 to 52).
11. **Solid things** do not turn, touch each other or go under water. Snow does not pack under them ([06](current/06-solid-things.md#not-built-yet)).
12. **No CI.** Test and timing claims rest on committed docs and records, not on independent runs; the atlas runner fails on conservation breaks but a surprising scene is not a failing test.
13. **Launch residual.** The retune teleport is gone (55 m class), but crates still hop off sloshing snow (22 m in exp 59, 3 m single-crate): ground heaves into the pit, the pit floor loses support past half a cell of rim, the gauge dives, uniform depth restores support and the spring ejects. Fixing support needs side-vs-below contact geometry (P3 position work); rushing it broke damp-sand prints twice. Height is ground-locked by construction while in contact; the crate's true state is the unobserved (z, v).
14. **A thing on soft ground falls out of sight.** The contact spring carries only part of its weight, and the reported height hides that. It feeds all the false energy into the ground, and is the likely source of the launches. Carrying the weight from first touch was tried and rejected. A smaller time step only hides it ([12](current/12-time-steps.md#where-the-energy-comes-from)).
15. **Limits that change answers without a warning:** speed, ground water, contact stiffness and more ([12](current/12-time-steps.md#every-limit-in-the-engine)).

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
| [06 Solid things](current/06-solid-things.md) | Standing, sinking, floating, sliding, chipping: one rule, proof, gaps |
| [07 Execution](current/07-execution.md) | Where the time goes, special programs, which limits are which, next architecture |
| [08 Storage](current/08-storage.md) | Only the matter that exists: what is built, schemes compared, steps to free arrangements |
| [09 Representations](current/09-representations.md) | The same matter in different forms: experiment, contract, methods, named rules to remove |
| [11 What the data says](current/11-what-the-data-says.md) | All results together: what holds, what does not, and what to fix first |
| [12 Time steps](current/12-time-steps.md) | Where false energy comes from, what limits a step, every built-in limit |
| [Atlas of experiments](current/experiments/README.md) | 73 natural scenes with pictures: what the engine gets right, wrong and cannot do. Open `index.html` there |
| [03 Sources](current/03-sources.md) | What was read, and how closely |
| [Forced-outcomes audit](current/reviews/2026-12-24-forced-list.md) | Which outcomes are typed in vs emergent; the refactor order |
| [10 Contact state](current/10-contact-state.md) | Unified P1b+P3 program: facts, hypotheses, experiment matrix, acceptance |

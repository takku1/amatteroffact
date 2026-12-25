# Matterbaby: status

**Last updated:** 24 December 2026 (repo renamed from `amatteroffact` to `matterbaby`; old URL redirects)

**Main goal:** The ground is matter, not one solid hitbox. Whether you stand, sink, wade, swim, dig or chip must come from the material's properties and its state at that moment (wet, frozen, loose, cemented), never from a surface type.

**Long-term:** Adaptive matter. Columns are the first way of writing matter down, not the last ([09](current/09-representations.md)).

**What it is:** a material-centric multiphysics engine, "matter engine" for short ([14](current/14-programming-model.md)).

**Current phase:** Working prototype. 93 tests pass; four more record known faults, are skipped, and run separately in CI.

**Active focus:** *Bodies in matter* ([23](current/23-a-body-in-matter.md)): a body now takes up room in water, mud and lava, and grips by its strides; `test/play3d` uses it. Next is matter with places round a body, so that sand can bury it. *Contact* ([15](current/15-what-a-column-must-know.md)): a column must remember its sideways stress, and a body must meet the ground without a spring. Joined, both work in one line of columns outside the engine, on mud, sand and water. In a copy of the engine the stored stress held loads but broke slopes, and cost too much. Of three forms compared without time steps, only the volume gets piles, cuts and loads right ([16](current/16-slip-inside-ground.md)). Whether a simple form still suffices is now asked in three answers: two cheap proofs settle 71% of states, slices judge the rest, and none of 505 known wrong verdicts got through ([17](current/17-when-a-form-suffices.md)). The volume moves: mud and cuts are near known values, **sand is not** ([18](current/18-ground-in-motion.md)). The present sand law is unsound: waves in it grow. Strength that grows with speed cures that only below a grain's size. Next: a sand law with a length in it, contact that lets go, water's own test. *Programming model* ([14](current/14-programming-model.md)): questions and single-meaning numbers are in; materials come from a file, and a new one within the six families needs no code. They carry units and sources. One sand under two names must behave as one: 14.7% off is now 3.2%, and nothing in a prototype whose layers belong to no material ([19](current/19-partitions.md)). Next there: that prototype in the engine, then any order. Tile stepping waits for a measured gain.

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
| 24 Dec 2026 | Serial CI; one GPU target per step; 22 m launch tracked as ignored regression | Multi-target runs flake on device contention ([ci](../.github/workflows/ci.yml)); banked checkpoint tag `contact-p1a-teleport-cure` |
| 24 Dec 2026 | Forced-outcomes audit adopted as the refactor backlog; slot order (A1/B1) goes last | Generalize data first (A6/A8/A9, A2, A4); keeps C1–C3/C6–C7 hold the 2 ms budget ([audit](current/reviews/2026-12-24-forced-list.md)) |
| 24 Dec 2026 | Atlas run again on `76278e7`: 21 credible, 29 partly, 7 incorrect, 3 inconclusive, 13 unsupported of 73 | 11 scenes changed, all with solid things; five verdicts reviewed from new pictures, four changed ([atlas](current/experiments/README.md)) |
| 24 Dec 2026 | Confirmed defects graduate into regression tests; object physics before new physics | Conservation alone cannot catch added motion (exp 59); visual plausibility is not validation |
| 24 Dec 2026 | Steps by tile are not built | On paper they beat one step for all in 4 of 67 scenes, and larger steps cost accuracy in proportion ([12](current/12-time-steps.md#ways-to-step)) |
| 24 Dec 2026 | The engine asks for Vulkan by name | Under load it was given DirectX, where the shader does not compile |
| 24 Dec 2026 | Contact and time steps have separate owners; no support force is added just to stop the hidden fall | Your call. The cure must follow from body, ground, contact shape and material law solved together ([12](current/12-time-steps.md#handoff-to-the-contact-work)) |
| 24 Dec 2026 | Official description and programming model approved, with corrections | Your call ([14](current/14-programming-model.md)) |
| 24 Dec 2026 | One owner for contact and time steps; the spring is not tuned further | Your call. The form itself may be questioned ([15](current/15-what-a-column-must-know.md)) |
| 24 Dec 2026 | No wedge strength per face | Right under a sharp edge, over ten times too strong under a tapered load ([15](current/15-what-a-column-must-know.md#a-cure-that-looked-right-and-is-wrong)) |
| 24 Dec 2026 | Flat tiles stay. If volume regions come: octree of small blocks inside them. Tensor compression and neural networks put off | Counted and tested on our own field ([09](current/09-representations.md#which-tree-if-any)) |
| 24 Dec 2026 | Two tracks: research, and engine work that does not wait for it. Materials are data | All tests pass; 48 scenes keep their verdicts ([14](current/14-programming-model.md#done-materials-from-a-file)) |
| 24 Dec 2026 | A form is judged by whether it can express the state, by a test for each mechanism | Not by events, motion or distance to a player ([17](current/17-when-a-form-suffices.md)) |
| 24 Dec 2026 | Contract with Gaia, version 2, approved; MatterBaby chooses the form of storage | Published in Gaia as commit `6154090224f7`. If no form fits, that is reported ([14](current/14-programming-model.md#matterbaby-and-gaia)) |
| 24 Dec 2026 | Slices inside a column are not the cure for slopes and deep sand | They halve what a cut can stand. An adequate form must pass weight sideways too, also in ground at rest; which form is open ([16](current/16-slip-inside-ground.md)) |
| 24 Dec 2026 | Stored stress not put into the engine | With many rounds it holds loads close to theory, but loose piles stand at 2.5 instead of 0.7, and a step takes over three times as long with 4 rounds |
| 24 Dec 2026 | Gaia's stacks and confined liquids are a candidate for the second form, not chosen | To be compared with columns and volumes; no code taken yet |
| 24 Dec 2026 | The stored sideways stress is built here, not in Gaia | Laws of matter live in one place; Gaia tests it against its own cases |
| 24 Dec 2026 | Every limit is counted and reported | A numerical limit must never pass for nature ([12](current/12-time-steps.md#every-limit-in-the-engine)) |
| 24 Dec 2026 | A layer is what its numbers say, not where it stands. Weight that rounding moves is booked | Any mix of grains and pastes in three layers; no slower ([14](current/14-programming-model.md#done-a-layer-is-what-its-numbers-say)) |
| 24 Dec 2026 | Changing how matter is shared out among names must change nothing. Tested beside keeping weight | It found grains counted as a load on themselves ([19](current/19-partitions.md)) |
| 24 Dec 2026 | A body takes up room in what flows; no swimming, mud or ice modes. Burial needs matter with places, so points near a body are tried next | One law gives floating, diving and getting stuck ([23](current/23-a-body-in-matter.md)) |
| 24 Dec 2026 | MatterBaby is a matter kernel, not a voxel/particle/planet engine; reuse patterns, migrate to nothing | Nexus/MPM top investigation, bricks 9, Rapier/Salva reference only, Bevy never the kernel; nothing cloned or benchmarked yet ([24](current/24-external-solvers-and-volumetric-architecture.md)) |
| 24 Dec 2026 | Buoyancy emerges from contact pressure, never imposed; contacts are booked springs, never teleports | Volumetric bench f0–f3 green: penalty contact, exact ledgers, 2.7% wall-fold floor, no wall convergence without ghost nodes ([26](current/26-volumetric-first-contact.md)) |
| 25 Dec 2026 | Contact is one static law (traction σ·n, pool-distributed reaction) + ghost-completed stencils + soft grid kinematics; drag, spring, prescription, ghost-mass retired | Bench f0/f1/f2/f3 green (f1 @32 needs 2× window; f2 floater emerging, sinker settled 0.264 with jacket-trace residual) ([26](current/26-volumetric-first-contact.md)) |
| 25 Dec 2026 | Matter state separates from constitutive law: phase/microstructure are particle state, J dispatches on phase, cohesion derives from porosity | Bench f4 granular burial green first run (light rests on sand, heavy buries, separation 0.207, same stack, no new branches); f0/f1 unaffected ([26](current/26-volumetric-first-contact.md)) |
| 25 Dec 2026 | f5 elastic green (ordering + rebound); stiff-EOS f2 rerun clean (jacket absent at K, sinker creeps not stalls); density split intrinsic vs bulk | Bench f0-f5 green; compact-support reaction adopted (run G green, sinker deeper at 0.209) ([26](current/26-volumetric-first-contact.md)) |
| 25 Dec 2026 | Naive explicit projection rejected (sign bug fixed, then EOS-fight proven); projection opt-in only; equilibrium audited nodally, not just by bins | Sign was +source (anti-projection, NaN); fixed solver still agitates (double-counted volume response). f1-c residual mean 1.07, max 25.3 m/s^2 over 4313 nodes while bins pass — local cancellation, not well-balanced equilibrium ([29](current/29-execution-ledger.md)) |
| 25 Dec 2026 | Constraint-pressure split validated: first hydrostatic PASS without EOS pressure force; fringe-noise exclusion was the key | SIMPLE-update + omega 0.1 + jv-from-pp closure + eroded mask: bins 77-90%, vmax 0.049, div source down 10x. Split carries the pressure; EOS double-count gone ([29](current/29-execution-ledger.md)) |

## Open problems

1. **Six named layers in a fixed order.** No gaps, repeats, caves or overhangs. Prototypes exist outside the engine ([09](current/09-representations.md)).
2. **Lava falling steeply onto mud spreads square,** and finer cells do not cure it ([05](current/05-contacts.md#known-faults-and-limits)).
3. **Adaptive runs do not pay yet:** coarser cells everywhere are two to three times as good at the same cost ([09](current/09-representations.md#why-the-adaptive-run-drifts)).
4. **Erosion** has not been compared with an experiment. **Total energy** is tested never to rise, but not booked: only heat is.
5. **Open sea** never sleeps.
6. **Solid things do not yet stand right.** They are no longer thrown high (scene 59: 55 m before, 4 cm now), but ground stands round them in thin spikes, slow impacts leave no mark, and 4 t and 8 t sink equally deep. Soft ground and rock steeper than 0.6 of a cell next to them count as walls ([atlas](current/experiments/README.md), 09, 12, 46, 58 to 60).
7. **Runs with solid things do not always repeat.** The avalanche with two boulders gave three answers in four runs, alike to the centimetre. They part in the last digit, in one line of arithmetic with equal inputs. A race before that line is ruled out; the cause is not known ([12](current/12-time-steps.md#runs-that-part-in-the-last-digit)).
8. **Ground water leaks up through mud,** as its level ignores what lies on top (atlas, 62). It is also up to 7 times too slow in coarse ground, as a limit on flow is hit without a warning ([11](current/11-what-the-data-says.md#4-ground-water-too-slow)).
9. **Fast water is held back:** speeds stop at half a cell per step. A 20 m dam runs 16% short, and an 80 m dam piles into spikes. With small enough steps the engine follows the exact solution ([12](current/12-time-steps.md#a-dam-against-the-exact-solution)).
10. **Heat stays in its column,** and ice, crust and ground do not insulate or freeze (atlas, 48 to 52).
11. **Solid things** do not turn or touch each other, and loose ground cannot bury them: a column does not say what lies over a body. A test outside the engine can ([23](current/23-a-body-in-matter.md#sand-that-buries-a-test-outside-the-engine)). Snow does not pack under them.
12. **CI has not been seen to run.** The workflow is there and covers all six suites and the known faults, but I could not read its results. A surprising scene is not a failing test.
13. **Launch residual.** The retune teleport is gone (55 m class), but crates still hop off sloshing snow (22 m in scene 59 before `76278e7`; 4 cm there now, 1.3 cm for the single crate, whose energy test still fails): ground heaves into the pit, the pit floor loses support past half a cell of rim, the gauge dives, uniform depth restores support and the spring ejects. Fixing support needs side-vs-below contact geometry (P3 position work); rushing it broke damp-sand prints twice. Height is ground-locked by construction while in contact; the crate's true state is the unobserved (z, v).
14. **A thing on soft ground falls out of sight.** The contact spring carries only part of its weight, gravity speeds up that hidden fall, and the reported height hides it. Under water the bed therefore lets go of a body late (known-fault test). Two cures were tried in copies and rejected ([12](current/12-time-steps.md#two-remedies-that-were-tried-and-rejected)).
15. **Limits still change answers,** but no longer in silence: `World::limits` counts them. They act in 53 of 73 scenes, most often in ground water and the contact rounds ([12](current/12-time-steps.md#every-limit-in-the-engine)).
16. **Single steps go over 2 ms.** In 66 of 73 scenes 99% of steps stay under 1 ms, but in 6 scenes a single step took more than 2 ms, up to 5.2 ([atlas](current/experiments/README.md#time-of-a-step)). Whether that is the engine or the system around it is not known.
17. **`research/tunnel` cannot be built:** only two of its source files are here.
18. **What ground bears is wrong.** Mud gives way at 0.1 to 0.25 of its strength, and should hold about 6 times. Sand under a load that fades bears more the finer the cells, without end ([15](current/15-what-a-column-must-know.md)).
19. **Columns slide as one block.** So sand bears in proportion to the depth of its layer; real ground goes by the width of the load. Neither block nor sliding slices get piles, cuts and sand all right ([16](current/16-slip-inside-ground.md)).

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
| [12 Time steps](current/12-time-steps.md) | Energy by cause, ways to step compared, every built-in limit, why runs part |
| [Atlas of experiments](current/experiments/README.md) | 73 natural scenes with pictures: what the engine gets right, wrong and cannot do. Open `index.html` there |
| [03 Sources](current/03-sources.md) | What was read, and how closely |
| [Forced-outcomes audit](current/reviews/2026-12-24-forced-list.md) | Which outcomes are typed in vs emergent; the refactor order |
| [20 play3d findings](current/20-play3d-findings.md) | Driving a crate in 3D: engine contract notes, reproduced faults, perf |
| [14 Programming model](current/14-programming-model.md) | What the engine is, in fixed words; today's code against it. Approved |
| [15 What a column must know](current/15-what-a-column-must-know.md) | Contact: what is missing in the columns, two cures tried outside the engine |
| [16 Slip inside ground](current/16-slip-inside-ground.md) | Block, slices and volume compared on piles, cuts and loads |
| [17 When does a form suffice?](current/17-when-a-form-suffices.md) | Three contracts; signs that a simple form no longer suffices, scored on 400 grounds |
| [18 Ground in motion](current/18-ground-in-motion.md) | The volume form with time, energy account, unloading and loading; open fault in sand |
| [19 One sand under two names](current/19-partitions.md) | Sharing matter out among names must change nothing: what broke it, what was mended, and layers that belong to no material |
| [22 Water one can swim in](current/22-water-one-can-swim-in.md) | The goal for water: feel, look, order of work |
| [23 A body in matter](current/23-a-body-in-matter.md) | Floating, diving, mud, slopes: what the engine does now; how sand can bury; which form for what |
| [13 One height for a thing](current/13-canonical-contact-gauge.md) | Why height and sag drift apart; a planned cure, since tried and rejected |
| [10 Contact state](current/10-contact-state.md) | Unified P1b+P3 program: facts, hypotheses, experiment matrix, acceptance |
| [21 Watch3D findings](current/21-watch3d-findings.md) | Outside review adjudicated claim by claim against the code; fix list |
| [27 Watch3D torture lab](current/27-watch3d-torture-lab.md) | 91-experiment catalog, capability gates, 29 running loops, results |
| [28 Matter revamp plan](current/28-matter-revamp-plan.md) | Audit → phased rebuild plan with 2024–25 research, gates, owners |

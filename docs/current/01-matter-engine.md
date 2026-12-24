# 01 The matter engine

**One system for rock, rubble, sand, mud, lava, water, ice, snow and cement.** Materials differ only in their numbers. Mass and heat balance exactly. Ground at rest costs almost nothing.

Code: `src/matter`. Results are from 23 December 2026 on the RTX 4090. The number of tests is kept in the [status](../STATUS.md).

![All materials after two minutes](images/island-3-later.png)

*Lava runs off a snowy peak, past a weak cliff, into the sea. Mass and heat are off by exactly 0. Earlier: [start](images/island-1-start.png), [20 s](images/island-2-lava.png).*

## How it is organised

| Part | What it is | Where |
|---|---|---|
| **Properties** | Fixed numbers per material | `Material`, `Params` |
| **State** | What each column holds and remembers | `Column`, `held` |
| **Behaviour** | Worked out from both, never stored | `strength()`, `wet_grip()`, `frozen()` |
| **Transfers** | Whole units leave one place and arrive in another, weighing the same | `commit`, `warm`, `seep` |

Not everything obeys one strength equation. Lava uses viscosity, groundwater uses Darcy's law, and grains under uneven load use Rankine's side pressures. What they share is the bookkeeping. [02](02-mechanisms.md) lists every law.

## State

| Each column remembers | Used for |
|---|---|
| Rock and six layer depths | Shape and weight |
| Heat in lava, water and melting snow | Temperature, and how much is frozen |
| Water between the grains | Damp sticks, soaked slips |
| Sand and rock carried by open water | Erosion, solubility |
| Rock dissolved in the ground's water | Moves with groundwater |
| Cement between the grains | Binds them, slows seepage |
| Bonds, 0 to 1, for rubble, sand, mud and snow | Memory of breaking and healing |

## The mineral cycle

1. Water dissolves rock, up to a limit.
2. It carries the rock, above ground or through the ground.
3. When water dries, the extra crystallises: as rock on bare rock, as cement between grains.
4. Cement strengthens the ground and narrows its gaps.
5. Gaps nine tenths full turn the ground back into rock.
6. Fresh water dissolves cement again, and the ground weakens.

Nothing is scripted. In a test, a cemented bank stands dry, then falls after 105 s of fresh water.

## Solid things

A foot or a crate is weight on the columns, and nothing more. It stands on rock, sinks in mud and floats on water because of what is under it. [06](06-solid-things.md) has the proof and the gaps.

## Waking up

**Sleeping means nothing would move, not that nothing is changing.** Heat, groundwater and minerals keep running on sleeping ground.

Every 64 steps the engine asks the motion law about sleeping ground: starting from rest, would any layer move? If so, the tile wakes. The cause does not matter, so new mechanisms need no wake rule of their own.

Open water is the exception. It has no grip, so it would always move a little. It wakes when its depth changes by 0.05 mm or its bed by 1 mm.

Tested against ground that never sleeps. Both start moving at the same check:

| Cause | Asleep | Never sleeps |
|---|---|---|
| Ice melts | 62 | 62 |
| Groundwater rises | 200 | 200 |
| Cement dissolves | 93 | 93 |
| Snow loses its hold | 59 | 59 |
| Earth is piled on | 25 | 25 |
| Friction is lowered while running | 1 | 1 |
| Cement dissolves while mud above it heals | 16 | 16 |

## Checks

| Check | Result | Exact |
|---|---|---|
| Mass and heat, everything at once | Off by 0 | 0 |
| Dam break | 0.22% mean depth error | – |
| Bonded bank height on 20, 10, 5 cm cells | 1.02, 0.96, 0.93 m | 0.90 m |
| Snow riding on sliding sand | Both 1.962 m/s | 1.962 m/s |
| 250 kg afloat in water | 0.2476 m deep | 0.2485 m |
| Cemented bank height | 1.86 m | 1.80 m |
| Slope slides, dry and soaked | 0.61, 0.31 | 0.60, 0.30 |
| Snow slab lets go | 1.36 m | 1.36 m |
| Drying in 640 s | 0.1423 mm | 0.1418 mm |
| Salt dissolved after 100 s | 0.633 | 0.632 |
| Dissolved rock after drying | All kept: 99.5% is cement, the rest is in the last damp | – |
| Salt carried through a bank | Average unchanged; single columns wander up to 1.1% | 0 |
| Round heaps, six cases | Within 0.5 m along and across the grid; lava on mud needs finer cells | Equal |
| Energy, six stacks | Never rises | – |

## Speed

One step per frame at 120 fps. Budget: 2 ms.

| World | Time |
|---|---|
| 1.0 million columns, all six layers moving | **1.32 ms** |
| 4.2 million, all six layers moving | 5.0 ms (over budget) |
| 16.8 million (1 km²), all asleep | 0.23 to 0.28 ms |
| 16.8 million, 0.28 million awake | 0.43 ms |
| 16.8 million, 1.1 million awake | **1.02 ms** |
| 64 solid things | 0.07 to 0.10 ms, plus the matter they stir |

- **There is room again.** Usual steps stay well under 2 ms; the slowest single ones measured took 1.8 to 2.3. [08](08-storage.md) has the spread and how it was won. Other programs on the GPU can still push steps over.
- **Memory:** up to 318 bytes per column with room for everything. With room only for what is there, 69 for sand and mud mostly at rest ([08](08-storage.md#the-page-pool)).

## What the tests taught us

- **The lava streaks had two causes, both now fixed.** They were not a grid error.
  1. Lava squeezed sand out sideways as if sand were liquid, and dug trenches for itself. Real grains carry uneven loads. Adding that cut roughness on the island from 16% to 3%.
  2. Heavy lava on lighter mud is unstable when layers cannot swap. The two now push with the lighter of their weights, as if sorted by density.
- **Sleeping tiles replayed old flows.** Matter was lost or repeated in rare cases. Now only running tiles count.
- **Rounding down starves small flows.** Slow seepage left its salt behind, up to 13%. Flows now round up or down in turn, spread evenly in time. Random rounding was tried first: fair on average, but its errors piled up.
- **Only carried goods that move are now stored and read.** That cut the busy case from 2.56 to 1.87 ms.
- **The graphics driver (621.01) crashes on some valid shader loops.** The code marks where this shaped it.

## Limits

- **Lava on mud turns square on coarse cells.** See [05](05-contacts.md#known-faults-and-limits).
- **Depth.** A column may reach 1600 m above its tile's floor, and fresh lava 390 m deep. More is refused at the start and reported (`Ledger::strained`) if it builds up later.
- **Fixed stacking order.** No sand on snow, no lava under a crust, no caves or overhangs.
- **Only lava and water have a temperature.** Ground cannot freeze or crack from heat.
- **A choppy sea never sleeps.** It needs a cheaper wave method.
- **Sand spreads too far** in fast collapses. The partial fix is in the local archive (not in this repository), not in the engine.
- **Dissolved rock forgets its kind.** It always returns as the local rock.
- **Broken rock becomes rubble,** never falling blocks.
- **Many numbers are typical values, not fitted,** including how fast cement dissolves.

## Run it

In `src/matter`:

- `cargo test --release` runs the checks.
- `cargo run --release -- bench` times it, and `-- profile` times every pass.
- `cargo run --release -- island <folder>` saves the pictures.
- `cargo run --release -- experiments [folder] [names]` runs the 73 scenes of the [atlas](experiments/README.md), about ten minutes for all. `names` are parts of scene names, with commas. Then, from the top folder, `py tools/experiments/atlas.py` draws them (needs numpy and Pillow).

# 04 The outside review, tested

An outside review of commit `5f06db8` read the code but did not run it. Its main claims were tested here on 23 December 2026. Tests are in `src/matter/tests/limits.rs`.

**In short:** the review was right about height, sleeping and random rounding. It missed two worse faults: deep lava froze by itself, and layers do not drag each other. The first is fixed, the second is not.

## Fixed

| Fault | Before | Now |
|---|---|---|
| **Height limit** (review) | 3000 m was silently stored as 2147 m | Each tile has a floor. A world 3 km up gives the same bits as one at sea level |
| **Lava heat limit** (new) | 100 m of lava at 1150 °C started at 663 °C and froze within 5 s | Refused at the start, reported if it builds up |
| **Sleeping ground missed a friction change** (new) | Never moved | Moves at the same check as ground that never sleeps |
| **Healing hid weakening** (new) | About 2 s late | On time |
| **Random rounding piled up** (review) | Salt in a never-sleeping pond wandered up to 0.84 mm | 0.28 mm |

### Why sleeping was fooled

The old check added the strengths of all layers into one number and woke the ground when that fell by a fiftieth. A layer growing stronger could cancel one growing weaker, and friction was not in the sum.

The new check runs the motion law from rest. It uses the law's own numbers, so solid layers have no separate list of causes to keep up to date. It also takes 8 bytes less per column.

This replaces the review's "validity contract", which would store allowed ranges of load, heat and pressure. Ranges must be guessed for each cause. Asking the law does not need them.

**What it guarantees:** solid layers are checked every 64 steps (0.53 s), with a tolerance of a thousandth of the push. **What it does not:** open water still uses thresholds, and there is no proven bound on the final error.

### Two old tests passed partly by luck

- **Salt coming back from a dried pond:** the limit of 0.2 mm per column held only because the pond slept at the right moments. With other sleep settings the old engine gave 0.47 to 0.84 mm. The limit is now 0.4 mm, 3% of what dissolved. The engine gives 0.32.
- **Drying:** 256 columns were too few for a 3% limit. It now uses 4096, with the same limit.

## Known fault: layers do not drag each other

Sand sliding at 1.9 m/s leaves the snow on top of it hanging still. Every layer brakes against the fixed ground instead of the layer below, so the push that should pass between them is lost to the ground. This is the real problem behind the review's point that momentum is not booked.

**Fix:** solve friction for the whole stack at once, with equal and opposite pushes between layers. [Published layered models](https://arxiv.org/pdf/0901.3887) do this for viscous drag. Dry friction is harder, because layers can also stick together.

**Not a quick change:** passing the push only upwards would create energy. It also has to fit in what is left of the 2 ms. The skipped test `snow_rides_on_sliding_sand` is its goal.

## Not a fault, or not now

| Review's point | Answer |
|---|---|
| **Total energy is not booked** (rated P0) | True, but small. Sand falling 10 m warms by about 0.1 °C if all of it becomes heat. Height and motion energy are already tested never to rise |
| **Dissolved rock forgets its kind** | True. All kinds weigh the same, so mass is right. Fix it when a game needs it |
| **Fixed layer order** | True, and the largest limit. It needs a second way of storing matter. Not started |
| **Learned corrections** | Too early. Erosion has not been compared with an experiment yet |
| **Scores out of 10** | Opinion. Not used |

## Is it new?

- [Su and others, 2023](https://kuiwuchn.github.io/rtsw.html) already simulate sand and water on height fields in real time. A related [Tencent patent application](https://patents.justia.com/patent/20240338503) exists. Its claims were **not** read; a lawyer should before any sale.
- One short search found no published sleep check that re-runs the motion law. That is weak evidence, not proof that it is new.

## Next, in order

1. Make layers drag each other.
2. Compare erosion with a published experiment.
3. Store loose layers only for awake tiles, to cut memory.
4. Prototype one case the layers cannot hold, such as a lava crust over flowing lava, and move matter there and back with nothing lost.

# What the data says, and what to fix

24 December 2026. Drawn from all 73 scenes of the [atlas](experiments/README.md), 58 of them run again at a half or quarter time step, and the experiments in [`research/`](../../research/README.md). No engine code was changed for this.

**In short:** flowing water, sliding sand, heaps and lava hold up: a finer step gives the same answer. Three things do not: ground under a heavy thing, ground water in coarse ground, and very deep water.

**Corrected the same day in [12](12-time-steps.md):** the shaking ground is a fault of the contact, not of the time step. Smaller steps only hide it.

## What to fix, in this order

| | Fault | Cause | Fix to try |
|---|---|---|---|
| 1 | Ground under a heavy thing never comes to rest | The contact spring carries too little of the weight, and the block falls out of sight: **measured** ([12](12-time-steps.md#where-the-energy-comes-from)) | Solve block and ground together |
| 2 | Things are thrown | The same hidden fall, coming back | The same. In work in [10](10-contact-state.md) |
| 3 | Runs with things do not repeat | Last digit of the sideways speed: **measured**, not a race | Round that speed and the push on the ground to a fixed grid |
| 4 | Ground water up to 7 times too slow in coarse ground, without a warning | A limit on flow per slow step: **measured** | Run it more often where the limit is hit, and count each time it is |
| 5 | Ground water leaks up through mud | Water sealed under mud has no pressure of its own: from reading the code | Pressure in full ground, as in the [passage prototype](09-representations.md#pressure-in-filled-passages) |
| 6 | Deep water breaks up | Speed limit of half a cell per step, and no check on wave speed: **measured** | Smaller steps there, or an implicit solve |
| 7 | Heat stays in its column | No such pass exists | Heat between columns, and insulating ice and crust |
| 8 | Sand on snow, oil on water | Fixed order of layers | [Order by place](09-representations.md#next-in-this-order); the prototype still splinters |

Fixes 1 and 2 are one. Fixes 4 and 5 touch the same pass.

## Which scenes hold up at a finer step

| Same answer, within about 10% | Changes |
|---|---|
| Heaps and collapses (19 to 24), cliffs (06), chute (28), emptying bin (26), glacier (54) | Every scene with things in it: 08, 09, 12, 13, 46, 47, 58, 59, 61 |
| Waves in a basin (31, 32), jump (30), wake (35), syrup (36) | Seepage (14) |
| Dam burst (03), river (02), mudflow (11), beach (67, 69) | Reservoirs of 20 and 80 m (34) |
| Lava (10, 70), volcano (71), flood (63) | |

- **The same answer is not the right answer.** The tall collapse (20) reaches 5.1 m at every step, where experiments give 3.4. That is a limit of the law, not of the step.
- **Repaired since:** 01, 04, 05, 16, 17, 29 and 38 poured a fixed amount *per step*, so a finer step poured more ([12](12-time-steps.md#seven-repaired-scenes)).
- **Not run at a finer step:** 41, 42, 44, 48, 50 to 53, 55, 56, 60, 66, 68, 72 and 73.

## 1. Ground under a load

Motion left in the ground 4 to 5 s after a block is set down on 1 m of dry sand, 0.1 m cells:

| Load | 1/120 s | 1/240 s | 1/480 s |
|---|---|---|---|
| 2 and 4 t/m² | 0 J | 0 | 0 |
| 8 t/m² | **1,715 J** | 5 | 0 |
| 16 t/m² | **1,924 J** | 14 | 0 |
| 32 t/m² | **1,397 J** | 12 | 5 |
| 64 t/m² | **2,199 J** | 1 | 1 |

- **In scene 58 the energy never stops growing:** 195,000 J after 4.5 s. At a quarter step it dies out.
- **Why no test caught it:** mass and heat stay exact while this happens. Only a check that motion dies out can see it.
- **With 0.2 m cells** it is mostly gone, but one of 18 runs still kept 2,074 J. A smaller step only stiffens the contact spring; it does not cure this ([12](12-time-steps.md#the-cause)).
- **A simple rule failed:** wave speed × step / cell does not predict which runs go wrong.

## 2. Things thrown

At a quarter step the ground is calm, yet a block still ends 269 m up in 58, and crates rise 2.8 m in 59 instead of 22 m. So a smaller step does not cure it.

## 3. Runs that do not repeat

Twelve identical worlds with one crate on snow, stepped side by side:

- **They part by 1 to 3 in the last place of the crate's sideways speed.** The heights, slopes, grips and flows that go into it are the same bits, and so is the summed force.
- **So a race in reading the ground is unlikely,** and stronger barriers did not help: 9 of 11 worlds still parted. **Newer:** it mostly happens with shaders the graphics driver already knows ([12](12-time-steps.md#runs-that-part-in-the-last-digit)).
- **It mostly shows when several programs share the GPU.** Why the arithmetic then rounds differently is not known. I first suspected the driver swapping in a newly optimised shader. Four fresh shaders gave no sign of it.
- **Rounding helped:** 0 of 132 worlds parted, against 8 of 132 without. Those 8 may be only a few separate events, so this needs a longer test.
- **It also means** a crash or a throw can differ between runs without anything else being wrong.

## 4. Ground water too slow

| Time step | Water through the bank after 15 minutes (14) |
|---|---|
| 1/120 s | 0.00 m³ |
| 1/240 s | 0.25 |
| 1/480 s | 0.49 |

The bank needs 0.009 m²/s, and the limit allows 0.00135 with 0.1 m cells. The default sand reaches the limit at 1.35 m of wet depth, the default rubble at 0.14 m. With 0.25 m cells both can be six times deeper. The atlas called this scene inconclusive for being too short; the limit is the real reason.

## 6. Deep water

| Reservoir | Exact front | 1/120 s | 1/240 s | 1/480 s |
|---|---|---|---|---|
| 1 m | 4.9 m/s | 4.5 | 4.5 | 4.5 |
| 5 m | 12.7 | 10.5 | 11.0 | 11.0 |
| 20 m | 26.7 | 17.0 | 23.0 | 23.0 |
| 80 m | 54.7 | 17.5 | 33.5 | 48.0 |

About 90% of the exact speed is what the method can reach; the rest is the step.

## In the point research

- **The energy account hid a fault of its own.** In the loose collapse the time step *adds* as much energy as the relaxation takes out: about 103% of what the soil gave up. At a quarter step it is 25%. The front moves by only 3%, but the two should not have to cancel. To be fixed before the point method goes further.
- **The bank is not converged.** What falls goes 0.202, 0.194, 0.195, 0.210, 0.204 m³ as cells shrink: no trend, so errors under about 0.01 m³ mean little.
- **Water still overlaps rock** in 10 columns of the low tunnel test.

## Tests to add

1. Ground under 8 to 64 t/m² comes to rest within 5 s.
2. Twelve equal worlds stay equal, with other programs on the GPU.
3. Seepage gives the same volume at half the step.
4. The runner counts how often a limit on speed or on ground water is hit.

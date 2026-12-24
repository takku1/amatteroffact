# 15 Contact: what a column must know

24 December 2026. **Question:** can columns carry a body rightly at all, or is the form itself the fault?

**Answer:** columns can, but not with what they hold today. Two things are missing, and neither is a better spring.

| Missing | What it causes | Cure, tested outside the engine |
|---|---|---|
| **Sideways stress.** A column knows only the weight on it | Ground that holds by strength gives way at 0.1 to 0.25 of its strength; it should hold about 6 times | Two more numbers per layer that remember it |
| **A shared surface.** Body and ground meet through a spring | Hidden fall, sag of metres, launches | Body and ground may not overlap; the pressure is whatever that needs |

**Nothing of this is in the engine yet.** Both work together in one line of columns. In a copy of the engine the stored stress [held loads but broke slopes](#in-a-copy-of-the-engine-not-good-enough), at too high a cost. Overhangs, turning over and pushing in from the side still need another form ([09](09-representations.md)).

## What the engine's ground can bear

A square plate of 0.8 m on mud 1.6 m deep, strength 5 kPa, no friction. Sinking of the ground after 3 s, mm. Theory for deep ground: a strip holds 2 + π = 5.14 times the strength ([Prandtl's value](https://rke.abertay.ac.uk/en/publications/revisiting-the-undrained-bearing-capacity-factor-nc-of-rough-stri/)), a square about 1.2 times that (textbook shape factor, not looked up).

| Load / strength | 0.1 | 0.25 | 0.5 | 1 | 2 | 4 | 6 |
|---|---|---|---|---|---|---|---|
| **Engine**, 0.2 m cells | 0 | 36 | 102 | 215 | 423 | 606 | 938 |
| **Engine**, 0.1 m cells | 7 | 40 | 105 | 206 | 429 | 591 | 904 |
| **Engine**, 0.067 m cells | 9 | 41 | 101 | 205 | 431 | 578 | 921 |
| Should be | 0 | 0 | 0 | 0 | 0 | 0 | about to go |

- **Why:** a load that ends at a cell's side pushes on that one side. Strength resists only along the foot of the layer, over one cell. So finer cells hold *less*: in theory cell / depth times the strength.
- **Grains do better,** as they have Rankine's wedges beside the load. Dry sand first gives way at 16, 8 and 4 times its reference load with 0.2, 0.1 and 0.067 m cells; textbooks give roughly 6 to 10. So sand depends on the cell too.
- **This explains** part of "everything sinks in mud". It is a wrong law and not a numerical limit, so smaller steps do not help.

Run: `cargo run --release --bin bear` in `research/steps`. Output: [bear.txt](../../research/steps/results/bear.txt).

## A cure that looked right and is wrong

**Tried in a copy:** give strength the same wedge that grains have, up to 4 times the strength at each face ([patch](../../research/steps/attempts/wedge-per-face.patch)). One general law, no names, no new number.

The plate test liked it: nothing moved up to about 2 times the strength, it gave way before 4, and the cell no longer mattered ([output](../../research/steps/results/bear-wedge-per-face.txt)).

**Rejected.** A load that tapers off crosses many faces, and each would hold 4 times the strength. One line of columns shows it. Load at which ground gives way, as a multiple of its strength:

| Load ends | Law | 0.4 m | 0.2 m | 0.1 m | 0.05 m | Exact here |
|---|---|---|---|---|---|---|
| **Sharply** | Engine | 0.31 | 0.19 | 0.06 | 0.06 | 4 |
| | 4c at every face | 4.31 | 4.19 | 4.06 | 4.06 | 4 |
| | **Stress carried** | 4.19 | 4.06 | 4.06 | 4.06 | 4 |
| **Over 1.6 m** | Engine | 1.06 | 1.06 | 1.06 | 1.06 | 5 |
| | 4c at every face | 17 | 33 | over 64 | over 64 | 5 |
| | **Stress carried** | 5.06 | 4.94 | 4.94 | 4.81 | 5 |
| **Over 3.2 m** | Engine | 2.06 | 2.06 | 2.06 | 2.06 | 6 |
| | 4c at every face | 34 | over 64 | over 64 | over 64 | 6 |
| | **Stress carried** | 5.94 | 5.81 | 5.81 | 5.69 | 6 |

"Exact here" is for a line of columns that slide on their foot: 4 + taper / depth. Real ground under a sharp edge holds 5.14, so **columns fall 22% short even when solved well**, on the safe side.

The faces between grains use the same per-face rule today, and fail in the same way ([below](#sand)).

## Carrying the sideways stress

Each layer keeps the difference between its sideways and its upright stress.

- Squeezing raises it, stretching lowers it.
- It can never pass what the material bears: Rankine's two limits, from friction and strength. Without friction that is ±2 × strength.
- Ground is pushed by differences in *sideways* stress.

**It has to be remembered.** The same ground under the same weight can press sideways by any amount between the limits, depending on what happened before. Models of avalanches meet this too: [Savage and Hutter's](https://www.cambridge.org/core/journals/annals-of-glaciology/article/limiting-stress-states-in-granular-avalanches/78DDF0B93FB08AFF17FEC1D8FF1E66D4) takes one of the two limits, by whether the flow stretches or squeezes, and has a jump where it changes (read in summary only).

**Corrected:** I wrote that a load at rest pushes on nothing until the limit is reached. That is not so. A column cannot be squeezed, so a new load first presses sideways as hard as it presses down. The ground must stretch a little before it holds, and that little is what costs work below.

### Sand

Load at which dry sand gives way, kPa, friction 0.6, in one line of columns:

| Case | Law | 0.4 m | 0.2 m | 0.1 m | 0.05 m | Exact here |
|---|---|---|---|---|---|---|
| **Sharp edge,** 1.6 m deep | Engine | 160 | 130 | 119 | 116 | 110 |
| | **Stress carried** | 154 | 130 | 119 | 113 | 110 |
| **Load fades over 0.64 m** | Engine | 271 | 514 | 851 | 1,493 | 205 |
| | **Stress carried** | 253 | 215 | 204 | 201 | 205 |

- **The engine's sand has the fault that mud was spared:** under a load that fades it bears more the finer the cells, without end. A test in Gaia's copy of the law found the same: 521, 996 and 1,852 kPa at 0.4, 0.2 and 0.1 m (their measurement).
- The stored stress cures it with the same rule as for mud.

### Seen from above

Load at which the ground gives way under a plate, 1.6 m deep, 0.05 m cells:

| | Strip | Square | Square turned by 45° | Round | Exact for columns |
|---|---|---|---|---|---|
| Mud, × strength, two numbers | 4.01 | 4.01 | 4.01 | 4.01 | 4 |
| Mud, with shear as a third | 4.01 | 4.01 | 4.04 | 4.05 | 4 |
| Sand, kPa, two numbers | 114 | 114 | 114 | 114 | 110 |
| Sand, with shear as a third | 114 | 114 | 115 | 115 | 110 |

**Two numbers per layer and column are enough.** Shear changes the answer by 1%, and the grid's direction does not show.

### What columns still get wrong

**In sand, the layer's depth decides, and it should not.** A column slides as one block over its whole depth.

| Depth of sand | 0.8 m | 1.6 m | 3.2 m |
|---|---|---|---|
| Columns bear, kPa | 55 | 110 | 219 |

Real ground slips along a surface about as deep as the load is wide, so on deep sand the depth stops mattering. For a strip 1.6 m wide a textbook value is about 220 kPa (factor 17.5, from memory, unchecked). So columns are too weak on thin sand and too strong on sand much deeper than the load is wide. Mud does not have this fault: 4.0 at 1.6 and at 3.2 m.

**More cells do not cure it.** It needs ground that can slide on a surface inside a layer: several layers of the same matter, or volumes. That is a limit of this form, as asked for in the review.

## A body without a spring

One line of columns, 1 m deep, a body 1.6 m wide. The one speed is found at which weight, pressure and ground agree.

| Case | Result | Reference |
|---|---|---|
| 4 t/m² on strong ground | **Sinks 0, carries 100.00% from the first step,** at every step and cell | 0. The engine: 1.04 m of hidden fall after 1 s |
| 0.3 t/m² on water | Floats 0.285 m deep | 0.281 (Archimedes) |
| 4 t/m² on weak ground | Sinks 0.83 m and stops, 1% apart between cells and steps | None |
| Dropped 0.5 m on strong ground | Marks 5.8, 8.4 and 8.4 cm at 1/120, 1/480, 1/240 with half cells | **None, and the step matters:** 30% too shallow at 1/120 |
| Overlap | None | None |
| Most energy added in one step | 0.03% of the body's own, on water; 0 on ground | 0 |

- **One position.** Gravity, contact, ground and the reported height use the same number. There is no sag to hide.
- **It is a known idea:** pressure under a floating body as the answer to "water may not rise above its underside" ([Lannes](https://arxiv.org/pdf/1609.06136), [Godlewski and others](https://hal.archives-ouvertes.fr/hal-01871708v1); abstracts only, the papers could not be opened). Using it on ground with strength is my step.
- **Given, not found:** this test is told where the edge of the load is and gives it 4 times the strength there. The next one is not.

Run: `cargo run --release` in `research/contact`. Output: [contact.txt](../../research/contact/results/contact.txt).

## Both together

The same line of columns, 0.1 m cells, 1/120 s, 16 rounds. Nobody tells it where the load ends.

| Ground | Load, t/m² | Columns can bear | Sinks after 1 s | after 6 s | Carried |
|---|---|---|---|---|---|
| Mud, 20 kPa | 4 | 9.0 | **6.5 mm** | 6.5 mm | 100% |
| Sand | 4 | 18.3 | **8.2 mm** | 8.2 mm | 100% |
| Sand | 12 | 18.3 | 56 mm | 56 mm | 100% |
| Sand | 25 | 18.3 | **Gives way:** 242 mm | 353 mm | 100% |
| Mud, 5 kPa | 4 | 2.2 | **Gives way:** 801 mm | 836 mm, at rest | 100% |
| Mud, 20 kPa, dropped 0.5 m | 4 | 9.0 | 253 mm | 253 mm | 100% |
| Water | 0.3 | – | Floats 284 mm deep on average | exact: 281 | 100% |

- **What must hold holds, what must not gives way,** then stops where the ground pushed up beside it is enough. Nothing drifts, nothing is thrown.
- **No run ever has more energy than it began with.** Single steps gain up to 0.23% of the body's own energy, in the drop.
- A stiff body bears more than an even load, as pressure rises towards its middle. "Can bear" allows for that.

**The price: ground gives before it holds.** How far is a matter of rounds, not of nature:

| Rounds per step, mud 20 kPa | 1 | 4 | 8 | 16 | 32 |
|---|---|---|---|---|---|
| Plain, mm | 276 | 85 | – | 21 | – |
| **Leaning on from the last round,** mm | – | 62 | 22 | **6.5** | 1.4 |

- **Finer cells need more:** 29 mm at 0.05 m with the same 16 rounds. Steps four times smaller need fewer: 0.4 mm.
- The give comes once, as the load arrives. After that the remembered stress holds, and further rounds have nothing to do.
- 16 rounds everywhere would be far too slow: `friction` alone takes 0.46 ms for a million columns. They are needed only near bodies and where a load is new. What that costs was [then measured](#in-a-copy-of-the-engine-not-good-enough).

Run: `cargo run --release -- joined` in `research/contact`.

## In a copy of the engine: not good enough

The stored stress, without the new body, was put into a private copy of the engine and run on the GPU, in rounds of push, contact and stress within each step. **It cures the loads, breaks slopes, and costs too much. It does not go in.**

**Loads: cured.** Load on a strip of 1.6 m, put on the columns directly, ground 1.6 m deep. Deepest sink after 3 s, cells of 0.1 m, Rankine's limits:

| Ground, load | Engine now | 4 rounds | 16 rounds | 48 rounds | Exact limit |
|---|---|---|---|---|---|
| Mud, 1 × strength | 132 mm | 10 | 1 | 0 | holds below 4 |
| Mud, 3.6 × | 542 mm | 103 | 28 | 3 | |
| Mud, 4.4 × | 627 mm | 219 | 96 | 91 | gives way above 4 |
| Sand, 100 kPa, sharp | 0 | 1,555 | 122 | 4 | holds below 110 |
| Sand, 140 kPa, sharp | 1,381 mm | 1,575 | 1,573 | 1,571 | gives way above 110 |
| Sand, 250 kPa, fading over 0.64 m | **0, wrong** | 509 | 280 | 12 | gives way above 205 |

Cells of 0.2, 0.1 and 0.05 m agree much better than before. With too few rounds, sand that should hold fails entirely, so unfinished rounds do not only cost a few millimetres. Under the fading load of 250 kPa sand gives way slowly: 88 mm at the finest cells with 48 rounds. With the shear at the foot in the limits, mud does the same as before, but sand under a sharp load fails at half its limit (714 mm at 50 kPa, 16 rounds).

**Slopes: broken.** Eight rounds, two forms of the limit:

| Test | Exact | Engine now | Rankine's limits | With the shear at the foot |
|---|---|---|---|---|
| Steepest part of a pile of rubble | 0.7 | passes | **2.53** | **3.28** |
| Cut that just stands, 0.2 m cells | 0.90 m | passes | 1.27 | 0.46 |
| Cemented bank | 1.80 m | passes | 1.68 | 1.20 |
| Slope at which sand slides, dry / soaked | 0.60 / 0.30 | passes | dry never slid | 0.52 / 0.28 |
| Heap of sand, along the grid / across | equal | passes | 7.9 / 7.6 m | **15.4 / 9.4 m** |

- **Why, for Rankine's limits:** ground that presses sideways with only a part of its weight can lie steeper by that part: 0.7 / 0.27 = 2.57, and 2.53 was measured.
- **The shear at the foot narrows the limits** (Mohr's circle). By calculation the steepest slope is then exactly the friction. In the engine it is not, the pile gets worse and spreads along the grid. **Why has not been found;** the calculation is for a smooth slope with one shape of stress.
- **What both have in common:** a step of 33 cm in loose sand stays between two cells of 20 cm. The ground beside it props the *whole* block, while in truth the top slides off over it. For that a layer needs two speeds, one above the slip and one below. **It is the same fault as with depth: a column moves as one block.**

**Time:** ms per step, median / 95% / 99% / worst of 640, and only without any saving of rounds:

| World | Engine now | 1 round | 4 rounds |
|---|---|---|---|
| 1.0 M columns, all moving | 1.35 / 1.70 / 2.07 / 2.42 | 1.72 / 2.19 / 2.49 / 2.79 | 4.44 / 5.13 / 5.29 / 5.71 |
| 1.1 M of 4.2 M awake | 0.90 / 1.22 / 1.42 / 1.52 | 1.21 / 1.56 / 1.93 / 2.02 | 2.90 / 3.60 / 3.74 / 3.87 |
| 64 things wading | 0.67 / 1.01 / 1.28 / 1.72 | 0.77 / 1.24 / 1.59 / 2.02 | 1.40 / 2.60 / 3.05 / 3.27 |

- Each further round costs about 0.9 ms for a million columns. **16 rounds everywhere would take about 15 ms;** the goal is 2. The runs with 8 and 16 rounds were cut off by my time limit.
- **Memory:** four more numbers per layer and cell in this version. A world of 16.8 M columns no longer fits in one buffer of the GPU.
- **Sleep:** loaded ground came to rest and piles slept. Six tests of waking on time passed. One test of sleep failed, 1,003 of 1,024 tiles stayed awake; the cause is not known.

**Not measured:** wake propagation, moving and repeated loads, momentum and energy in the copy, rounds only where they are needed.

Files: `stored-stress-rankine` and `stored-stress-foot-shear` in [attempts](../../research/steps/attempts), [loads](../../research/steps/results/hold.txt), [times](../../research/steps/results/stored-stress-time.txt).

## What a contact must keep apart

| | Today | With both cures |
|---|---|---|
| Support from below | Spring | Pressure from not overlapping |
| Holding from the sides | Grains only, per face | Carried stress |
| Elastic give | None; the spring's sag looks like it | A few mm from unfinished rounds. **Not** the real give of the ground |
| Lasting mark | Matter that moved | The same |
| Friction, stickiness | At the underside | The same |
| Buoyancy | From displaced liquid | Follows from the pressure |
| Pressure of water in the ground | None | **None** |
| Numerical overlap | Metres, hidden | None |

## Next

1. ~~Both cures together, with grains.~~ Done above. ~~Two directions.~~ Done for ground under a load that stands still.
2. **Still open in one line:** slopes, several layers on each other, calm ground that must sleep.
3. ~~A copy of the engine with the stored stress.~~ Done, rejected as it stands.
4. **The decision this leaves:** slopes and deep sand fail for one reason, a layer that moves as one block. More rounds or other limits do not touch that. The next trial is therefore ground that can slip inside a layer: first two speeds per layer (above and below the slip) in one line of columns, on the pile, the cut, the strip and the three depths. Beside it the same cases on volumes, as reference.
5. **Rounds only where they are needed** are worth building once a law passes the slopes.

**To pass before it enters the engine:** a load at rest neither sinks nor drifts, whatever the step; bearing within 25% of theory at three sizes of cell, for sharp *and* tapered loads; no energy added; all tests as they are, unchanged; at most 10% more step time.

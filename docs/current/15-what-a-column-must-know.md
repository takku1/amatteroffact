# 15 Contact: what a column must know

24 December 2026. **Question:** can columns carry a body rightly at all, or is the form itself the fault?

**Answer:** columns can, but not with what they hold today. Two things are missing, and neither is a better spring.

| Missing | What it causes | Cure, tested outside the engine |
|---|---|---|
| **Sideways stress.** A column knows only the weight on it | Ground that holds by strength gives way at 0.1 to 0.25 of its strength; it should hold about 6 times | One more number per layer and direction that remembers it |
| **A shared surface.** Body and ground meet through a spring | Hidden fall, sag of metres, launches | Body and ground may not overlap; the pressure is whatever that needs |

**Nothing of this is in the engine yet.** Overhangs, turning over and pushing in from the side still need another form ([09](09-representations.md)).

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

The faces between grains use the same per-face rule today. Whether a tapered load on sand is held too well has not been tested.

## Carrying the sideways stress

Each layer keeps the difference between its sideways and its upright stress.

- Squeezing raises it, stretching lowers it, in proportion to a stiffness.
- It can never pass what the material bears: ±2 × strength, and for grains Rankine's active and passive limits.
- Ground is pushed by differences in *sideways* stress. A load at rest makes none until the limit is reached.

**It has to be remembered.** The same ground under the same weight can press sideways by any amount between the limits, depending on what happened before. No rule can work it out from today's state. Models of avalanches meet this too: [Savage and Hutter's](https://www.cambridge.org/core/journals/annals-of-glaciology/article/limiting-stress-states-in-granular-avalanches/78DDF0B93FB08AFF17FEC1D8FF1E66D4) takes one of the two limits, by whether the flow stretches or squeezes, and has a jump where it changes (read in summary only).

**What it will cost, not measured:**

- Two more numbers per layer and column, only where a load or slope needs them.
- **Stiffness is limited by the step:** below about 260 kPa at 0.1 m and 1/120 s, softer than most real ground. Ground would give by a few per cent before it holds. The load it bears does not depend on this; the give does, and must be reported.
- Shear between the two directions is left out, so a corner may be wrong.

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
- **Given, not found:** this test is told where the edge of the load is and gives it 4 times the strength there. With the carried stress that should follow by itself. **The two have not been run together.**

Run: `cargo run --release` in `research/contact`. Output: [contact.txt](../../research/contact/results/contact.txt).

## What a contact must keep apart

| | Today | With both cures |
|---|---|---|
| Support from below | Spring | Pressure from not overlapping |
| Holding from the sides | Grains only, per face | Carried stress |
| Elastic give | None; the spring's sag looks like it | Stiffness of the carried stress, softened by the step |
| Lasting mark | Matter that moved | The same |
| Friction, stickiness | At the underside | The same |
| Buoyancy | From displaced liquid | Follows from the pressure |
| Pressure of water in the ground | None | **None** |
| Numerical overlap | Metres, hidden | None |

## Next

1. Both cures together in one line of columns, with grains, layers and slopes. It must pass every row above.
2. Two directions, with a square plate against 6 times the strength.
3. Only then the engine: carried stress first, as it changes ground without any body, then the body.

**To pass before it enters the engine:** a load at rest neither sinks nor drifts, whatever the step; bearing within 25% of theory at three sizes of cell, for sharp *and* tapered loads; no energy added; all tests as they are, unchanged; at most 10% more step time.

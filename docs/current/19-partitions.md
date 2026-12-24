# 19 One sand under two names

Cut one sand into two materials with the same numbers, and nothing may change. **This now stands beside keeping weight as a test of the whole engine.** An engine that fails it invents physics out of how matter is described, and would do so again each time ground is split, refined or handed to another form.

**Where it stands:** the worst case fell from 14.7% of the sand in the wrong place to 3.2% in the engine, by mending two faults in one law. A prototype outside the engine brings it to nothing, and keeps real borders between materials.

## What was wrong in the engine

A block of sand, 4 m wide and 2 m high, falls apart. Share of it that ends elsewhere than it does as one sand:

| Laid out as | Before | Now |
|---|---|---|
| Side by side | 0.5% | 0.5% |
| One on the other | 4.5% | 1.2% |
| A trace below, 1 in 1000 | 2.9% | 0.1% |
| A trace above, 1 in 1000 | 0.1% | 0.1% |
| Stripes, 4 cells wide | 4.9% | 1.2% |
| Stripes, 1 cell wide | 11.5% | 2.7% |
| Slanted stripes | 13.1% | 2.6% |
| Chequered, 4 cells | 6.8% | 1.8% |
| Chequered, 1 cell | **14.7%, does not fall** | **3.2%, falls** |
| At random | 8.4% | 2.1% |

**Two faults, both of the kind "counts layers, not matter":**

1. **A pile held itself up twice.** Grains can carry an uneven load without being squeezed out from under it, such as a crate or a bank of mud. The law also counted *grains lying on grains* as such a load. One sand never got that support; the same sand in two layers did. Now only what is not grains counts as a load, and the weight of all grains above goes into what the pile can hold. Crates still stand, and all tests pass.
2. **The front gripped too little.** At a face, a layer's own weight was taken from the side it comes from, but the weight above it was the mean of both sides. At a front, where one side is empty, that is half.

**Two trials that failed:** comparing loads at one common height (chequered 10.7%, one on the other worse, one sleep test broken); and the first correction alone, which leaves a trace below at 4.8%.

**What is left cannot be mended by a law.** Each material has a fixed place in the column, so where two sands lie side by side one must always slide *under* the other.

**What it did to the 73 scenes:** books balance, no verdict changed. 27 are the same bits, 41 differ by less than matters, 5 by more. A step takes about 1.6% longer (median of 18 cases, −3 to +6%).

| Scene | Change |
|---|---|
| Wave on a beach | One 4 t crate goes 2.7 m instead of 0.1 m. See below |
| Plate loads | The two plates that break through end at 0.62 and 0.71 m instead of 0.67 and 0.67 m. The loads that stand still stand |
| Impacts | One of four craters 0.05 instead of 0.02 m deep at rest |
| Gravel and sand | 0.63 instead of 0.57 m³ of sand left, of 12.96 |
| Rising water table | Slumps 0.61 instead of 0.63 m |

Only the first was traced.

### A crate that hung on rounding dust

The crate stands on sand alone, where the corrections should change nothing. Yet in 12 starts, micrometres apart, it now goes 1.6 to 3.6 m, and in 46 earlier runs it always stayed at 0.1 m.

- The old way of adding up left a load of a few tenths of a gram per square metre where there is none. The new way gives zero.
- **In the old engine, dropping only loads below 10 g/m² gives 1.9 to 3.0 m as well.** Nothing else was changed.
- Adding a small steady hold instead of the dust does not bring 0.1 m back, so how dust turns into metres is not known.

**So neither number can be trusted. The contact makes a 4 t crate depend on grams.** This is a fault of its own, apart from runs that do not repeat ([STATUS](../STATUS.md)), and any scene with heavy things in moving water shares it.

## The cure: layers that belong to nobody

A layer has two jobs today: it says *who* matter is, and it is the *resolution* of motion in height. The prototype ([bodies.py](../../research/bodies/bodies.py)) parts them:

- **Levels** are a fixed number of moving layers, each with its own speed. They belong to no material.
- **Contents** are amounts of each material in a level, carried along with it.
- **Where two levels differ in friction, their border stays on that interface.** Where they are alike it slides to even thickness. Friction between two levels is that of the weaker.

| Test | Slots, as today | 1 level | 3 levels |
|---|---|---|---|
| One sand under two names, worst of 13 layouts | 16.5% | 1.6e-14% | 3.4e-13% |
| – largest difference in speed at the end | – | 1e-17 m/s | 2e-17 m/s |
| Layers in turn, A B A | Cannot be stored | Same | Same |
| Second sand 0.001 less friction, chequered | 0.21% | 0.036% | 0.036% |
| – 0.1 less friction | 4.4% | 3.8% | 3.8% |

(Slots in the prototype lack the engine's law for uneven loads, so their numbers are not the engine's.)

**So names count for nothing, and nearly the same sand is nearly one sand.** This follows from the form and needs no tuning: with equal numbers nothing in the equations knows the contents.

**One shared body is not enough.** On an endless slope of 0.45 the answer is known exactly: matter slides over its lowest contact that is weaker than the slope. Speed after half a second, bottom and top, m/s:

| Ground | Exact | 1 level | 2 | 3 | 4 |
|---|---|---|---|---|---|
| Friction 0.6 under 0.3 | 0 / 0.74 | **0 / 0** | 0 / 0.74 | same | same |
| 0.3 under 0.6 | 0.74 / 0.74 | **0 / 0** | 0.74 / 0.74 | same | same |
| Thin weak seam in the middle | 0 / 1.23 | **0 / 0** | **0 / 0** | 0 / 1.23 | same |
| Weak seams at three heights | 0 / 1.23 | **0 / 0** | 0 / 1.23 | same | same |

- One level averages a slippery layer away and says the slope stands. **That is the price of "a mixture moves as one".**
- Three levels, as many as the engine has places for grains today, got all four right.
- A block with a slippery top, against sharp layers: 2.4% elsewhere with 2 levels, 3.6% with 3. With borders at even heights instead of on the interface, 9.3 and 10.5%.
- One sand in 1, 2, 3, 4 or 6 levels: the same to 0.01%. More levels cost time but change nothing until something differs.

## What others found

- [Fernández-Nieto and others](https://arxiv.org/pdf/1507.06546) built flows of many layers with exchange between them. With constant friction, many layers and one give very similar results; with friction that depends on speed, layers matter. The first is what we see.
- [Gray and Thornton](https://eprints.maths.manchester.ac.uk/193/1/PRS_GrayThornton.pdf) let large and small grains share their speed along the slope but move apart across it. The parts' drift is proportional to how much of the *other* is there and to a number for their difference. In a pure material it is zero, and the two drifts cancel out.

**That gives the rule for parts that move apart:** whatever drives them must vanish when they are alike, and must carry equal amounts both ways. Then sorting by size, settling silt or oil rising through water cannot break this test. *Not built yet.*

I read the sections on the model and the results in both, not every page.

## What it does not show yet

- All materials in the prototype have the same density. Unequal ones are in the equations but not tested.
- **Friction of a mixture is the mean by amount. That is an assumption.** Small round grains between large ones can do otherwise.
- Many thin seams of differing strength need more levels, or a rule that keeps the weakest. A seam thinner than a level is only safe if it gets a level of its own.
- Dry only: no water, cement, bonds, mud or things standing on it.
- Its cost on the GPU is not measured.

## Next

1. **In the engine, beside today's slots:** the three lowest places become levels, with the amounts of each material carried along as silt and cement are now. Up to 6 more numbers for a column that holds three materials at three heights, none where there is one. To be kept only if this test passes to rounding, all other tests pass, and a step costs little more.
2. Then repeated layers and any order follow, since levels have no owner.
3. Then parts that move apart, by the rule above.

**It must not be called done** before mixed ground also behaves as measured mixtures do.

# 18 Ground in motion

The volume form of [16](16-slip-inside-ground.md), now with time: elastic give, lasting strain, weight and inertia. **Mud and cuts come out near their known values. Sand does not yet, and must not be used.** Nothing here is in the engine.

## What was built

Triangles, four to a cell, in two dimensions, with small explicit steps and small strains. Ground gives elastically until shear reaches its strength; beyond that the strain is lasting. **No damping was added.** Every joule put in is stored, moving or lost to lasting strain; what does not add up is shown as *missing*.

## Results

| Case | Result | Known |
|---|---|---|
| Elastic layer, load put on at once: greatest sinking / mean | 3.29 / 1.67 mm | 3.33 / 1.67, exact |
| **Strip on mud,** cells of 100 / 50 / 25 mm | 27.4 / 27.0 / **26.7** kPa | 25.7, exact |
| **Upright cut** without friction, height × weight / strength | Stands at 3.8, falls at 4.0 | 3.78 |
| Sand that widens as it shears, 100 / 50 mm | 290 / 262 kPa, still falling | 190 to 266, proved |
| Sand that does not widen, 100 / 50 mm | 234 / 205 kPa, still falling | None |

**Pressed, let go and pressed again, mud:**

- Letting go is stiffer than the first loading (4.7 against 3.8 MPa/m) and most of the sinking stays.
- Pressed again it carries the same load as before: 26.2 to 27.0 kPa.
- Lifted 8 mm it pulls at the strip (−4 to −6 kPa), because the strip is glued on. **Real contact lets go;** this is a limit of the test.
- Half the speed changes the load by less than 1%.

**Energy:** in mud less than one part in a hundred million is missing, and no step gives back lost energy.

## What is wrong with sand

- **Not settled in cell size:** 11 to 12% less with half the cells.
- **It loses its hold when given time.** Pressed again, the load fell from 230 to 68 kPa. Twelve runs, one thing changed at a time ([why.txt](../../research/motion/results/why.txt)):

| Changed | Load at the end, kPa |
|---|---|
| As it was: 16 s, cells of 100 mm | 68 |
| Step 0.9, half, a quarter | 37, 35, 67: **not the step** |
| 8 / 12 / 24 s for the same sinking | **238** / 118 / 80: **it grows with time** |
| Cells of 50 mm | Falls to 38 already in the *first* loading: **not the reloading** |
| Other sideways stress at the start, strength 100 Pa | 67, 68 |
| Widens a little (0.1), strength 1000 Pa | 261, 287: held for 16 s |

**The law itself is unsound.** For ground that yields, the speeds of small waves were worked out in every direction ([waves.txt](../../research/motion/results/waves.txt)). For friction 0.6:

| Widening | Least wave speed squared, of shear waves |
|---|---|
| 0 | **−0.051** |
| 0.1 | **−0.032** |
| 0.3 | −0.009 |
| 0.6, equal to friction | 0 |

- Below zero a wave does not travel, it grows, and the shorter the faster. **No step and no cell size cures that:** there is no answer for finer cells to near.
- **A little widening only slows it.** That the run with 0.1 held for 16 s proves nothing.
- It is a known fault of laws in which sand widens less than friction asks ([Bigoni and others](https://arxiv.org/pdf/1010.1833)).
- That this is what felled the runs is **likely, not proved:** it fits all twelve, but the growth was not followed wave by wave.
- **The glue under the strip did not matter here:** the load never pulled.
- Sand that widens stores nearly all the work and loses almost none. That follows from the rule and is not how sand behaves. So the proofs in [16](16-slip-inside-ground.md), which use this rule, do not cover real sand strictly.

## Which error is which

| Error | Here |
|---|---|
| **The law** | **Sand: unsound, see above.** Real sand widens a little, then stops. Not modelled |
| Cell size | Mud +4% at 25 mm; sand over 10% |
| Step size | Sand: up to four times smaller, same up to the greatest load. Mud: not tested |
| Unfinished rounds | None: explicit |
| The form | Small strains only: wrong once ground flows far |

## Next

1. **A sand law with a length or a time in it,** since the present one has neither: strength that grows with the speed of shearing, or a shear band some grains wide. And widening that ends as sand nears its critical state. Measured values and the papers first, no number set to make 230 come out.
2. **Contact that can let go,** then a moving load and digging.
3. **Great strains:** cells cannot follow a slide. Points of matter ([09](09-representations.md)) on the same law, compared at equal accuracy.
4. Then water in the ground, confinement, and three dimensions.

Run: `py -3 ground.py mud 0.05 8` in `research/motion`; also `layer`, `sand`, `cut`, `why 0` to `why 11`, and `py -3 waves.py`. Up to 55 s each. [Output](../../research/motion/results).

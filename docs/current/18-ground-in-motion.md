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
- **Pressed again, slowly, it lost its hold once:** 68 kPa with cells of 100 mm at a quarter of the speed, where the quick run gave 230. More energy went missing in that run, too, though little (0.1 J of 13,000). Sand that does not widen is known to have more than one answer to the same load; whether this is that or a fault is **not known.**
- Sand that widens stores nearly all the work and loses almost none. That follows from the rule and is not how sand behaves. So the proofs in [16](16-slip-inside-ground.md), which use this rule, do not cover real sand strictly.

## Which error is which

| Error | Here |
|---|---|
| The law | Real sand widens a little, then stops. Not modelled |
| Cell size | Mud +4% at 25 mm; sand over 10% |
| Step size | Not tested apart from the speed of loading |
| Unfinished rounds | None: explicit |
| The form | Small strains only: wrong once ground flows far |

## Next

1. **Sand:** find out why the slow run lost its hold; smaller steps, finer cells, strength that fades over a set width.
2. **Contact that can let go,** then a moving load and digging.
3. **Great strains:** cells cannot follow a slide. Points of matter ([09](09-representations.md)) on the same law, compared at equal accuracy.
4. Then water in the ground, confinement, and three dimensions.

Run: `py -3 ground.py mud 0.05 8` in `research/motion`; also `layer`, `sand`, `cut`. Up to 25 s each. [Output](../../research/motion/results).

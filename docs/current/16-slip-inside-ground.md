# 16 Slip inside ground

What must a way of storing ground know, so that piles, cuts and loads come out right? [Document 15](15-what-a-column-must-know.md) found that a column which moves as one block gets slopes and deep sand wrong. This compares three forms on equal terms. **Nothing here is in the engine.**

## In short

- **Slices that move sideways by themselves cure two faults:** loose heaps rest at the right slope, and what sand bears no longer grows with the depth of its layer.
- **They bring a new one:** a steep cut stands only half as high as it should. And they bear too little in sand.
- **The missing piece is one thing:** shear on *upright* faces, by which ground hands part of its weight to the ground beside it. With it, slices are no longer columns but a full volume, cut into flat cells.
- So **no form with weight that bears straight down passes all cases.** That is a limit of the form, not of a solver.

## How it was compared

By limit analysis, without time steps: the most load for which some stress exists that is in balance everywhere and nowhere passes the strength of the ground. Same grid, same strength (Mohr-Coulomb), three rules of balance, in an upright cut through the ground:

| Form | Sideways balance | Upright balance |
|---|---|---|
| **Block** | One for the whole column | Weight straight down |
| **Slices** | One for each slice | Weight straight down |
| **Volume** | One for each cell | With shear on the upright faces |

The only difference is the form, so neither rounds nor steps can blur the answer.

## Results

| Case | Block | Slices | Volume | Known |
|---|---|---|---|---|
| **Heap** of loose sand, friction 0.6: steepest slope | 2.5 in the engine trial, for friction 0.7 | **As volume:** stands at 0.55, falls at 1.0 | Stands at 0.55, falls at 1.0 | 0.6 |
| **Cut** without friction, height × weight / strength | 4 | **2.0** | 3.68, rising | 3.78 |
| **Cut** with friction 0.6 | 7.1 | **3.6** | 6.58, rising | 6.7 to 6.8 |
| **Strip on mud,** × strength, 0.8 / 1.6 / 3.2 m deep | 4.2 / 4.1 / 4.0 | 4.5 / 4.1 / 4.0 | 4.9 / 4.8 / 4.8, rising | 5.14 on deep mud |
| **Strip on sand,** kPa, 0.8 / 1.6 / 3.2 m deep | 77 / 122 / **227** | **60 / 60 / 60** | 78 / 78 / 78, still rising | Same at any depth, once deep |
| **The same with 10 kPa beside the load** | 203 / 227 / 327 | 223 / 209 / 209 | 289 / 286 / 286, still rising | – |
| **Weightless sand,** 10 kPa beside | 106 | 115 | 173, rising | 205 exact |

The strip is 1.6 m wide, stiff and rough, and the block values for cuts are Culmann's formula. "Rising" gives the finest cells that were run.

**How far to trust it**

- **Heap:** the slope is built of steps, and steps of loose sand need a little strength. At slopes of 0.4 and 0.55 that need halves each time the steps are halved. At 0.7 it falls more slowly (4.0, 2.5, 1.6%), at 1.0 it levels off. That fits a border at 0.6, but does not pin it down.
- **Cuts and mud:** the volume comes to within 3 and 6% of the known values.
- **Sand:** not settled. With cells of 0.2, 0.1, 0.067 and 0.05 m the volume gives 53, 78, 98 and 113 kPa, slices 48, 60, 67 and 72. A sharp edge on loose sand needs very fine cells. For 30° friction the published factor is [14.75](https://pmc.ncbi.nlm.nih.gov/articles/PMC5011472/), which is 185 kPa here; for our 31° it must be more. So **the depth result holds, the size of the load does not yet.**
- The strength is drawn with 24 sides and is up to 0.9% too great.
- **A mistake found on the way:** the weight beside the load was first counted as load. The weightless case showed it, since its exact answer is known.

## What each form must hold

| Ability | Needs |
|---|---|
| Bear a load at rest | Sideways stress that is remembered |
| Loose slopes, sand of any depth | That stress **and shear for each slice,** and a speed for each slice |
| Steep cuts, the right load on sand and mud | Also shear on upright faces, so that weight can pass sideways, and upright speeds that differ within a column |
| Gaps, overhangs, any order | Free arrangement. **A separate ability:** it adds nothing to the three above, and they add nothing to it |

In a cut through the ground that is three stresses and two speeds for each cell. In space it is six and three.

**Others have met the same border.** Models of sand flows in several layers [show which part flows and which rests](https://www.ipgp.fr/~mangeney/fernandez-nieto_garres_etal_jfm_2016.pdf), with weight straight down. For the start of a collapse, where the front is steep, others [add upright forces](https://arxiv.org/pdf/2004.14161), as models without them do poorly there. Both read in summary only.

## What it means

- **Columns stay right for** flat and gently sloping ground, for water, and wherever nothing breaks inside a layer. The engine's present rule for tall cuts gives the right height, but only at one face and only for that case.
- **Slices alone are not a cure.** They would trade one wrong case for another.
- **Ground that breaks needs volume,** near the place where it breaks. The question is then no longer which columns to use, but how small that place can be and how it hands over to columns ([09](09-representations.md)).

## Next

1. **Motion:** the volume form with time steps, in the same upright cut: cut, heap, strip, unloading and loading again. The limits above are its reference.
2. **Cost:** how many cells around a foot, a digging tool or a falling bank must be volume, for an error of 10%.
3. **Not yet looked at:** width of the load, water in the ground, confinement between walls, three dimensions.
4. A finer reference for sand under a sharp load.

Run: `py -3 limit.py all`, or one of `strip`, `cut`, `heap`, `cells`, `beside`, in `research/slip`. Needs SciPy. [Output](../../research/slip/results).

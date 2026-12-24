# 16 Slip inside ground

What must a way of storing ground know, so that piles, cuts and loads come out right? [Document 15](15-what-a-column-must-know.md) found that a column which moves as one block gets slopes and deep sand wrong. This compares three forms on equal terms. **Nothing here is in the engine.**

## In short

- **The two column forms tried here do not pass enough stress on inside the ground.** The volume form does: within about 1% of three known values (−1.2, +0.4, −0.7%).
- **This says what any form must be able to do, not that ground must be made of equal volume cells.** A cheaper form with the same abilities would do as well.
- **Slices that move sideways by themselves** cure loose heaps and make sand independent of its depth. But they hold only 40% of the right load on sand, 80% on mud, and half the height of a cut.
- **What they lack:** shear on *upright* faces, by which ground hands part of its weight to the ground beside it.
- **It is needed long before anything breaks.** Sand that carries half of what it can bear lies still, and slices already cannot say why.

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
| **Heap** of loose grains, friction 0.6 | Slope 2.5 in the engine trial, for friction 0.7 | As volume | Stands at 0.65, falls at 1.0 | 0.6 |
| **Cut** without friction, height × weight / strength | 4 | **2.0** | 3.7 | 3.78 |
| **Cut** with friction 0.6 | 7.1 | **3.6** | 6.6 | 6.7 to 6.8 |
| **Strip on mud,** × strength, 0.8 / 1.6 / 3.2 m deep | 4.3 / 4.1 / 4.1 | 4.6 / 4.2 / 4.1 | 5.2 / 5.1 / 5.1 | 5.14 on deep mud |
| **Strip on sand,** kPa, 0.8 / 1.6 / 3.2 m deep | 81 / 125 / **229** | **92 / 88 / 84** | 165 / 169 / 150, finer cells: **218** | About 220 |

The strip is 1.6 m wide, stiff and rough. Cells of 0.1 m, on 3.2 m deep ground 0.2 m for slices and volume. The block values for cuts are Culmann's formula. **That the block is right on 3.2 m of sand is chance:** its value grows with the depth.

### Sand: the reference is settled

The first version of this page had 113 kPa for volume, still rising. Two changes settled it: cells that are finest at the edge of the load, and strength checked with the mean of the cells around each point. The old, strict check nears the answer from below, very slowly.

| kPa, finest cell | 100 mm | 50 | 25 | 12.5 | 6.3 | 3.1 | Known |
|---|---|---|---|---|---|---|---|
| Weightless sand, 10 kPa beside the load | 200 | 202 | 204 | 203 | 204 | **203** | 205.5 exact |
| Mud | 25.7 | 25.8 | 25.8 | 25.8 | 25.8 | **25.8** | 25.7 exact |
| Sand, friction angle 30° | 150 | 163 | 174 | 179 | **184** | – | [185](https://pmc.ncbi.nlm.nih.gov/articles/PMC5011472/) |
| **Our sand,** friction 0.6 (31°) | 175 | 191 | 204 | 210 | 216 | **218** | None found |

- **Coarse cells still cost accuracy:** with 0.1 m at the edge sand bears 20% too little. A volume region of such cells would not reach 10% there.
- Values with "–" did not finish in the time given.
- This holds for stress at the limit. **It does not validate a volume that moves:** that has not been built.

### Is the check with means a proof? No

**It is a good approximation, not a bound.** It keeps the mean of the cells around a point within the strength, and single cells may pass it. They do: in about a third of the ground by more than 5%, and finer cells do not change that. In the worst 1% of cells the excess is 37% in mud and 68% in sand (finest cell 25 mm).

So the load was also closed in by two methods that are proofs, up to the accuracy of the solver: a stress that balances exactly and nowhere passes the strength, and a motion that obeys the flow rule.

| kPa | Surely bears | With means | Surely gives way | Known |
|---|---|---|---|---|
| Mud | 25.2 | 25.8 | 26.3 | 25.7 |
| Sand, 30° | 162 | 184 | 227 | 185 |
| **Our sand, 31°** | **190** | **218** | **266** | – |

**What is proved for our sand is 190 to 266 kPa.** That 218 is right to about 1% rests on the three known cases, not on a proof. The strict check used before is no proof either.

### How far to trust the rest

- **Heap:** the slope is built of steps, and steps of loose sand need a little strength. That need halves with the steps up to a slope of 0.65 and levels off at 1.0. At 0.7 it only begins to level off. That fits a border at 0.6, but does not pin it down.
- **Slices on sand** were run with cells of 0.2 and 0.1 m only, and rise by 5 to 10% between them. Their 40% may become somewhat more with finer cells.
- The strength is drawn with 24 sides and is up to 0.9% too great.
- **A mistake found on the way:** the weight beside the load was first counted as load. The weightless case showed it.

## When is a simple form no longer enough?

Not when something moves or breaks, but when the stress it can hold no longer balances the load. The share of the true limit up to which each form still finds a balance:

| | Mud | Sand | Cut, no friction | Cut, friction 0.6 | Loose heap |
|---|---|---|---|---|---|
| Slices | 80% | **40%** | 54% | 54% | 100% |
| Block | 79% | 37 to 104%, by depth | 106% | 105% | Far over |

- **Slices were never too strong in these cases, blocks often were.** So slices could serve as the *watchman*. **Tested since on 400 random grounds:** they catch nearly all wrong verdicts, but are too strong in a few ([17](17-when-a-form-suffices.md)).
- That is a test of stress, the same for a foundation, a cliff or an arch. It names no event and no player.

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
- **Some ground needs stress in all directions, whether it breaks or not.** Which form gives it is open: volume cells, sparse or uneven ones, points of matter, or a reduced form such as slices with shear on their upright faces. They are to be compared at equal accuracy ([09](09-representations.md)).

## Next

1. ~~When to change the form.~~ First test done ([17](17-when-a-form-suffices.md)).
2. **Motion:** a form with stress in all directions, with time steps: cut, heap, strip, unloading and loading again, moving loads, digging. The limits above are its reference.
3. **A small region of it inside columns:** what passes the border, how it grows and shrinks, what happens to history, and how small it can be for an error of 10%.
4. **Not yet looked at:** width, direction and confinement of the load, water in the ground, three dimensions, elastic give.

Run: `py -3 limit.py all`, or one of `strip`, `cut`, `heap`, `cells`, `beside`, `edge`, `mean`, `hidden`, in `research/slip`. Needs SciPy. [Output](../../research/slip/results). The tables are from `mean` and `edge`; the others use the strict check. The proofs: `py -3 bound.py`.

# 23 A body in matter, not on it

24 December 2026. Why bodies were held up falsely, what the engine does now, and how grains can bury a body.

The goals for water are in [22](22-water-one-can-swim-in.md). A second try at the same thing on another branch is replaced by this one.

## What held bodies up falsely

A body was a weight on top of columns. Four faults followed, all in the engine and none of them physics:

| What one saw | Cause |
|---|---|
| A swimmer jumps by up to 1.06 m in one step | A cell counted as under the body or not by its middle, and the body's height was read from the surface under it |
| Nobody can go under water | A body had no height, so it took up no room |
| A crate stops dead at a crumb of sand | Any step over 0.15 m was a wall, sand as well as rock, measured from an inner height and not from the real underside |
| A body on a steep rock slope is stuck, or is thrown up 5 m | A slope was taken for a ledge, and ground that stands still gave the body upward speed |

The third is also why a 4 t crate in a wave ended somewhere else after a change of micrometres.

## What the engine does now

No names of materials and no modes. A body has weight, size, grip, and now two more numbers:

- **`tall`**, its height. With it, a body takes up room in everything that flows: water, mud, lava.
- **`stride`**, the speed its feet or strokes try to go at. The ground or water gives the grip it has and is pushed back as hard.

| Part | Rule |
|---|---|
| Lift | Weight of the matter displaced. That matter stays on the books, as load on its column, so it moves aside |
| Drag | Grows with speed squared (shape number 1), and matter moving along adds half the displaced mass |
| Strength | Yield, thickness and speed of shear give a stress; bearing 5.14 times that below, 9 times beside |
| Beside loose ground | It resists by what it can bear sideways (Rankine), from zero at no depth. It used to be a wall |
| Rock | A ledge stops a body. A slope does not: grip decides |

## Results

| Case | Engine | Known |
|---|---|---|
| Boat, raft: height of the underside | 3.590, 3.502 m | 3.587, 3.502, exact |
| Boxes of 50 to 300 kg: depth in water | 0.200, 0.410, 0.778, 1.220 m | 0.200, 0.400, 0.800, 1.200, exact |
| Under water, 100, 200, 400 kg | Rises and floats, hangs, lies on the sand | The same |
| Momentum of a swimmer and of the sea | +82.75, −81.89 kg m/s | Equal and opposite |
| Mass of water | Same to the last unit | The same |
| Box in mud, in lava | 0.27, 0.15 m deep | 0.23, 0.15 if they had no strength |
| Person of 80 kg in mud | 1.04 m deep; strokes move them 0.00 m in 3 s. In water: 2.7 m | – |
| Rock, grip 0.8 | Stands on slopes of 0.55 to 0.75, slides on 0.9 | Limit 0.8 |
| Loose stone, friction 0.7 | 0.13 m on a slope of 0.4; 7.4 m on 0.75, and the stone slides too | Limit 0.7 |
| Crate pushed on dry sand with 850, 1200, 2000 N, 2 s | 0, 3.6, 14.6 m | 0, 4.2, 14.9 by friction alone |

These are permanent tests in [bodies.rs](../../src/matter/tests/bodies.rs).

**The 73 scenes:** 62 give the same bits. Nine changed by more than what matters, all with solid things in them, and the books balance in all 73.

- Scene 60, blocks on steep rock, now does as expected: with grip 0.3 they slide on every slope above it (1.39, 1.75, 2.39 m in a second on 0.65, 0.80, 1.20). They used to stick there.
- Scene 12, the same push on seven grounds: the crate now moves where the push beats the grip. It used to stay put on all of them but water.
- Boulders (13) roll on for metres in sand and mud, where they used to stop after one. Which is nearer to nature is not checked.
- **In the wave (08) a grain no longer decides.** Over 12 starts micrometres apart the 4 t crates go 4.5 to 5.0 m and 1.5 m every time. Before, such starts spread them from 1.6 to 3.6 m and from 0.4 to 2.1 m.

**Time of a step:** +0.2% in the median of 18 sizes, −6 to +4% in all but one. That one, 1 km² with 1,089 tiles awake, reads +23%, but its single runs scatter by a third (0.47 to 0.64 ms before, 0.53 to 0.65 after), so it is not settled.

## Two faults found by playing

- **A few centimetres of snow on a lake lifted a swimmer out of the water.** The contact took what lay on top for ground. Now snow that weighs less than the water it could push aside is afloat. It holds a body by its strength, and feet go through.
- **The "bent surface".** The engine books the water that a body pushes aside as a load on its columns, so they read up to 0.7 m too low. That is right for the motion and wrong for the eye. A game must draw the level round the body there. `play3d` does so now (`seen`).

`play3d` has a walker of 80 kg and 1.8 m with strides, time in fixed steps, water one can see through, and a view from its eyes, also from under water. Floating at rest its eyes are 0.12 m under the surface; exact is 0.12.

## What is still wrong

- **The bed lets go late.** A body pressed on the bed and then lifted rubs on for one or two seconds: 0.87 m instead of 1.45 m in 3 s. The contact spring keeps a hidden sag. Recorded as a known fault.
- **The push on loose ground beside a body** is not given back to that ground yet, so there momentum is not closed.
- **Bodies without a height** still jump in water: 400 kg on the bed of a pool was found 1.2 m too high in one reading of four. Give everything a height.
- **Leaving water over a bank** goes in steps as high as the columns are.
- **Bodies stay upright** and do not touch each other.
- **It is still a rule of weight, strength and thickness.** It has no memory: nothing that stretches back, sets with time or thins as it is stirred.
- **Grains cannot bury a body.** See below.
- The shape numbers for drag are textbook values, not measured here.

## Sand that buries: a test outside the engine

A column says how much sand there is, not whether it lies over or under a body. So burial cannot be a rule for contact. Matter must take up *places*.

[immersed.py](../../research/immersed/immersed.py) tries this in a slice 1 m thick. Matter is material points on a grid (MLS-MPM); **one law for all**, with density, strength, friction, thickness and stiffness as numbers. The body has its own speeds on the same grid, and the two may not run into each other.

A light block (500 kg/m³) is let go 1.2 m deep in 2 m of matter. Height of its middle, m:

| Matter | At once | 1 s | 2 s | 4 s | 6 s |
|---|---|---|---|---|---|
| Water | 0.80 | 1.18 | 1.80 | 1.93 | 1.88 |
| Mercury | 0.80 | 1.36 | 1.66 | 1.71 | 1.71 |
| Honey | 0.80 | 1.33 | 1.99 | 2.00 | 1.96 |
| Mud | 0.80 | 0.94 | 1.15 | 1.51 | 1.56 |
| Clay | 0.80 | 0.80 | 0.79 | 0.79 | 0.79 |
| Dry sand | 0.80 | 0.79 | 0.79 | 0.78 | 0.78 |

**A heap falls on a block** of 1000 kg/m³. Then the block is pulled up with twice its weight for 1 s:

| Matter | Matter over it | Rises |
|---|---|---|
| Sand | 0.73 m | **0.00 m: buried** |
| Mud | 0 | 3.00 m |
| Water | 0.15 m | 3.42 m |

So liquids let go, and sand and clay hold, from the same lines of code.

**Not good enough yet:**

- Floating blocks lie 0.06 m too deep, over half a cell of 0.1 m, in water, oil, honey and mercury alike. One close to the weight of water lies 0.18 m too deep. A run with half the cell size did not finish in ten minutes, so it is not shown that the error shrinks with the cells.
- The friction law for sand has the fault found in [18](18-ground-in-motion.md): it is unsound without a grain size in it.
- Matter was made softer than in nature so that steps can be longer.
- One slice, one block, no graphics card, no cost measured.

## Which form for what

| Form | Can | Cannot | Use |
|---|---|---|---|
| Columns with bodies that have a height | Floating, diving, wading, stuck in mud, slopes; cheap | Matter over a body, overhangs, splashes | **The land. In the engine** |
| Several levels in a column | Different speeds at different depths | Overhangs | Later, for undertow ([19](19-partitions.md)) |
| Material points on a grid, near the body only | Burial, digging out, splashes, one law | Large areas in 2 ms | **Next to try on the graphics card** |
| Smoothed particles | Splashes | Good pressure at rest; walls | No |
| Separate grains | Exact for gravel | Sand: billions of grains | To check laws only |
| Fixed grids with cut cells | Water and pressure | Memory of deformation | If points fail for water |

Games do the same split for water: columns far away, volume or drops near by ([Chentanez, Müller and Kim 2014](https://matthias-research.github.io/pages/publications/hybridsim_preprinted.pdf)). Commercial engines mostly float bodies by sampling a surface ([Unreal](https://dev.epicgames.com/documentation/en-us/unreal-engine/water-buoyancy-component-in-unreal-engine)).

**On surface tension:** for water it matters below about 3 mm. At cells of 0.25 m nothing a player feels comes from it. That comes from lift, drag and splashes.

## What depends on what

1. **Places** a body and matter take up. Without this: no burial, no tunnels, no water over a diver.
2. **A contact without a hidden sag.** Without this: late release, and crates that hop.
3. **Moving matter between columns and points with nothing lost.** Rules in [17](17-when-a-form-suffices.md); needed before points can be used in the world.
4. **Laws with memory:** stretch, time, packing. They need a place to keep their state, so they come after 1.
5. **Pores and water in them,** then heat, then chemistry. Each needs the ones before.

A value that is missing for a material must be an error and never zero. The loader does not check this for all values yet.

## Next

1. Points round a body on the graphics card, in three dimensions. Pass: Archimedes within 5%, burial as above, and a cost that fits in 2 ms.
2. `play3d`: the shore is ragged, the columns are read back each frame (4 to 5 ms), and nothing splashes.

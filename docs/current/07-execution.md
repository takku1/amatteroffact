# 07 How the laws are run

Should the engine run a special program for each situation, instead of one that can do everything?

**Answer:** not yet. Special programs are possible, and the laws would stay in one place. But today they save almost nothing, because most of the time goes into moving data, not calculating. **The next real gain is to store only the layers a column has.** That also leads to free arrangements and sparse volumes.

Measured on 23 December 2026, RTX 4090, one million moving columns unless stated. Another program used the GPU at times, so times are medians of quiet runs. The test programs were scratch work and are not in the repository.

## What was wrong with the friction pass

The solver looped over "however many layers there are". The compiler could not see which number was needed when, so it put them all in slow memory outside the chip. Now each step has a fixed place in the stack.

| Friction pass | Before | Now |
|---|---|---|
| Off-chip memory per thread | 992 bytes | 0 |
| Registers per thread | 209 | 128 |
| On-chip memory the driver uses for overflow, per group | 0 | 29,696 bytes |
| Program size | 76 kB | 114 kB |
| Time, all six layers moving | 1.21 ms | **0.39 ms** |
| Whole step | 2.40 ms | **1.57 ms** |

The mathematics is the same. In the same test both versions were wrong equally often: 0.01% of real stacks, 0.49% of extreme ones. Part of the time saved was then spent on accuracy ([05](05-contacts.md#cost)).

NVIDIA describes the same trap: arrays with an index the compiler cannot resolve go to local memory ([forum answer](https://forums.developer.nvidia.com/t/const-restrict-read-faster-than-constant/31982/9), [register spilling](https://developer.nvidia.com/blog/how-to-improve-cuda-kernel-performance-with-shared-memory-register-spilling/)).

## Special programs: what they would save

The laws were written once. For each case the compiler was told which layers cannot occur, and removed the rest itself.

| Layers present | Registers, friction | Program size | Step: general | Step: special |
|---|---|---|---|---|
| Sand | 47, from 128 | 26 kB, from 114 | 1.20 ms | 1.22 ms |
| Water | 80 | 53 kB | 1.42 | 1.47 |
| Sand, water | 80 | 70 kB | 1.43 | 1.44 |
| Sand, mud, water | 124 | 79 kB | 1.44 | 1.44 |
| All six | 128 | 114 kB | 1.57 | 1.59 |

Much smaller programs, same time. This is the most they could save: sorting tiles into groups would cost extra, about 1.4 µs for each added dispatch.

In a small world that fits the GPU's cache, special friction for one layer was 33% faster. That is 0.02 ms.

## Where the time goes

| Pass | Bytes per column | Time | A plain copy of the same data |
|---|---|---|---|
| drive | 212 | 0.24 ms | 0.26 |
| friction | 212 | 0.39 | 0.25 |
| afford | 112 | 0.13 | 0.13 |
| settle | 252 | 0.39 | No quiet run; at the rate for four slots, about 0.46 |
| commit | about 310 | 0.38 | No quiet run |

- `drive` and `afford` take as long as copying their data. No cleverer arithmetic can help them.
- Friction calculates for about 0.14 ms beyond its copying. That is all that is left to win there.
- `settle` is slow even as a plain copy, probably because it writes the most. Not proven.

## What real scenes look like

The island with lava, at 1, 20 and 60 seconds:

| | |
|---|---|
| Columns with at most 3 layers | 100%, 95%, 88% |
| Columns with all six | None |
| Arrangements among the 256 tiles, of 63 possible | 12 to 16 |
| Faces settled within two solver rounds | 99% or more |
| Threads busy while the solver runs | 79 to 82% (45 to 89% in the test scenes) |

**Every column stores and moves six slots, and most use two or three.** Copying the data for fewer slots, all five passes:

| Slots | Bytes per column and step | Copy time |
|---|---|---|
| 6 (now) | 1,040 | about 1.4 ms (engine's own times where no quiet copy exists) |
| 4 | 800 | 1.03 |
| 3 | 680 | 0.85 |
| 2 | 560 | 0.70 |

So up to 0.5 ms could go for three slots. This is an estimate from copying, not a working engine.

## Which limits are which

| Limit | Kind | What would lift it |
|---|---|---|
| Extreme mass ratios: 0.22% of impossible stacks still wrong | Mathematical, in 32-bit numbers | More rounds barely help. Real stacks: none in 100,000 |
| Contacts at a face depend on each other, bottom to top | Mathematical | Nothing; one pass up and down is the least |
| Lava on mud turns square on coarse cells | Mathematical (the grid) | Finer cells or another flow scheme |
| No caves, overhangs or covered objects | Representational | Several stacks per column, or volume cells |
| Six fixed layers in a fixed order; no sand on snow on sand | Representational | Slots that name their material |
| 308 bytes for every column, awake or not | Representational | Memory only for tiles in use |
| Most of the step is moving data | Implementation | Fewer slots, smaller records |
| 0.14 ms of friction arithmetic | Implementation | Special programs, after the data shrinks |
| Friction in off-chip memory | Implementation | **Fixed** |

## Proposed direction

1. **Slots instead of layers.** Each slot says which material it holds. The contact solver is ready: it knows bodies, not materials. Storage, the snow and water order, and the lava and mud rule still assume the six.
2. **Tiles come in sizes** of 2, 4 or 6 slots, taken from a pool only when needed. Then memory and time follow what is there.
3. **One program per tile size,** made from the same laws. Three programs, chosen by number of bodies and not by material.
4. **The six-slot program stays as the reference.** Every special one must match it within the solver's error, with the same mass and heat books.
5. **Volumes later:** the same slots, with more than one stack in a column.

First step to try: slots with a material name at a fixed six, to prove the laws survive it. Then shrink them.

**A trap for repeatability.** Special programs gave the same bits for water alone and for all six layers. For the other three mixes the last digits differed, since the compiler orders sums differently. So the choice of program must depend only on the state of the world, never on timing. Then the same run still gives the same bits.

**Prior work.** The approach is known. [Megakernels Considered Harmful](https://research.nvidia.com/publication/2013-07_megakernels-considered-harmful-wavefront-path-tracing-gpus) splits path tracing by material. [Blender](https://projects.blender.org/blender/blender/pulls/115820) sorts screen tiles by the shader they need. Sparse simulation blocks are common ([one framework](https://arxiv.org/pdf/2605.28525)). All read as summaries.

## Not measured

- **Real occupancy** and instructions executed. They need a graphics profiler that is not installed. By my estimate, registers allow about 16 thread groups per core now, from 9.
- **Other GPUs.** Another make may differ, above all on what overflows registers.

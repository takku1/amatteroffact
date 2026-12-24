# Time steps, energy and hidden limits

23 December 2026. What the time step must satisfy, where false energy comes from, and every limit built into the engine.

**In short**

- **A heavy block on soft ground falls out of sight, and gravity feeds that fall.** This is a contact fault, not a time step fault. Smaller steps only hide it.
- **Corrected:** the first version of this page (`f0b6932`) said that the contact pass *makes* energy. It does not make the block's: the block gains less motion than its hidden fall gives up.
- **The best way to step water is tile by tile,** with neighbours at most a factor of two apart. In the best test it needed 45% of the work for nearly the same error. An implicit solve is cheap, but blurs waves.
- **Equal runs part mostly with shaders the graphics driver already knows:** 15 of 16 runs, against 2 of 16 with shaders it has never seen.
- **Seven scenes poured more when the step was finer.** That is repaired.

## Where the energy comes from

Two accounts, both in [`research/steps`](../../research/README.md). `books` counts what each GPU pass changes. `causes` splits a step by cause: each push does the work *mass × mean speed × push*, and these add up exactly.

**The block,** on 1 m of dry sand with 0.1 m cells, in kJ:

| Load, step, time | Motion it gained | Height its *inner* position lost | Height *shown* as lost |
|---|---|---|---|
| 4 t/m², 1/120 s, 3 s | 0.0 | 13.9 | 0.0 |
| 16 t/m², 1/120 s, 3 s | 1,326 | 1,524 | 23 |
| 16 t/m², 1/240 s, 2 s | 23 | 354 | 34 |
| 16 t/m², 1/480 s, 1 s | 18 | 95 | 33 |
| 64 t/m², 1/120 s, 2 s | 2,930 | 3,009 | −74 |

So the motion is paid for by a fall that is not real and not shown. The energy is false to anyone who sees the block, but no pass makes it from nothing.

**The ground is another matter in one case.** At 16 t/m² and 1/120 s it took up 363 kJ, while the block gave off at most 198. In the other three cases with a heavy block it took less than the block gave. That points to a real gain of about 165 kJ in how weight squeezes ground sideways. The account is checked on water only, so this is a lead and not yet a proof.

**Water as a check,** 2 m deep: the work of pressure and the lost height agree within 0.7%, and within 0.2% at a quarter of the step. What the method loses by itself is 9 J of 6,263. At 60 m, past the wave limit below, waves break up.

### The cause

The ground's push on a block is a spring. To stay stable it may be no stiffer than `0.12 × density / depth × (cell / step)²`, here 27,600 Pa per metre. So it has to give way by *load / stiffness* before it carries the block:

| Load | Sag it needs | Seen |
|---|---|---|
| 4 t/m² | 1.42 m | 1.40 m, after 2.4 s |
| 16 t/m² | 5.7 m | Falls to −60 m at 31 m/s, 5 to 36% of its weight carried |

- **Nobody saw it,** as the reported height adds the sag back. A block that seems to rest is falling out of sight.
- **While it falls, the ground feels only part of the weight.** The stored motion can come back as a push. That this is what launches things is likely, not shown.
- **A step half as long makes the spring four times stiffer.** That is why it seemed to help.
- **At high loads the block also loses touch** with parts of the ground, as [10](10-contact-state.md) found.

### A remedy that was tried and rejected

Tried in a copy, **not in the engine**; kept as [first-touch.patch](../../research/steps/attempts/first-touch.patch) with its [output](../../research/steps/results/first-touch.txt): carry the weight from the first touch, and leave only what goes beyond it to the spring.

| | Now | Tried |
|---|---|---|
| 4 t/m², ground holds | 1.4 m of hidden sag | **0, and no false energy** |
| 16 t/m², ground fails | Falls, throws | Better carried, still falls and hops |
| Tests for things | 10 of 10 | **7 of 10:** floating, pushing and lying still fail |

So the cause is right and the remedy is wrong. The spring still drives what happens when ground fails, and an added support force only covers that.

## Handoff to the contact work

Contact has its own owner ([10](10-contact-state.md)); nothing in this document changes its code.

| To see | Run | Expect |
|---|---|---|
| The hidden fall | `cargo test --release --test steps -- --ignored --nocapture` in `src/matter` | Height 1.500 m, hidden fall 1.04 m after 1 s. Fails until cured |
| Energy by pass | `cargo run --release --bin books -- 16 1 0.1 4` in `research/steps` | `press` gives the block about +2,117 kJ |
| Energy by cause | `… --bin causes -- block 16 1 3` | Block gains 1,326 kJ, its inner height loses 1,524 |
| The same, calm ground | `… -- 4 1 0.1 3` | Sag settles near 1.4 m, no false energy |
| The rejected remedy | `git apply research/steps/attempts/first-touch.patch` on the shader of `379fd08` | 3 tests for things fail |

The figures here are for the shader of `f0b6932`. Arguments of `books`: load in t/m², how many times finer the step, cell size, seconds. Stored output: [books.txt](../../research/steps/results/books.txt).

- **The numbers to watch:** `Thing::z` is the inner position, `give` the hidden sag, `height()` their sum. Only the sum is shown to a player, so a test on height alone cannot see this fault.
- **Expected sag:** load × g / stiffness, stiffness = 0.12 × density / depth × (cell / step)². It depends on cell and step, so it is numerical and not the ground giving way.
- **A cure must show:** the sag does not depend on the step; `press` never adds energy to a body at rest; footprints, floating, pushing and picking keep their tests as they are.
- **Not shown yet:** that this fall causes *every* launch. In scene 58 a block still flies 269 m at a quarter step.

**Build from a clean copy of the commit.** `research` uses the engine in the working folder, also when someone is halfway through changing it. That spoiled one of my runs.

## What limits a step

Stable is not the same as accurate. Limits for the usual step of 1/120 s and 0.1 m cells:

| Process | Stable while | Limit | Handled by |
|---|---|---|---|
| Flow | speed × step / cell < 0.5 | 6 m/s | Speed is cut off: **changes the answer** |
| Gravity waves in liquids and loose ground | wave speed × step / cell < 0.71 | 7.4 m deep; 46 m with 0.25 m cells | **Nothing** |
| Contact under a thing | spring under the limit above | See above | Softer spring: **changes the answer** |
| Friction, viscosity | Always | – | Solved at once per face |
| Ground water | flow factor < 0.072 per slow step | 0.00135 m²/s; 0.0084 with 0.25 m cells | Flow is cut off: **changes the answer** |
| Water soaking in from above, drying, melting, dissolving, healing | Never takes more than is there | – | – |
| Heat between columns | – | – | Does not exist |

The gravity wave limit is the textbook one for this kind of grid. Deep reservoirs agree with it: 80 m on 0.25 m cells is past it and breaks into spikes, 20 m is not and stays smooth.

### How often it matters

For each saved state of all 73 scenes, the largest *(speed + 1.41 × wave speed) × step / cell* in each tile. Over 1 is unstable.

| Scene | Worst | Tiles over 1 |
|---|---|---|
| 50, 51 (step of 0.1 s on purpose, hardly moving) | 4.4 | 67 to 100% |
| 34 Reservoirs up to 80 m | 2.5 | 23% |
| 58, 46 Heavy blocks | 1.5, 1.1 | 6%, 3% |
| 64 Dam at a tenth of the size | 1.1 | 2% |
| All 67 others | 0.85 or less | None |

These are moments that were saved, so short peaks can be missed.

## Ways to step

Tested on water alone, with the engine's own scheme on one line of cells ([`research/water`](../../research/water/src/main.rs)). Friction is off, so any loss is the method's. All keep volume exact, and a lake at rest over a rough bed does not move by one unit.

| Way | Lake beside a shallow shelf: error | Work | 80 m dam: misplaced | Work |
|---|---|---|---|---|
| As the engine: usual step, speed cut off | 1.8% | 1.00 | 30.1% | 1.00 |
| Usual step, no cut | 1.8% | 1.00 | Breaks up | – |
| One step for all, up to 4× | 1.9% | 0.95 | **4.8%** | 2.12 |
| Tile by tile, up to 4×, plain borders | 2.9% | 0.44 | 10.4% | 1.34 |
| **Tile by tile, up to 4×, smooth borders** | **2.0%** | **0.45** | 6.2% | **1.33** |
| Implicit, usual step | 14.0% | 1.00 | 7.7%, adds 5% energy | 1.00 |
| Implicit, step set by the flow | 31.6% | 0.25 | 5.4% | 2.13 |

- **Work** is the number of cell steps against today. An implicit step also needs a solve.
- **Borders matter most.** With plain borders 11 to 25% of a small pulse bounces back where the step changes. With smooth ones it is 1.5 to 2.2%, as on an even grid (1.3 to 2.0%). Smooth means: neighbours differ by one halving at most, and a fast tile sees the slow side's change spread over time.
- **What crosses a border** is taken and given in the same moment, so nothing is counted twice or lost.
- **Implicit is not too dear, it is too soft.** One pressure sweep over 1024 × 1024 cells takes 0.007 ms, and 5 to 40 sweeps are enough. But it blurs short waves, and a dam's front is limited by its flow, which it does not help.
- **Even the best runs lag at the front** of a dam: 50 m where theory says 82. Smaller steps do not cure that; it is in the scheme.

Others found the same trade: steps by place keep mass exactly and pay off on a GPU ([Hoang et al. 2019](https://people.math.sc.edu/wangzhu/reference/Hoang2019_YJCPH_8439.pdf), [Dazzi et al. 2018](https://air.unipr.it/bitstream/11381/2836093/7/pagination_ADWR_3028%20%281%29.pdf)), and an implicit surface removes the wave limit ([Casulli and Cheng](https://pubs.usgs.gov/publication/70156915)). I read their summaries, not the full papers.

### What the whole engine does with larger steps

23 scenes without inflow or solid things, against a run at half the step. The number is matter misplaced, as a share of what moved ([all](../../research/steps/results/larger-steps.txt)).

| | Usual step | Double | Four times |
|---|---|---|---|
| 8 that never meet the speed cut (18, 21, 27, 32, 52, 54, 55, 73) | 0 to 2% | 0 to 4% | 0 to 5% |
| 31 Swinging lake, 37 Oil under water | 0 to 1% | 0 to 2% | Breaks up |
| 06 Cliffs, 36 Syrup | 0 to 1% | 3% | 256%, 8% |
| 6 dry collapses, heaps and a chute (19, 20, 22, 23, 24, 28) | 1 to 3% | 4 to 30% | 33 to 60% |
| 33 Short waves | 5% | Breaks up | Breaks up |
| 14, 62 Ground water | 23 to 36% | 49 to 54% | Breaks up |
| 07 Slide into a lake | 10% | 22% | Breaks up |
| 34 Reservoirs | Not settled at any step tried | | |

Every scene that got clearly worse at double the step had met the speed cut, the wave limit or the ground water limit, except 07. So those limits are the right things to choose a step by.

### The rule I propose

For each running tile, the largest of today's step × 4, 2, 1, ½, ¼ … for which

> (fastest flow + 1.41 × fastest wave) × step / cell ≤ 0.7, and fastest flow × step / cell ≤ 0.5

Then neighbours are brought within a factor of two. **Never larger than today** where a solid thing stands or ground water runs, until those have limits of their own.

- **What it could save:** over 68 scenes, moving tiles need on average 60% of today's cell steps. One step for the whole world needs 88%.
- **What it costs:** each extra round over the world has 0.05 ms of fixed cost, against 0.48 ms for a full step of 1024 × 1024 cells of water.
- **Not built.** It changes the shader's order of work, so it waits for the contact work. The savings are counted, not timed.

## Every limit in the engine

| Limit | Why it is there | When it acts, it | Counted |
|---|---|---|---|
| Speed ≤ half a cell per step | Stability | Slows fast water and slides (28, 34, 64) | By the scene runner only |
| A column gives at most what it has | Nothing below zero | Is exact | – |
| Ground water ≤ 0.072 per slow step | Stability | Slows seepage up to 7 times (14) | **No** |
| A column gives ≤ a fifth of its free ground water at each side | Nothing below zero | Slows seepage | **No** |
| Contact spring stiffness | Stability | Hides a sag of metres | **No** |
| Push of soft ground on a thing ≤ 3 times its weight per area | Stability | Softens hard landings | **No** |
| Step counted as a slope ≤ 0.6 of a cell | A step is not a slope | Makes walls of soft ground (12, 60) | **No** |
| 6 rounds in the contact solver | Fixed cost | Weakens forces, adds no energy; none needed it in 100,000 stacks ([05](05-contacts.md#cost)) | **No** |
| 26 halvings for the vertical speed | Fixed cost | Error far below rounding | – |
| Rock sheds ≤ 2 m/s | Arbitrary | Slows the fall of tall cliffs | **No** |
| Rock stands ≤ 2,000 m | Number range | Never seen | – |
| Lava stiffness between e⁻³ and e¹⁴ | Number range | Not checked | **No** |
| Column ≤ 1,600 m, heat ≤ 1.9 × 10⁹ | Number range | Counted as strained | Yes |
| Silt ≤ 30% of the water | Physical guess | Stops picking up sand | **No** |

### Counters, designed and not built

They need the shader file, which the contact work has open. For each limit two numbers in the ledger: **how often** it acted (columns × steps) and **how much** it held back. A limit that does not act costs one comparison.

| Counter | Acts when | Amount |
|---|---|---|
| Speed | A face speed is cut to half a cell per step | Volume not moved |
| Ground water rate | The flow factor passes 0.072 | Water not moved |
| Ground water share | More than a fifth of free water is asked for | Water not moved |
| Contact sag | Load / stiffness is over a tenth of a cell | Sag, in units |
| Soft ground push | The push reaches 3 × weight per area | Force × step |
| Slope | A step in loose ground is over 0.6 of a cell | Height left out |
| Contact rounds | The answer still changes in round 6 | Speed × mass |
| Rock, lava, silt | Each at its own limit | Units |

The scene runner should print every one that is not zero, and a test may require zero. The counters must not change any result: same bits with and without.

## Seven repaired scenes

01, 04, 05, 16, 17, 29 and 38 poured a fixed amount *per step*. Now whatever is poured comes every 1/120 s, whatever the step. `matter experiments [folder] [names] 2` runs at half the step.

| Scene | Half step before | Half step now | Usual step |
|---|---|---|---|
| 01 Land under 5 mm of water | 78% | 90% | 89% |
| 04 Sand on the dry side | 31.1 m³ | 27.6 | 26.4 |
| 17 Dry half that falls | 3.07 m³ | 0.00 | 0.00 |
| 29 Sand poured on snow | 1.18 m | 0.60 | 0.60 |
| 38 Soaked into sand | 156 mm | 107.7 | 107.6 |

Scenes 05 and 16 also agree now. At the usual step, ten of the eleven scenes checked give the same bits as the atlas; 05 differs, as the engine has changed since.

## Runs that part in the last digit

Twelve equal worlds with a crate on snow, up to four programs at once.

- **The first difference is in one line of arithmetic,** speed + force / mass × step, or in the grip just after it. The summed grip, drag, mass and flow that go in are the same bits.
- **Runs part at the same few steps,** such as 121, 134 and 235, by the same amount each time. So there seem to be two fixed ways of rounding, not noise and not a race.
- **It depends on whether the driver knows the shader.** Same program, side by side:

| Shader | Runs that parted | Worlds that parted |
|---|---|---|
| As it is, seen before | 15 of 16 | 130 of 176 |
| One constant changed in every run, never seen | 2 of 16 | 12 of 176 |

**Best explanation:** the driver keeps more than one compiled version of a shader and they round differently, for example by joining a multiply and an add. **Not proven:** I cannot see the driver's code, and I had predicted 0 of 16, not 2. It is one graphics card and one driver.

**What follows:** the shader language gives no way to forbid this, so barriers cannot cure it. Two ways are open, neither is in the engine: sum the pushes on a thing in whole units, as matter already is, or accept equal results only within a stated bound. No rounding is added as a cure. To repeat it: [record-sums.patch](../../research/steps/attempts/record-sums.patch), [output](../../research/steps/results/repeat-driver.txt).

### Tests that fail when many run at once

Seen once: 7 of 11 contact tests failed with all suites side by side, and all passed in four runs alone. The answers were not wrong. Under load those tests were given DirectX instead of Vulkan, and the shader does not compile there. So it is neither chance nor the physics. **Possible cure:** `Gpu::new` asks for Vulkan by name, or stops with a clear message.

## Next

1. **Contact,** by its owner: the test `a_block_at_rest_is_carried_whole` is there, skipped until it passes.
2. **When the shader is free:** counters first, then steps by tile, compared with a small step everywhere.
3. **Before that, outside the engine:** steps by tile in two directions, with loose ground and friction.
4. **Ground water:** more rounds where the limit is hit, together with pressure under sealed ground.

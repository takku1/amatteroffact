# Time steps, energy and hidden limits

24 December 2026, for `76278e7`. What the time step must satisfy, where false energy comes from, and every limit built into the engine.

**In short**

- **A heavy block on soft ground falls out of sight, and gravity feeds that fall.** This is a contact fault, not a time step fault. Smaller steps only hide it.
- **Corrected:** the first version of this page (`f0b6932`) said that the contact pass *makes* energy. It does not make the block's: the block gains less motion than its hidden fall gives up.
- **The lag of a dam's front was my model's fault and the speed cut's, not the water scheme's.** With a small enough step the engine follows the exact solution ([below](#a-dam-against-the-exact-solution)).
- **Sizing the step by itself saves GPU time only by giving up accuracy in proportion.** Doing so tile by tile saves hardly more than one step for the whole world. I advise against building it for speed. A *smaller* step where speeds are cut off is worth it.
- **Equal runs part in one line of arithmetic with equal inputs.** The odd answers come in spells and go away again. A race before that line is ruled out; what the driver does is not visible.
- **The plan to give a thing one height ([13](13-canonical-contact-gauge.md)) was tried in a copy and fails** six tests that pass today.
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

These figures are from `f0b6932`; the contact shader has changed since.

**The ground's account now closes under a load as well.** An independent check reads only the columns: *weight on a column × how far its surface went down* must equal the work of pressure plus the height gained. Now, for 16 t/m² ([output](../../research/steps/results/causes-load.txt)):

| Step, time | The load gave | Left over, with the mean depth at a face | Left over, with the depth upstream |
|---|---|---|---|
| 1/120 s, 3 s | 1.1 kJ | −0.45 | **0.013** |
| 1/240 s, 2 s | 32.7 kJ | −13.3 | **0.12** |
| 1/480 s, 1 s | 21.9 kJ | +5.9 | **0.019** |

- **The cause of the gap:** pressure speeds up the *mean* mass of two cells, but what crosses is the mass of the cell *upstream*. At the rim of a pit those differ a lot.
- **So my lead of a 165 kJ gain is withdrawn.** It compared accounts that used the mean depth. Motion energy in the engine depends on which depth is meant, by up to 40% of the load's work here.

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

### Two remedies that were tried and rejected

**First: carry the weight from the first touch.**

Tried in a copy, **not in the engine**; kept as [first-touch.patch](../../research/steps/attempts/first-touch.patch) with its [output](../../research/steps/results/first-touch.txt): carry the weight from the first touch, and leave only what goes beyond it to the spring.

| | Now | Tried |
|---|---|---|
| 4 t/m², ground holds | 1.4 m of hidden sag | **0, and no false energy** |
| 16 t/m², ground fails | Falls, throws | Better carried, still falls and hops |
| Tests for things | 10 of 10 | **7 of 10:** floating, pushing and lying still fail |

So the cause is right and the remedy is wrong. The spring still drives what happens when ground fails, and an added support force only covers that.

**Second: one height for a thing,** as planned in [13](13-canonical-contact-gauge.md): the shown height follows the speed, and the inner height is what is left after the sag. Tried in a copy ([one-height.patch](../../research/steps/attempts/one-height.patch), [output](../../research/steps/results/one-height.txt)).

| | Now | Tried |
|---|---|---|
| 150 kg crate on snow after 10 s | Lies still at 0.537 m, inner height −0.34 m | **Still swinging,** 0.41 to 0.87 m |
| Tests for things that pass today | 10 of 10 | **4 of 10** |
| The known launch test | Fails: 239 J | *Passes:* 99 J |

- **Why:** the sag is then remembered and added to in every step, so the spring pushes by the *sum* of past errors. That needs strong damping. Where ground flows, the shader limits the damping, and then a swing grows by up to 10% per step for soft contacts (0.001 to 0.1 of the stiffness limit).
- **The diagnosis in 13 stands:** height and sag can drift apart without bound. Only this cure fails.
- **The launch test alone would have let it through.** A cure must also bring the crate to rest.

## Handoff to the contact work

Contact work goes on in [15](15-what-a-column-must-know.md), with the same owner as this document.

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

### A dam against the exact solution

The engine itself, water let go on dry smooth ground, 0.25 m cells ([dam.txt](../../research/steps/results/dam.txt)). Front: way run over the exact way, where water is 5% of the depth deep.

| Depth | Step | Speeds cut off | Front | Misplaced |
|---|---|---|---|---|
| 1 m, 5 m | 1/120 s and finer | No | 1.01 | 4.5%, 2.6% |
| 20 m | 1/120 s | **Yes** | **0.84** | 9.6% |
| 20 m | 1/240 s and finer | No | 1.01 | 2.0% |
| 80 m | 1/120 s | **Yes** | **0.44** | 138% |
| 80 m | 1/240 s | **Yes** | 0.84 | 9.6% |
| 80 m | 1/480 s and finer | No | 1.01 | 2.0% |

- **The speed cut is the fault.** Once no speed is cut, a finer step changes nothing more.
- **The very thin tip,** 2 cm deep, still lags by 8 to 12%. That shrinks with the cell size, and all schemes below show it.

**Corrected:** I had blamed the scheme, from a model that moved momentum by *mean speed × depth*. The shader moves it by what really crossed. That one difference made the front 16% short at 5% depth and does not go away with finer cells.

| Scheme, 80 m dam, one line of cells | Misplaced, 1 m cells | 0.125 m cells |
|---|---|---|
| **As the engine** | 2.9% | 0.5% |
| My old model of it | 10.9% | 8.9% |
| The engine's, sharper transport | 1.1% | 0.2% |
| Flux solved per cell (HLL), first order | 3.2% | 0.7% |
| The same, second order | 0.8% | 0.1% |

- **Changing scheme does not pay now.** The engine's is as good as a first-order flux solver, and keeps a long wave far better: 0.3% lost in three periods against 7%.
- **Sharper transport is the one to try later:** same order of work, about a third of the error. It misses the depth behind a wave running into water by 0.8%, at any cell size.
- **My second-order flux solver does not keep a lake at rest** over a rough bed with islands (0.9 m/s), so it is not usable as written. The others do.

All in [flux.txt](../../research/water/results/flux.txt).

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
| As the engine: usual step, speed cut off | 1.8% | 1.00 | 82.3%, adds 12% energy | 1.00 |
| Usual step, no cut | 1.8% | 1.00 | Breaks up | – |
| One step for all, up to 4× | 1.9% | 0.95 | **1.2%** | 2.32 |
| Tile by tile, up to 4×, plain borders | 3.1% | 0.44 | 5.6% | 1.44 |
| **Tile by tile, up to 4×, smooth borders** | **2.0%** | **0.45** | **1.3%** | **1.42** |
| Implicit, usual step | 14.0% | 1.00 | 12.1%, adds 24% energy | 1.00 |
| Implicit, step set by the flow | 31.5% | 0.25 | 1.3% | 2.87 |

- **Work** is the number of cell steps against today. An implicit step also needs a solve.
- **Borders matter most.** With plain borders 11 to 25% of a small pulse bounces back where the step changes. With smooth ones it is 1.1 to 2.3%, as on an even grid (1.5 to 2.3%). Smooth means: neighbours differ by one halving at most, and a fast tile sees the slow side's change spread over time.
- **What crosses a border** is taken and given in the same moment, so nothing is counted twice or lost.
- **Implicit is not too dear, it is too soft.** One pressure sweep over 1024 × 1024 cells takes 0.007 ms, and 5 to 40 sweeps are enough. But it blurs short waves, and a dam's front is limited by its flow, which it does not help.

### In two directions

192 × 192 cells, tiles of 16, the engine's scheme for one layer ([tiles.txt](../../research/water/results/tiles.txt)). Error in matter misplaced; time reckoned from what the engine's own passes cost, for a world of 4096 such tiles.

| Case | Usual step | One step for all, up to 4× | Tile by tile, best of three ways |
|---|---|---|---|
| Water circling in a bowl, shore always moving (exact known) | 1.78%, 57 ms/s | 1.77%, 41 | 1.77%, 40 |
| 8 m of water let go, round, off a tile's middle | 0.46%, 57 | 0.80%, 37 | 0.80%, 34 |
| Lake beside a shelf, edge at 45° | 2.43%, 57 | 2.55%, 54 | 2.77%, 48 |
| Wave down a rough slope, with friction | 0.36%, 57 | 0.92%, 26 | 0.92%, 26 |
| 6 m of dry sand falls | **19.4%**, 57 | 0.95%, 53 | 0.81%, 64 |

- **Correct:** not one unit lost, a lake at rest stays, no sign of the tile corners in the round case.
- **Not worth it:** each halving is a round over the world with a fixed cost. In 67 scenes of the atlas, tiles would beat one step for all by 10% in only 4.
- **The sand shows the real gain:** the usual step cuts its speed off and gets it wrong.

### Measured on the GPU

The engine as it is, 512 × 512 cells, one step for the whole world, sized from the state every four steps ([adapt.txt](../../research/steps/results/adapt.txt)). Error against an eighth of the step.

| Case | Usual step | Sized, up to 2× | Half the usual step |
|---|---|---|---|
| 1 m of water let go | 70 ms, 0.11% | 38 ms, 0.24% | 135 ms, 0.05% |
| Wave down a rough slope | 70 ms, 0.28% | 37 ms, 0.66% | 133 ms, 0.11% |
| 3 m of mud slides | 43 ms, 0.20% | 26 ms, 0.37% | 83 ms, 0.08% |
| 6 m of dry sand falls | 30 ms, 0.97% | 25 ms, 1.35% | 55 ms, 0.41% |
| 20 m of water let go; lake beside a shelf | 29, 32 ms | 31, 31 ms: **nothing saved** | 54, 58 ms |

- **Half the time, twice the error.** So it is a choice of quality, not a better method: at equal accuracy nothing is saved.
- **Not counted:** the time to choose the step. Reading the state back costs about 0.35 ms per step, more than the step itself, so the GPU would have to choose.
- **Tile by tile was not run on the GPU.** It needs changes to the engine's shader, and the reckoning above gives no reason to make them.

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

### What I propose

**Only ever make the step smaller, never larger than today,** for the whole world, whenever

> (fastest flow + 1.41 × fastest wave) × step / cell > 0.7, or fastest flow × step / cell > 0.5

- **What it cures:** the speed cut, and waves past their limit. In the atlas that is scenes 34, 46, 58 and 64.
- **What it costs:** nothing where neither limit is met; up to 2.3 times the steps for an 80 m dam.
- **Withdrawn:** my earlier rule, larger steps tile by tile to save time.
- **Not built.** Contact stiffness depends on the step, so the hidden fall must be settled first, or a change of step will move every thing.

## Every limit in the engine

**The engine now counts them.** `World::limits` tells how often each acted and how much it held back. Counting changes no result: 71 of 73 scenes of the atlas give the same bits as before, and the two others (08, 12) did not repeat before either. It costs 1 to 2% of a step.

| Limit | Kind | When it acts, it | Scenes of 73 |
|---|---|---|---|
| Speed ≤ half a cell per step | Stability | Slows fast water and slides | 6: 09, 28, **34**, 46, 59, 64 |
| Ground water ≤ 0.072 per slow step | Stability | Slows seepage, up to 7 times (14) | 15 |
| A column gives ≤ a fifth of its free ground water at each side | Stability | Slows seepage | **39** |
| Contact spring sags over a tenth of a cell | Stability | Hides a sag of metres | 10, all with solid things |
| Push of soft ground on a thing ≤ 3 × its weight | Stability | Softens hard landings | 2: 08, 13 |
| A step under a thing over 0.6 of a cell is no slope | Method | Leaves out part of the slope | 9 |
| 6 rounds in the contact solver | Method | Weakens forces, adds no energy | **35**, rarely in each |
| Rock sheds ≤ 2 m/s | Method | Slows the fall of tall cliffs | 2: 06, 55 |
| Silt ≤ 30% of the water | Guess at nature | Stops picking up sand | 9 |

20 scenes meet no limit. Every scene and amount: [limits.txt](../../research/steps/results/limits.txt).

- **Corrected:** I wrote that the contact solver never needs more than its rounds. In a test of 100,000 made-up stacks that held; in 35 scenes some faces run out, 14,093 times at most (44). How much force that costs is **not** counted.
- **The ground water limit is the common one.** No one had looked at the fifth-of-free-water rule, and it acts in more than half of the scenes.
- **Amounts are sums** over all faces and steps, not shares of what did move. They tell which limit matters where, not how wrong the answer is.
- **Not counted, as they cannot act or only bound a number:** rock stands ≤ 2,000 m; lava stiffness, which would need lava above 1,215 °C; 26 halvings for vertical speed. Columns over 1,600 m and too much heat are in the ledger as strained.
- **Missing law, not a limit:** ground with strength does not hold from the side ([15](15-what-a-column-must-know.md)).

A limit that acts is one sign that a step is too long, not a measure of error. A step can meet no limit and still be less exact: twice the step gave about twice the error ([measured](#measured-on-the-gpu)). Choosing the step will also need an error estimate, wave speed, contact, reactions and the coupling between passes.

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

450 states of one crate on snow were saved. Each was stepped once, again and again, with four to six programs side by side ([replay.txt](../../research/steps/results/replay.txt), [replay.patch](../../research/steps/attempts/replay.patch)). A race should scatter. A driver that swaps code once should switch once.

| Seen | Meaning |
|---|---|
| The same state gave a second answer, and later the first again | **Not one switch for good,** as I had thought |
| 130 odd answers in about 21,000, all within a few spells | Not scatter |
| In a spell, a state gives the same odd answer each time, also with a full wait after every pass | Not a missing barrier between passes |
| Everything that goes into *speed + force / mass × step* and the force itself: the same bits every time. Only the result differs | **No race before that line** |
| 104,000 replays packed into few submissions: none odd | It depends on how work is handed to the GPU |

- **My earlier recorder could not show this:** it mixed the force and the speed into one number.
- **What is left** is that the GPU runs that line in two ways that round differently, for a while at a time. I cannot see why; it is one card and one driver.
- **Known or new shader:** earlier 15 of 16 runs parted with a shader the driver knew and 2 of 16 with a new one. The new test neither confirms nor explains that.
- **A race elsewhere is not excluded.** This covers one thing on snow. All scenes without things have repeated so far.

### What we ask for

| Kind | Requirement | Now |
|---|---|---|
| **Strict** | Same commit, shader, card, driver and backend: the same bits in columns, contents, speeds and things | **Met without things. Not met with them** |
| **Numerical** | Other cards or drivers: books balance to the unit, and results stay within a bound set per test | No second card tried, no bounds set |

Records now hold the commit, a hash of the shader, the driver and a hash of the *whole* state (`whole_hash`). The older `state_hash` leaves out speeds and things.

### Tests that fail when many run at once

Seen once: 7 of 11 contact tests failed with all suites side by side, and all passed in four runs alone. The answers were not wrong. Under load those tests were given DirectX instead of Vulkan, and the shader does not compile there. So it is neither chance nor the physics. **Cured:** `Gpu::new` asks for Vulkan (Metal on a Mac), stops with a clear message if there is none, and puts backend and driver in its name. `WGPU_BACKEND` can choose another. All six suites side by side now pass, 60 tests.

**The other half of it, found later the same day:** when two threads of one program ask for the GPU at the same moment, the driver may tell one that there is none. The `steps` suite failed that way in 9 of 60 runs, and never with one thread. `Gpu::new` now lets one thread in at a time: 0 of 180. Separate programs that start at the same moment are not covered by this. It is a fault of the set-up and has nothing to do with runs that part in the last digit.

## Next

1. **Contact:** the two cures of [15](15-what-a-column-must-know.md), joined. The test `a_block_at_rest_is_carried_whole` waits for them, and the crate must also come to rest.
2. ~~Counters for the limits~~ Done.
3. **A smaller step where speeds are cut off,** after contact.
4. **Ground water:** more rounds where the limit is hit, together with pressure under sealed ground.
5. **Things:** the same bits every time, or a stated bound.

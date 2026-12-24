# Time steps, energy and hidden limits

23 December 2026. What the time step must satisfy, where false energy comes from, and every limit built into the engine.

**In short**

- **The shaking ground is not a time step fault.** All the false energy comes from one GPU pass, the contact between a solid thing and the ground (`press`). My earlier advice, smaller steps under heavy loads, was wrong: it would have hidden the fault.
- **Only very deep water and extreme loads need smaller steps.** 67 of 73 scenes never pass the stability limit, and 59 stay under half of it.
- **Seven scenes poured more when the step was finer.** That is repaired, and all seven now hold up.

## Where the energy comes from

`World::step_by_step` runs one step pass by pass, so the energy can be counted after each. A block on 1 m of dry sand, 0.1 m cells, 4 s:

| Pass | 16 t/m², 1/120 s | 16 t/m², 1/240 s |
|---|---|---|
| Gravity and flow (`drive`) | +7,224 kJ | +1,516 kJ |
| Friction | −7,357 | −1,515 |
| Moving matter (`commit`): motion / height | −57 / +2.5 | −0.1 / +1.1 |
| **Contact (`press`), given to the ground** | **+192** | −0.3 |
| **Contact (`press`), motion of the block** | **+2,117** | +22 |
| Block sinking | −23 | −24 |

- **Without contact the ground only loses energy:** the other passes together take out 187 kJ.
- **Gravity and friction look huge** because ground at rest is pushed and held again on every step.
- **The books cannot name a loss that the method makes by itself.** Friction and numerical loss are one number here.

### The cause

The ground's push on a block is a spring. To stay stable it may be no stiffer than `0.12 × density / depth × (cell / step)²`, here 27,600 Pa per metre. So it has to give way by *load / stiffness* before it carries the block:

| Load | Sag it needs | Seen |
|---|---|---|
| 4 t/m² | 1.42 m | 1.40 m, after 2.4 s |
| 16 t/m² | 5.7 m | Falls to −60 m at 31 m/s, 5 to 36% of its weight carried |

- **Nobody saw it,** as the reported height adds the sag back. A block that seems to rest is falling out of sight.
- **While it falls, the ground feels only part of the weight.** Later the stored motion comes back as a push: a launch.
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
| The false energy | `cargo run --release --bin books -- 16 1 0.1 4` in `research/steps` | `press` gives the block about +2,117 kJ |
| The same, calm ground | `… -- 4 1 0.1 3` | Sag settles near 1.4 m, no false energy |
| The rejected remedy | `git apply research/steps/attempts/first-touch.patch` on the shader of `379fd08` | 3 tests for things fail |

Arguments of `books`: load in t/m², how many times finer the step, cell size, seconds. Stored output: [books.txt](../../research/steps/results/books.txt).

- **The numbers to watch:** `Thing::z` is the inner position, `give` the hidden sag, `height()` their sum. Only the sum is shown to a player, so a test on height alone cannot see this fault.
- **Expected sag:** load × g / stiffness, stiffness = 0.12 × density / depth × (cell / step)². It depends on cell and step, so it is numerical and not the ground giving way.
- **A cure must show:** the sag does not depend on the step; `press` never adds energy to a body at rest; footprints, floating, pushing and picking keep their tests as they are.
- **Not shown yet:** that this fall causes *every* launch. In scene 58 a block still flies 269 m at a quarter step.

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

**What that means for steps that differ by place:**

- **Smaller steps in some tiles** would help few scenes. Smaller steps everywhere cost in proportion: twice as many, twice the time.
- **Larger steps in most tiles** could save more: 59 scenes stay under half the limit. But contact and ground water have limits of their own.
- **Not measured yet:** steps by tile, by process, or one solve for the waves. The order to compare them: water alone with an implicit solve, then by tile with one shared flow per face.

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

**To do:** a counter in the engine for each "No" that changes an answer. It has to wait until the shader file is free.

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

Still open; no rounding goes into the engine. Known: of the two runs, the inputs to the sideways step that were recorded are the same bits, and so is the summed force ([11](11-what-the-data-says.md#3-runs-that-do-not-repeat)). Not yet excluded: how the graphics driver joins multiply and add.

## Next

1. **Contact:** solve the block and the ground under it together. The test `a_block_at_rest_is_carried_whole` is there, skipped until it passes.
2. **Counters** for hidden limits.
3. **Deep water:** an implicit solve against steps by tile, with the smaller step everywhere as reference.
4. **Ground water:** more rounds where the limit is hit, together with pressure under sealed ground.

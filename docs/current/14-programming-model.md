# 14 The programming model: matter first

24 December 2026. What MatterBaby is meant to be, in fixed words, and how far today's code is from it. **Approved, with corrections, on 24 December 2026.** Steps 1 and 2 of the [order of work](#order-of-work) have begun.

> **MatterBaby is a material-centric multiphysics engine** ("matter engine" for short): a GPU library for building and evolving physical places from what matter is made of, how it is arranged, its state, and the laws it follows.
>
> Forms that adapt by themselves are a research aim, not something it can do.
>
> **Today** it is a column engine for layered ground, water, snow and lava, with solid boxes standing on it.

**In short**

- **The aim fits what is here.** [09](09-representations.md#the-matter-contract) already says that columns and points only *write matter down*. The public interface says so only for questions ([`ask.rs`](../../src/matter/src/ask.rs)): whoever *builds* a world must still think in columns and six slots.
- **The largest gap is not a name.** A new material cannot be added as data. It needs a slot, a place in a fixed order, and changes in the shader.
- **Done:** every material number means one thing, and there are questions to ask instead of columns to read. No result changed.
- **The next milestone:** a new material as data, without one line of engine code for it.

## Words

| Word | Meaning | Not |
|---|---|---|
| **Matter engine** | The whole library | A solver |
| **Domain** | The region of space simulated | A terrain |
| **Element** | What ordinary chemistry never makes or destroys. Its amount is conserved | – |
| **Species** | A chemical substance whose amount is counted, such as water or silica. Reactions turn species into others, and the elements and the heat must balance | A material |
| **Phase** | Solid, liquid or gas form of a species. Follows from energy, pressure and composition *at balance*. Away from it (supercooling, slow freezing) the share of each phase is state of its own | A new material: ice is water |
| **Material definition** | Data: species it is made of, structure, properties as numbers *or functions*, which laws apply, the range where that holds, and sources | A category of object; a fixed row of numbers |
| **Mixture** | Several materials in one place, with a stated rule for how they share load, heat and flow | A new material |
| **Material state** | What must be known about a portion of matter to go on from here, whatever form it is written in | One layout that every form must share |
| **History** | The part of the state that remembers: bonds, damage, plastic strain | – |
| **Property** | Strength, viscosity, density … Some are given by the definition, some worked out from state, some depend on history. A worked-out one may be kept as a copy, but the state decides | – |
| **Constitutive model** | The rule from state to stress or flow. Stress is worked out, or carried as state where the rule needs its past | A solver |
| **Equation of state** | The rule from amount and energy to temperature, phase, pressure | – |
| **Material field** | How state is spread through a domain, smoothly or with jumps | A grid |
| **Interface** | A sharp boundary between regions or phases | A steep gradient |
| **Body** | Matter that hangs together. It may come about by itself or be put there at the start | A rigid body, which is one way to write a body down |
| **Operator** | One mechanism that changes state: flow, heat, dissolving | – |
| **Representation** | How state is written down: columns, intervals, volumes, points, rigid bodies | What matter is |
| **Discretization** | How equations are approximated on a representation | A law |
| **Solver** | An algorithm for one mathematical problem: contact, pressure | The engine |
| **Integrator** | How state goes forward in time | – |
| **Kernel** | One GPU or CPU program | – |
| **Ledger** | The account of what came in, went out and changed kind | A score |
| **Observation** | An answer worked out from state, with its error and validity | State |

**Where the words come from:**

- **Properties worked out on demand and used by the physics:** the [MOOSE material system](https://mooseframework.inl.gov/releases/blackbear/2021-05-18/syntax/Materials) does this, and stores earlier values only when a law asks for them, as they are costly in memory. That supports a small state and many derived properties.
- **Memory in cemented ground:** [Oliynyk and Tamagnini](https://www.boa.unimib.it/retrieve/c36027b6-dc47-449d-9964-56f43b2901f1/Oliynyk%20et%20al-2020-Open%20geomechanics-VoR.pdf) describe crushable cemented grains with two memory variables, one for broken grains and one for bond damage. Our one bond number mixes them.
- **Coupling mechanisms one after the other** makes an error that depends on the step ([marine sediments](https://arxiv.org/pdf/2611.23748)). Our slow passes run every 64th step, and that error has not been measured.
- **What others offer developers:** [Genesis](https://genesis-world.readthedocs.io/en/v0.3.3/api_reference/material/mpm/index.html) gives an object a shape and a material tied to a method, such as `MPM.Sand`. So there the method and the name are chosen by the user. We want neither.

I read search summaries of these, not the full texts.

## Changes I would make to the proposal

| Proposed | Better | Why |
|---|---|---|
| Energy, temperature and pressure all in the state | Store energy. Work out temperature and pressure | Stored twice, they drift apart |
| Stress in the state | Only where a law needs its past, and never averaged when merging | Worked out from strain where that is enough. [15](15-what-a-column-must-know.md) shows a case where it is not: sideways stress in ground |
| Position, volume and shape in the state | Agreed: where matter is, its shape and what it touches are physical facts. How they are *coded* belongs to the form | Equal amounts can lie in quite different shapes |
| Energy alone gives the phase | At balance only | See *phase* above |
| Everything from composition | Composition *and* structure *and* history | As the proposal says itself: diamond and graphite |
| Nine module folders | Keep them as headings now. Split when a second representation enters the engine | The engine is two large files with one representation. Empty layers would only cost |
| "Adaptive numerical representations" in the description | Leave out until one works better | Adaptive runs do not pay yet, in space ([09](09-representations.md)) or in time ([12](12-time-steps.md#ways-to-step)) |

## The model

```
definition (data) ──┐
                    ├─► properties ─► operators ─► exchanges ─► new state
state + history ────┘                     │             │
        ▲                          solvers, steps     ledger
        └── written down by a representation, chosen by its error
observation ◄── state only, never the representation
```

Five rules:

1. **Amounts and where they lie are the truth.** Temperature and strength are worked out from state. Elements are conserved; species may turn into each other, with the heat booked.
2. **No law asks for a name.** It asks for numbers and state.
3. **What leaves one place arrives in another,** once, and is booked.
4. **A numerical limit is never a property.** If it acts, it is reported.
5. **An answer carries its validity.** "Cannot tell" is an answer.

### State and properties

| Quantity | Kind | Today |
|---|---|---|
| Amount of each species, whole units | State | Yes, as six layers, rock, silt, dissolved rock, cement. Dissolved rock forgets which rock it was |
| Where it is: place, shape, what touches what | State | Heights of layers in columns |
| Phase | From energy at balance; else state | Water and ice share one; snow and lava are their own layers |
| Internal energy | State | Lava, water and snow only |
| Momentum | State | One sideways speed per layer and face; none upward |
| Pores and what fills them | State | Rubble and sand only, a fixed 2/5 |
| Grain size | Structure | No |
| Bonds, cement | History | One byte per layer; one amount per column |
| Damage, plastic strain, cracks | History | No |
| Strength, friction, viscosity, seepage | Property | Worked out each step. Some fractions are fixed in the shader |
| Stress, pressure | Property, or state where its past matters | Weight above only. Sideways stress is missing ([15](15-what-a-column-must-know.md)) |
| Fabric, direction | Structure | No |

### Gradients and sharp borders

| | Sideways | Up and down |
|---|---|---|
| **Smooth change** | Yes, from column to column | **No:** each layer has one value |
| **Sharp border** | Yes, at a cell's edge | Yes, between layers, in one fixed order |
| **Gap, repeat, overhang** | – | **No** |

So "bedrock turning gradually into gravel with depth" cannot be written down today. It needs intervals or volumes that each carry their own state. Mixing laws are needed only where one cell holds a blend, and must state what they assume: for stiffness, loading side by side and end to end give very different bounds.

## The interface to aim for

**Illustration only. None of this exists.**

```rust
let granite = Material::load("granite.toml")?;            // data: species, structure, laws, numbers, sources
let mut place = Domain::new(bounds, Accuracy::cells(0.1));

place.fill(below(slope), State::of(&granite).with_pores(0.01))?;
place.fill(between(slope, surface), |at| State::of(&granite)  // the same rock, more broken towards the top
    .with_damage(depth_ratio(at)).with_pores(0.01 + 0.35 * depth_ratio(at)))?;

place.boundary(Side::Top, Air { celsius: -5.0, sun_w: 200.0 });
place.influence(Gravity::uniform(9.81));

let report = place.advance(seconds(2.0))?;                // what balanced, which limits acted
let ground = place.ask(Support::under(foot, newtons(800.0)))?;
println!("{:?} ± {:?}, {:?}", ground.sinks, ground.error, ground.validity);
```

- **`fill` may refuse.** A cave in a column world is an error, not a silent approximation.
- **No representation is named.** The caller gives an accuracy; the engine picks a form or says it cannot.
- **A foot, a crate and a wheel** are matter from outside, joined by force and position. They are not a second kind of world.
- **`advance` owns the time step.** Today the caller owns `dt`, and it changes how stiff the ground is.

## From today's code

| Today | What it really holds | Where it belongs | What is mixed |
|---|---|---|---|
| `materials/earth.toml`, `Materials` | What each material is, with units, and its family of laws | Material definition | A family has one slot, so there can be six loose materials at once and one of each family |
| `Material` | 14 numbers, one meaning each | The same, as the GPU reads it | – |
| `mats: [Material; 6]`, `RUBBLE … SNOW` | Which material, *and* its place in the stack | Definition; representation | **Identity and order are one number** |
| `Params` | Size, step, gravity, weather, laws, sleep limits | Domain, boundaries, influences, definitions, numerics | Physics with tuning |
| `Column`, `held` | Amounts, heat, bonds | State, written as columns | `kind` also carries the weight on top while running |
| `Thing` | A box from outside | Boundary influence; later a body | Spring state `give`, `stiff` and `spot` is public |
| `Edit` | Adds or takes matter | Boundary exchange | Speaks in slots |
| `Ledger`, `World::limits` | Matter and heat accounts; every limit that acted | Ledger | No momentum or energy |
| `ask::View` | Material, density, temperature, gaps, wetness, bonds, speed, interfaces and surface at any place | Observation | Strength and load are not answered yet |
| `World` | State, memory, GPU passes, reading back | Domain, runtime, observation | All in one type |
| `Room`, `Use` | Memory | Runtime | Rightly separate |
| `contact.rs` | Friction between layers | Solver | Clean |
| `matter.wgsl` | Laws, discretization, storage | Operators, constitutive models, runtime | `k < MUD` stands for "is porous" ([audit](reviews/2026-12-24-forced-list.md)) |

**Missing altogether:** species apart from materials, elements, equation of state, errors for answers (only the width of the patch and "not modelled" are given).

## Order of work

It follows the audit's order. Steps 1 and 2 run beside the contact work, as neither changes a result.

| Step | Change | Must hold |
|---|---|---|
| 0 | Use these words in documents | – |
| 1 | **Questions** beside `columns()`. *Done:* height, what is here, interfaces, state, limits that acted. *Open:* what it can bear, which needs [15](15-what-a-column-must-know.md) | Reads only; same bits |
| 2 | **One meaning per number.** *Done:* `a` and `b` split into `lift_pa`, `fall`, `stiffen`, `glow`. *Done:* materials read from a file; most fixed fractions out of the shader; several grains or pastes in one world. *Open:* the rest, below | Same bits with today's numbers; step time within 2% |
| 3 | Porosity as data; any flow may pick up any loose grains | Old scenes the same where nothing new applies; new ones against measurements |
| 4 | Species with one heat curve each; snow, ice and water become one | Heat exact; melting and freezing checked by hand |
| 5 | Material apart from place in the stack | Renaming materials changes nothing; no energy added. A first try failed ([09](09-representations.md#named-materials-in-todays-engine)) |
| 6 | A second representation behind the same questions | Valid where columns are not, or better at equal cost |
| 7 | The new interface as the main one; modules split along it | Gaia uses only that |

### Done: materials from a file

`Materials::read` reads definitions in TOML, `Params::of` makes a world of them, and `World::named` gives answers their names.

- **A new material without a line of code:** glass beads, friction 0.4, run out to 7.2 m where sand stops at 5.4 m. Swapping the names of sand and mud changes no bit.
- **Each number can say where it comes from:** unit, measured, derived or assumed, source, give or take, and where it holds. `Materials::facts` tells it. "Measured" without a source is refused. **All numbers that came with the engine count as assumed.**
- **Units are checked** and turned: 5 MPa is 5,000,000 Pa, and a density in Pa is refused.
- **What a family cannot use is refused,** and nothing is filled in silently: what must be there and is not is a fault. All faults are told at once.
- **Friction and viscosity together are refused** because this engine's layers cannot do both. Real matter can.

**Moved out of the shader:** gaps in rubble and sand, heat capacity and melting point of the melt, where its viscosity was taken, where slush locks, friction of ice.

**A fault found on the way: the engine made weight.** Rock that broke and grains that turned to rock changed by fixed ratios, right only for 1,800 and 1,600 kg/m³. With 1,500 and 1,473 it gained 0.5%. The ratios now follow from the densities; a test with three pairs keeps the weight to the last unit.

**Not the same bits any more.** The same arithmetic with numbers from memory instead of constants is rounded differently. Checked against the version before:

| | |
|---|---|
| Engine tests | All pass |
| Scenes compared, of 73 | 48; the rest did not fit in the time |
| Mass and heat off | 0 |
| Verdict changed | 0 |
| Same outcome, word for word | 43. The others: a lake 628.1 instead of 627.9 m³; a 4 t crate pushed 0.9 instead of 0.4 m; three as small or smaller, two of which match the [atlas](experiments/README.md) |
| Time for a step | −2 to +2.5%, by scene; about 1% more |

With the old numbers written back as constants, one scene without grains gave the old bits again. Same bits as before is a check against slips, **not a proof that the physics is right.**

### Done: a layer is what its numbers say

The shader no longer asks for a place in the list. It asks whether a layer has gaps, whether broken rock becomes it, whether water carries it. The lowest three layers may be **any mix of grains and pastes, grains below:** three sands and no mud, or one sand and two clays. The order stands in the file under `[arrangement]`, apart from the materials. It costs no time (steps −1.5%, median of 18 cases).

| Test | Result |
|---|---|
| The same sand stored in each of the three places, dry and soaked | 0 µm apart |
| One sand under two names, side by side | 0.5% of it lies elsewhere |
| One on the other | 4.5% elsewhere |
| **In stripes one column wide** | **11.5% elsewhere** |
| **Chequered** | **14.7% elsewhere: it stands 2.00 m high, where one sand slumps to 1.42 m** |

**So two sands work in broad pieces, not finely mixed.** The cause is known: the law for uneven loads takes sand *beside* a layer for sand *on* it. Without that law the chequered case comes to 2.3%, but loads would no longer be carried. Comparing loads at one common level was tried and **rejected:** chequered still 10.7%, one on the other worse (10.3%), and one test on sleeping ground failed.

**Proposed next, to be tried apart from the engine first:** what moves as one is a *body*; what it is made of is its *mixture*, carried along like silt and cement are today. Neighbouring grains then share one speed and one load, and a sand under two names is one sand by construction. Order from bottom to top is the order of bodies, and that may then repeat. Price: a mixture for each body, and mixing inside a body is not resolved in height.

**Three faults found on the way:**

- **Rock was unbreakable for most densities.** Weight was kept by turning rock to rubble in exact lots. For 1,800 kg/m³ a lot is 2 µm; for 1,801 it is 1.8 mm, and every smaller chip was dropped: 0 cm³ at 400 J instead of 4.64. Now units turn one by one, and what rounding adds or takes is booked to the last bit: about 1e-8 of what changed. Densities with a simple ratio are never rounded.
- **Wet rubble was lifted as if it had the density of sand.** Mended. It grips better when wet, so a slide brings 32 instead of 36 m³ into a lake.
- **Water picked up sand through mud or lava lying on it.** What covers grains now shields them.

**Would storing weight instead of depth be better?** Then all conversions are one to one and rounding goes away. The price is a multiplication for each layer wherever depth is needed, which is nearly everywhere, and depths that are rounded instead of weights. With rounding at 1e-8 and booked, that alone does not pay for it. **It will once depth must change without a change of matter:** sand that loosens or packs, heat, pressure. The sand laws under study need just that, so the two belong together.

### How runs are compared

[`compare.py`](../../research/regress/compare.py) holds numbers against the least that matters for their unit, not words. All 73 scenes, before the material file against now: books balance, no verdict changed, 51 the same bits, 17 differ by less than matters, 5 by more:

| Scene | Change | Cause |
|---|---|---|
| Slide into a lake | 36 → 32 m³ | Wet rubble. Undone alone, the old result returns |
| Boulders downhill | one of four: 12.7 → 12.3 m, sunk 1.01 → 1.19 m | The same, shown the same way |
| Wave on a beach | a 4 t crate, 0.9 → 0.4 m | Inside its own spread, below |
| Ice thaws | three things bob out of step with before, by millimetres; same end | Not traced |
| Snowmelt | 14 → 15 m³ dried up | Last digit of a rounded number |

**The 4 t crate is not a matter of the new numbers.** Its start was moved by 0 to 64 µm, 17 runs with each version. Before the change it went 0.4 to 2.1 m, after it 0.4 to 0.9 m, and one start repeated exactly gave both 0.4 and 0.9 m. So the scene decides nothing about that crate. **It is a weakness of the contact:** a wave that nearly moves 4 t is a close call, but identical starts should give identical ends.

**Still fixed in the code:**

- The tenth of the water that clings to grains, the pull of damp sand, how fast heat passes to air and water.
- Heat of melting and boiling, so melt, water and snow must keep their densities. Others are refused.
- Rock weighs what the melt weighs.
- Water keeps count of one kind of grains it carries. A second with a `lift_stress` is refused.
- Melt, water and snow have fixed places, and no material can lie in two.
- Ranges of validity are words. Nothing checks them, and uncertainty is not carried through.

**The test for the whole aim:** add a material as a file of data. No line of engine code changes, and swapping two materials' names changes no result. It holds for materials within the families of laws there are. A truly new mechanism may need a new operator.

**Before steps 3 and 4** the papers behind them have to be read in full. So far I read summaries.

## What is real

| Built and tested | Tried outside the engine | Aim |
|---|---|---|
| Layered ground, water, snow, lava in columns | Layers in any order; gaps and tunnels | Any arrangement |
| Exact mass and modelled heat | Closed energy account for points | Closed energy account everywhere |
| Bonds, cement, soaking, dissolving | Soil as points with plastic strain | Damage, cracks, grain sizes |
| Boxes that stand, sink and float, **with known faults** | Changing form and back | Bodies that turn, touch and break |
| Fixed time step | Sized steps, by world and by tile | Error-led choice of step and form |
| – | – | Chemistry beyond dissolving, gas, creep |

## MatterBaby and Gaia

**MatterBaby defines how matter behaves. Gaia defines a world in which matter exists.** Gaia's draft contract says *substance* for a row of data. Here that is a *material definition*, which may hold several *species*. The two words must not be mixed.

**Version 2 of the contract** uses these words and has all seven corrections asked for here. It is approved as binding by the owner of both projects. **The revision that counts is Gaia commit `6154090224f722395b53a3ea414d74e18a26eef3`,** file `docs/current/architecture/matter-contract.md`, of 24 December 2026. Its heading there still says "draft" and "not binding", from before the approval; Gaia has been asked to correct that.

**Who chooses the form of storage:** Gaia states physical requirements, domains, borders, accuracy and the budget. MatterBaby chooses and runs the form, by validity, accuracy, stability and measured cost. None is preferred everywhere. Until automatic choice is validated, it may be chosen by hand through experimental interfaces. **If no form meets the requirements, that is reported,** never replaced in silence. Open, with no silent default: trapped gas as matter, how much history a law needs, how uncertainty is written.

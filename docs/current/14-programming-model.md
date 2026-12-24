# 14 The programming model: matter first

24 December 2026. What MatterBaby is meant to be, in fixed words, and how far today's code is from it. **A proposal: no code was renamed or moved for it.**

> **MatterBaby is a material-centric multiphysics engine:** a GPU library for building and evolving physical places from what matter is made of, how it is arranged, its state, and the laws it follows.
>
> **Today** it is a column engine for layered ground, water, snow and lava, with solid boxes standing on it.

**In short**

- **The aim fits what is here.** [09](09-representations.md#the-matter-contract) already says that columns and points only *write matter down*. The public interface does not say so yet: whoever uses it must think in columns and six slots.
- **The largest gap is not a name.** A new material cannot be added as data. It needs a slot, a place in a fixed order, and changes in the shader.
- **Next step I recommend:** make material numbers mean one thing each, and give outsiders questions to ask instead of columns to read. Both can keep every result the same to the last bit.

## Words

| Word | Meaning | Not |
|---|---|---|
| **Matter engine** | The whole library | A solver |
| **Domain** | The region of space simulated | A terrain |
| **Species** | A chemical substance whose amount is counted, such as water or silica | A material |
| **Phase** | Solid, liquid or gas form of a species | A new material: ice is water |
| **Material definition** | A row of data: species, structure, and which laws apply with which numbers | A category of object |
| **Material state** | What is stored about a portion of matter, enough to go on from | Anything that can be worked out from it |
| **History** | The part of the state that remembers: bonds, damage, plastic strain | – |
| **Property** | A number worked out from definition and state: strength, viscosity, temperature | Something stored |
| **Constitutive model** | The rule from state to stress or flow | A solver |
| **Equation of state** | The rule from amount and energy to temperature, phase, pressure | – |
| **Material field** | How state is spread through a domain, smoothly or with jumps | A grid |
| **Interface** | A sharp boundary between regions or phases | A steep gradient |
| **Body** | Matter that hangs together. Found, not declared | A rigid body, which is one way to write a body down |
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
| Stress in the state | Store strain and history, work out stress | Stress may never be averaged ([09](09-representations.md#the-matter-contract)) |
| Position, volume and shape in the state | They belong to the representation; the state holds amounts | Otherwise state depends on how it is written down |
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

1. **Amounts are the truth.** Geometry, temperature and strength are read from them.
2. **No law asks for a name.** It asks for numbers and state.
3. **What leaves one place arrives in another,** once, and is booked.
4. **A numerical limit is never a property.** If it acts, it is reported.
5. **An answer carries its validity.** "Cannot tell" is an answer.

### State and properties

| Quantity | Kind | Today |
|---|---|---|
| Amount of each species, whole units | State | Yes, as six layers, rock, silt, dissolved rock, cement. Dissolved rock forgets which rock it was |
| Phase | From energy | Water and ice share one; snow and lava are their own layers |
| Internal energy | State | Lava, water and snow only |
| Momentum | State | One sideways speed per layer and face; none upward |
| Pores and what fills them | State | Rubble and sand only, a fixed 2/5 |
| Grain size | Structure | No |
| Bonds, cement | History | One byte per layer; one amount per column |
| Damage, plastic strain, cracks | History | No |
| Strength, friction, viscosity, seepage | Property | Worked out each step. Some fractions are fixed in the shader |
| Stress, pressure | Property | Weight above only |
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
| `Material` | 12 numbers | Material definition | `a` and `b` mean different things for each material |
| `mats: [Material; 6]`, `RUBBLE … SNOW` | Which material, *and* its place in the stack | Definition; representation | **Identity and order are one number** |
| `Params` | Size, step, gravity, weather, laws, sleep limits | Domain, boundaries, influences, definitions, numerics | Physics with tuning |
| `Column`, `held` | Amounts, heat, bonds | State, written as columns | `kind` also carries the weight on top while running |
| `Thing` | A box from outside | Boundary influence; later a body | Spring state `give`, `stiff` and `spot` is public |
| `Edit` | Adds or takes matter | Boundary exchange | Speaks in slots |
| `Ledger` | Matter and heat accounts | Ledger | No momentum or energy. Only some limits are counted |
| `World` | State, memory, GPU passes, reading back | Domain, runtime, observation | All in one type |
| `Room`, `Use` | Memory | Runtime | Rightly separate |
| `contact.rs` | Friction between layers | Solver | Clean |
| `matter.wgsl` | Laws, discretization, storage | Operators, constitutive models, runtime | `k < MUD` stands for "is porous" ([audit](reviews/2026-12-24-forced-list.md)) |

**Missing altogether:** species apart from materials, equation of state, observation with error, validity.

## Order of work

It follows the audit's order and changes nothing about contact, which comes first.

| Step | Change | Must hold |
|---|---|---|
| 0 | Use these words in documents | – |
| 1 | **Questions** beside `columns()`: height, what is here, what it can bear, limits that acted | Reads only; same bits |
| 2 | **One meaning per number:** split `a` and `b`; move fixed fractions out of the shader into data | Same bits with today's numbers; step time within 2% |
| 3 | Porosity as data; any flow may pick up any loose grains | Old scenes the same where nothing new applies; new ones against measurements |
| 4 | Species with one heat curve each; snow, ice and water become one | Heat exact; melting and freezing checked by hand |
| 5 | Material apart from place in the stack | Renaming materials changes nothing; no energy added. A first try failed ([09](09-representations.md#named-materials-in-todays-engine)) |
| 6 | A second representation behind the same questions | Valid where columns are not, or better at equal cost |
| 7 | The new interface as the main one; modules split along it | Gaia uses only that |

**The test for the whole aim:** add a material as a file of data. No line of engine code changes, and swapping two materials' names changes no result.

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

**MatterBaby defines how matter behaves. Gaia defines a world in which matter exists.** The words here agree with Gaia's draft contract, except that its *substance* is our *material definition*. That draft is not confirmed on this side yet.

## For you to decide

1. **Is the description above the official one?**
2. **May steps 1 and 2 start once contact is settled?** Neither should change a result.

# 09 The same matter in different forms

This is an engine for matter. Columns, intervals, cells, points and rigid bodies are ways to **write matter down**. None of them is what matter is. A material point is a finite amount of matter with a history. It is neither an atom nor a block.

**Where it stands.** In a small 3D test, soil went from intervals to material points, collapsed, settled, and went back. Every unit of mass was kept. The change of form no longer creates energy, and every joule in the point method is now accounted for. **Two things are still wrong:** the more accurate point method adds energy to spinning bodies, and the adaptive run does not get closer to the resolved one on finer cells.

Measured on 23 December 2026, on the processor. It is a prototype, outside the engine. Nothing here has been timed on the GPU. The code is not in this repository, so these numbers cannot be checked from it.

## The energy account

Each path that energy can take is measured on its own. The sum then matches the change in total energy to rounding (1 part in 10¹² or better). Nothing is found by subtraction, and nothing numerical is called heat.

| Path | Kind |
|---|---|
| Plastic work, at the stress after yielding | Physical: may become heat |
| Work of loads | Physical |
| Points to grid and back | Numerical |
| Time step, and the overshoot that yielding then takes back | Numerical |
| Walls and held nodes | Impact is physical; not separated here |

**The old puzzle is solved.** Plastic work used to exceed the energy given up by 8 to 17%. The explicit step overshoots, yielding takes the overshoot back, and I had booked that as plastic work. In a loose collapse the two are each about as large as all the energy given up, and they cancel to within 0.4%.

### Simple motions, one at a time

Two ways to move speeds between points and grid: **plain APIC**, and **APIC that keeps differences** (each point keeps the part of its motion that the grid cannot show, fading at 5 per second, with its spin repaid).

| Test, 0.1 m cells | Plain APIC | Keeps differences |
|---|---|---|
| Translation, 1 s | Exact | Exact |
| Free fall, 0.5 s | 2 mm off in 1.23 m | The same |
| Rotation, 6 per second for 1 s: energy | −7.9% | **+2.7%** |
| The same while travelling at 2 m/s: energy | −7.9% | **+8.9%** |
| Spin in both | Exact | Exact |
| Elastic ringing, 0.5 s: energy | −12% | −2.5% |
| The same with a quarter of the time step | −36% | −4.2% |
| Column at rest: worst stress error | 3.9% of the base | 4.4% |
| Loose collapse: share lost in transfers | 19% | 5% |

- **Plain APIC never adds energy, but loses a lot,** and loses more the smaller the time step.
- **Keeping differences is far closer in every other test, but adds energy in rotation.** A smaller step does not cure it, and it depends on how fast the body travels, which no law of motion allows. It must not go near the engine like this.

### Is the reference converged?

A loaded bank, 1 m high. About 0.2 m³ falls.

| Change | Plain APIC | Keeps differences |
|---|---|---|
| A quarter of the time step, 0.1 m cells | 0.016 m³ | 0.007 m³ |
| Half the time step, 0.067 m cells | – | 0.002 m³ |
| 0.1 m cells against 0.05 | – | 0.038 m³ |
| 0.067 m cells against 0.05 | – | 0.018 m³ |
| Share of energy lost in transfers | 30 to 39% | 7 to 11% |

**In time, yes. In space, not yet:** the difference shrinks steadily, but the finest pair still differs by 9% of what fell. The time and transfer figures were taken before the spin repair, which hardly changes a collapse.

## Changing form without creating energy

A piece holds only sums: mass, first and second moments of place, momentum, moment of momentum, kinetic and elastic energy, volume, volume-weighted strain, bonds. New points get the best straight-line motion through those sums. That fit can never hold more energy than the motion had, so what is left over is never negative. The same is true of the mean strain.

A clod in flight, spinning and ringing, with random motion inside:

| | One change | 100 changes in a row |
|---|---|---|
| Momentum, spin | Kept to 10 digits or more | The same |
| Kinetic energy no longer shown | 0.7% | Settles after a few; no drift |
| Elastic energy lost by averaging | 12% of the elastic part | Settles |
| Energy created by any piece | None (10⁻¹³ J) | None |

Before, this step created 2.6%. Both left-overs are counted by themselves, never as heat. With solver steps in between, 50 changes cost 1.7% of the energy, because each change smooths what has formed since the last. So changing often is not free.

**Stress now survives,** through the mean strain. Plastic strain survives only as an average.

## The adaptive run, measured again

It starts as intervals, resolves where strength says it fails, and resolves neighbours when yielding reaches the border.

| Cells | Against its own reference | Work |
|---|---|---|
| 0.1 m | 0.019 m³ | 33% |
| 0.067 m | 0.029 m³ | 32% |
| 0.05 m | 0.034 m³ | 30% |
| 0.067 m, resolving 4 times earlier | 0.015 m³ | 37% |

- **The gap grows on finer cells.** So the match at 0.1 m was partly luck.
- **The border is the cause, not the way back.** Never going back to intervals gives the same gap. Resolving earlier halves it.
- **A fixed limit on yielding is not a sound error estimate.** It needs one that follows cell size, and a border that moves with the soil in place of one that holds it still.

## Pressure in filled passages

The earlier prototype pushed water into the rock. Now the water level and the storage under each roof are solved together (after Casulli and Stelling, from memory), and whole units are moved after.

| Case | Mass | Water above the roof | Rounds per step |
|---|---|---|---|
| Open passage | Off by 0 | None | 2 |
| Passage 0.1 m high, full | Off by 0 | None | 3 |
| Dip that stays full, like a U-tube | Off by 0; levels within 7 mm after 120 s | None | – |

This is a line of cells for one incompressible liquid. A network in two directions needs an iterative solver, whose cost is unknown. Trapped air is not included. Water in pores already has its own law (Darcy) in the engine.

## Which method for what

| Method | Good for | Weak at |
|---|---|---|
| Columns (built) | Wide, layered ground; thin flows | Overhangs, leaning faces, rolling over |
| Intervals with gaps | Caves, tunnels, repeated layers | Sideways contact between solids |
| Finite volumes, cut cells at boundaries | Liquids, pressure, heat, pores | Remembering deformation |
| FLIP | Lively splashing water | Noise; spin only partly kept |
| APIC | Moving matter without losing spin | Some smoothing |
| Points that own a volume (GIMP, CPDI) | Less noise when a point crosses a cell; CPDI follows large stretch and rotation | Cost; shapes that tangle |
| MLS-MPM with APIC | Collapse, flow and mixing of soil, snow, mud | Small time steps, pressure, energy |
| Finite elements | Bending and cracking of whole solids | Very large deformation |
| Discrete elements | Few large blocks and grains | Cost in bulk |
| Rigid bodies | Coherent things | Anything that deforms |

- **Finite elements to points** is an established change of form, triggered by distortion ([AFEMP](https://par.nsf.gov/servlets/purl/10397369), [column collapse](https://arxiv.org/pdf/2206.07169)). It is the natural route for things that bend first and break later.
- **Digital Molecular Matter** used finite elements with fracture in real time for *The Force Unleashed* ([overview](https://en.wikipedia.org/wiki/Digital_Molecular_Matter)). It fits wood, metal and rock slabs, not loose ground.
- **Grains and continuum together:** one hybrid used 88% fewer grains and ran 6.8 times faster than grains alone ([Hybrid Grains](https://history.siggraph.org/?p=198063)).
- **Merging two points into one** cannot keep both momentum and energy ([Teunissen and Ebert](https://homepages.cwi.nl/~ebert/JCPJannis2014.pdf)). Groups can. That is why unresolved energy needs a place of its own.
- **Remapping with energy:** multi-material methods exist that keep total energy exact and internal energy positive ([Kenamond and others](https://www.osti.gov/biblio/1771097)). They are a model for keeping the energy left over in a change of form.

- **Points with a volume.** [CPDI](https://my.mech.utah.edu/~brannon/pubs/7-2011-SadeghiradBrannonBurghardt-NME.pdf) lets each point's domain deform as a parallelogram. That is the closest published thing to finite pieces of matter without cells or point samples. It has **not been tried here**. The smooth kernel in this experiment treats noise from crossing cells in another way.
- **Energy in APIC.** [Jiang and others](https://www.math.ucla.edu/~cffjiang/research/apicjcp/apicjcp.pdf) prove that spin is kept, not energy. A [comparison](https://hal.inrae.fr/hal-04707839v1/document) puts its loss down to the averaging it shares with the oldest method. That fits the table above. I found no published proof of a closed account with plastic soil.

**Likely cost.** Published kernels take about 1 ns per point and step ([CK-MPM](https://arxiv.org/pdf/2412.10399): 3.7 ms for 4 million). At 0.1 m cells this soil needs about 14 small steps per frame step. By that estimate 50,000 points cost 0.7 ms, a third of the 2 ms budget, before any fixed cost. So points are for places that need them.

## The matter contract

What any form must be able to hand over, and what may be done with it:

| Quantity | When merging | If a form cannot hold it |
|---|---|---|
| Elements and species, whole units | Sum. Reactions move units between species and are booked | Not allowed |
| Internal energy: heat, phase, chemical | Sum. Temperature is worked out again, never averaged | Not allowed |
| Momentum | Sum | Not allowed |
| Spin | Sum about one point, with the part from moving the middles | Not allowed |
| Kinetic energy | Sum the total; what the new form cannot show becomes unresolved energy | Keep it as a number |
| Elastic energy | Sum | Book as lost to the change; not as heat |
| Volume, gaps, moments of place | Sum | Report the error in shape |
| Strain | Average by volume; the lost energy is never negative for a linear law | Rebuild from the weight above, and say so |
| Stress | **Never average.** Work it out from the merged strain and the law | – |
| Porosity | Not itself: sum gaps and solids, then divide | – |
| Damage, bonds, cement | Average by volume or bonded area only if alike. **A crack is a surface, and averaging closes it** | **Do not merge** |
| Plastic history | Average only if alike: strength is not linear in it | **Do not merge** across a slip surface |
| Anything with direction: cracks, layering, fabric | No average | **Do not merge** |
| Which laws it follows | Must be the same | **Do not merge** |

"Alike" has to mean: the merged piece yields at nearly the same load as its parts. That test is not built.

**What the column engine holds today:** the first two rows for what it models, momentum, heights, one bond number per layer. It holds no spin, strain, stress or unresolved motion. Chemical energy is not modelled.

Seven things stay apart: state, form, material laws, solvers, exchanges between forms, error estimates, and GPU storage. A material's name may point to its composition and laws. It may never decide order, place or behaviour.

**Choosing a form** means finding the cheapest one that is allowed. Not allowed is any form that breaks conservation, creates energy, cannot show the shape (a gap, an overhang), or whose indicator says it is outside its validity.

## Named materials in today's engine

| Where | Depends on names | General mechanism | Status |
|---|---|---|---|
| Order of layers | Six fixed slots | Where matter was put, changed only by motion | Next; needs the storage of [08](08-storage.md) |
| ~~`sunk`~~ | ~~Lava on mud~~ | Any heavier liquid on a lighter one | **Done.** Same bits, same speed |
| `next_up` | Snow and water swap | Lift against weight, for any grains in any liquid | Goes with the order |
| `k < MUD` | Rubble and sand are porous | Porosity of the material | Next. Must change in the groundwater pass at the same time |
| `warm`, snow and lava | Melting, freezing | One heat curve per species; water ice and snow are the same species | Larger change |
| `warm`, minerals | Dissolved rock, cement | Solubility per species; already general in form | Later |
| Water picking up sand | Water and sand | Any flow over any loose grains | Easy |

**How sinking works now.** A heavier liquid resting on a lighter one pushes on it with the difference in weight. That is only a push. The contact law decides whether anything moves, so yield strength, bonds and ice resist it, and matter that holds by friction neither sinks in nor lets it through. This is not a sort: nothing changes places. In a test the slot of water holds a brine heavier than mud: bumps of 5.8 mm in the mud settle to 0.7 mm in 10 s. The old rule left them as they were.

**What still cannot happen:** two layers trading places. Mud thrown onto lava still ends up under it. That needs an order that belongs to the place, not to the material.

Densities, melting points and solubilities stay as data. Those are facts about substances.

## Others who simulate matter

| Work | What it does | What it means here |
|---|---|---|
| [Noita](https://80.lv/articles/noita-a-game-based-on-falling-sand-simulation/) | Pixels in 64×64 chunks; only changed areas are updated | The same idea as sleeping tiles, with rules in place of forces |
| [Alembic](https://store.steampowered.com/app/4933990/Alembic) | Reactions from element properties, no recipes | Supports keeping composition apart from phase |
| [MOLTYN](https://store.steampowered.com/app/4992430) | Pixels that melt, flood and collapse; planned for 2027 | Similar aim in 2D |
| [Stars Reach](https://www.raphkoster.com/?p=46235) | Cellular automata at the scale of a world | Breadth over exact physics |
| [Su and others, 2023](https://par.nsf.gov/servlets/purl/10493926) | Sand and water height fields in real time | Still the closest published work |

I could not confirm the claims about Meridian's "Cairn" and "Torsant". The [public repository](https://github.com/LeftofZen/Meridian) I found by that name uses the Jolt physics library. Roblox's "Matter" is a way to organise game objects and has nothing to do with this. The other projects you listed were not looked up. All papers and pages here were read as search summaries only, and store claims are the sellers' own.

## Next, in this order

1. **Order that belongs to the place** in the column engine, with porosity by number. It replaces the first two open rows of the table above.
2. **A point method that never adds energy** and loses little: limit what each point keeps so that every step pays for itself. Compare with CPDI on the same simple motions.
3. **A two-way border.** Today it is held still. It takes up force but does not yet move.
4. **An error estimate** for where to resolve that holds on any cell size.
5. **A finer reference,** until two cell sizes agree to a few percent.
6. **Pressure** across connected filled regions in two and three directions.
7. Only then a GPU prototype, with its cost measured.

Not studied yet: fracture of whole solids, remapping onto moving grids, sampling that adapts inside a piece, and models for what lies below the grid.

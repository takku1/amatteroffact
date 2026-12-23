# 09 The same matter in different forms

This is an engine for matter. Columns, intervals, cells, points and rigid bodies are ways to **write matter down**. None of them is what matter is. A material point is a finite amount of matter with a history. It is neither an atom nor a block.

**First result:** in a small 3D test, a bank of soil went from intervals to material points, collapsed, settled, and went back to intervals. Every unit of each species was kept. The final shape was as close to a fully resolved run as that run is to itself on another grid. **Energy is not solved yet.**

Measured on 23 December 2026, on the processor. It is a prototype, outside the engine. Nothing here has been timed on the GPU.

## The experiment

A bank of soil 1 m high and 3.2 m long, with cohesion, starts as intervals. A load of 20 kPa near its edge exceeds its strength. The part that fails becomes points (APIC transfers, MLS-MPM forces, Drucker–Prager yield with bonds that break). When it lies still and would stand by its own strength, it becomes intervals again.

| After 2 s, 0.1 m cells | Soil in the wrong place | Mean height error | Work done |
|---|---|---|---|
| Fully resolved | – | – | 95 M point-steps |
| Refine on strength alone | 0.263 m³ | 77 mm | 23% |
| **Also refine where yielding touches the border** | **0.013 m³** | **4 mm** | 29% |
| The same, and back to intervals at rest | 0.018 m³ | 5 mm | 26% |

About 0.36 m³ fell in all. Species were off by 0 in every run.

**How good is the reference?** Not good enough to judge more finely:

| Change to the reference | Moves its own result by |
|---|---|
| Cells of 0.067 m instead of 0.1 | 0.049 m³ |
| A quarter of the time step | about 0.06 m³ |

At 0.067 m cells the adaptive run differed from its reference by 0.053 m³, more than at 0.1 m. Refining earlier, or never going back to intervals, did not change that. So the gap has **not** been shown to shrink with finer cells.

### The indicator that worked

The strength estimate decides where failure **starts**. It is blind to where failure **spreads**. The cheap fix is to watch the mean plastic strain of each resolved tile, and resolve its neighbours when it grows. Between 0.05% and 0.8% growth per 10 ms the result hardly changes. At 3% it fails (0.17 m³).

Neither test looks at the camera or at distance from a player.

### What a change of form keeps and loses

A clod in flight, spinning, with random motion inside, turned into intervals and back:

| Quantity | Points to intervals | And back to points |
|---|---|---|
| Species, whole units | Exact | Exact |
| Momentum, spin, damage, volume | Kept to 11 digits | Kept to 11 digits |
| Kinetic energy | 96% stays resolved; the rest is kept as a number | **2.6% too much** |
| Height energy | 1.4% changes, and is booked | Kept |
| Stress | Lost; guessed again from the weight above | – |
| Shape inside a cell | Lost | – |

After 100 changes in a row, nothing had drifted further.

- **Mass, momentum and spin can all be exact while energy is wrong.** In my first version, going back to points raised the kinetic energy from 236 to 639 J. Thin pieces have little inertia, so the same spin needs far more speed. Letting each point carry part of the spin in its own affine motion fixed most of it.
- **The remaining 2.6% breaks the second law locally.** The rule must be: a piece that cannot pay for the change does not change.
- **Stress matters.** Starting the resolved run without its resting stress moved 0.10 m³ of soil.

### Energy does not close

In the resolved run, plastic work came to 8% **more** than the energy given up, and 17% more with finer cells. With a quarter of the time step the sign turned: 35% then went into numerical losses. The method as written therefore does not account for energy. Booking the difference as heat would hide this, not solve it.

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
| MLS-MPM with APIC | Collapse, flow and mixing of soil, snow, mud | Small time steps, pressure, energy |
| Finite elements | Bending and cracking of whole solids | Very large deformation |
| Discrete elements | Few large blocks and grains | Cost in bulk |
| Rigid bodies | Coherent things | Anything that deforms |

- **Finite elements to points** is an established change of form, triggered by distortion ([AFEMP](https://par.nsf.gov/servlets/purl/10397369), [column collapse](https://arxiv.org/pdf/2206.07169)). It is the natural route for things that bend first and break later.
- **Digital Molecular Matter** used finite elements with fracture in real time for *The Force Unleashed* ([overview](https://en.wikipedia.org/wiki/Digital_Molecular_Matter)). It fits wood, metal and rock slabs, not loose ground.
- **Grains and continuum together:** one hybrid used 88% fewer grains and ran 6.8 times faster than grains alone ([Hybrid Grains](https://history.siggraph.org/?p=198063)).
- **Merging two points into one** cannot keep both momentum and energy ([Teunissen and Ebert](https://homepages.cwi.nl/~ebert/JCPJannis2014.pdf)). Groups can. That is why unresolved energy needs a place of its own.
- **Remapping with energy:** multi-material methods exist that keep total energy exact and internal energy positive ([Kenamond and others](https://www.osti.gov/biblio/1771097)). They are the model for fixing the 2.6%.

**Likely cost.** Published kernels take about 1 ns per point and step ([CK-MPM](https://arxiv.org/pdf/2412.10399): 3.7 ms for 4 million). At 0.1 m cells this soil needs about 14 small steps per frame step. By that estimate 50,000 points cost 0.7 ms, a third of the 2 ms budget, before any fixed cost. So points are for places that need them.

## The matter contract

What any form must be able to hand over:

| Part | Holds | Kept how |
|---|---|---|
| Composition | Species in whole units | Exact |
| Motion | Momentum, spin about its middle, unresolved kinetic energy | To rounding; never negative energy |
| Heat | Heat units; phases follow from heat and composition | Exact |
| Place | Where it is, its volume and gaps | Volume kept; what the new form cannot show is reported |
| Structure | Porosity, bonds, damage, cement | Weighted by mass; not mixed if too different |
| Deformation | Elastic strain, plastic strain | Kept, or replaced by a stated guess |
| Outside | What the ground or a neighbour took over | Booked |

Seven things stay apart: state, form, material laws, solvers, exchanges between forms, error estimates, and GPU storage. A material's name may point to its composition and laws. It may never decide order, place or behaviour.

**Choosing a form** means finding the cheapest one that is allowed. Not allowed is any form that breaks conservation, creates energy, cannot show the shape (a gap, an overhang), or whose indicator says it is outside its validity.

## Named materials in today's engine

| Where | Depends on names | General mechanism | Status |
|---|---|---|---|
| Order of layers | Six fixed slots | Height, then weight and strength | Next |
| `sunk` | Lava on mud | Any dense liquid on a lighter one | Next |
| `next_up` | Snow and water swap | What floats goes on top | Next |
| `k < MUD` | Rubble and sand are porous | Porosity of the material | Easy |
| `warm`, snow and lava | Melting, freezing | One heat curve per species; water ice and snow are the same species | Larger change |
| `warm`, minerals | Dissolved rock, cement | Solubility per species; already general in form | Later |
| Water picking up sand | Water and sand | Any flow over any loose grains | Easy |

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

1. **Slots without names** in the column engine: order from weight and strength. This removes the first three rows of the table above.
2. **Close the energy account** of the point method on small cases, before any of it goes near the engine.
3. **A converged reference,** so that the error of changing form can be told apart from the reference's own.
4. **Two-way border.** Intervals next to points are held still. They take up force but do not yet move with it.
5. Only then a GPU prototype, with its cost measured.

Not studied yet: fracture of whole solids, conservative remapping with bounds on energy, multigrid pressure in two or three directions, moving grids that follow the matter, and models for what lies below the grid.

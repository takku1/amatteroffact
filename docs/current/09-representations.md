# 09 The same matter in different forms

This is an engine for matter. Columns, intervals, cells, points and rigid bodies are ways to **write matter down**. None of them is what matter is. A material point is a finite amount of matter with a history. It is neither an atom nor a block.

**Where it stands.** In a small 3D test, soil goes from intervals to material points, collapses, settles, and goes back. Every unit of mass is kept, changing form adds no energy, and every joule is accounted for. That the account closes does not make the method right: it only shows where it is wrong.

- **Solved:** spinning bodies no longer behave differently when they travel.
- **Explained:** the adaptive run drifted from the resolved one for two separate reasons, a border held still and yielding that starts too late.
- **Sobering:** plain coarser cells everywhere still beat the adaptive run at the same cost.

Measured on 23 December 2026, on the processor, outside the engine. Code, commands and output: [`research/`](../../research/README.md).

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

Two ways to move speeds between points and grid: **plain APIC**, and **turned**: each point also keeps the part of its motion that the grid cannot show. That part fades at 5 per second and turns with the matter around it.

| Test, 0.1 m cells | Plain APIC | Turned |
|---|---|---|
| Translation, 1 s | Exact | Exact |
| Free fall, 0.5 s | 2 mm off in 1.23 m | The same |
| Rotation, 6 per second for 1 s: energy | −7.9% | −4.7% |
| Spin in it | Exact | 0.009% off |
| Elastic ringing, 0.5 s: energy | −12% | −2.5% |
| Column at rest: worst stress error | 3.9% of the base | 4.4% |
| Loose collapse: share lost in transfers | 19% | 5% |

### Why spinning bodies gained energy

The same body, spinning the same way, at three travel speeds:

| Transfer | At rest | 2 m/s | 2.5 m/s, slanted | Verdict |
|---|---|---|---|---|
| Plain APIC | −7.9% | −7.9% | −7.9% | Sound, lossy |
| Keeps differences, spin repaid at each point | +2.7% | +8.9% | **+16.5%** | Wrong: depends on travel |
| Points move by their own velocity | −35.7% | −35.8% | −35.7% | Body swells by 19% |
| Kept gradient carried with the flow | −4.7% | −4.7% | −4.7% | Blows up in a fast collapse |
| **Kept gradient turned** | −4.7% | −4.7% | −4.7% | **In use** |
| Turned, with an energy limiter | −11.5% | −11.4% | −11.4% | Loses 3% of the spin and still gains in some steps |

- **The cause was my own repair of spin.** It multiplied by the absolute velocity. Summed over the body that part cancels, but point by point it was noise, and noise is energy.
- **Why a repair was needed at all:** a point moves with the grid, but the part it keeps did not turn with it. Turning it removes the cause, and uses only differences of velocity, which do not know about travel.
- **Moving points by their own velocity** also keeps spin without repair. But their strain no longer describes where they are. The authors of [ASFLIP](https://qig.github.io/asflip.pdf) report that matter passes through itself that way.
- **Shifting the body against the grid or spinning it about another axis** changes the energy by 0.01% at most.
- **Still open:** single steps can gain up to 0.02 J, because turning changes how the kept part overlaps the rest. Without fading that adds up to +5.7%. So the fading is needed, and it is a chosen number.

### Is the reference converged?

A loaded bank, 1 m high. About 0.2 m³ falls.

| Change | Plain APIC | Turned |
|---|---|---|
| A quarter of the time step, 0.1 m cells | 0.016 m³ | 0.007 m³ |
| Half the time step, 0.067 m cells | – | 0.002 m³ |
| 0.1 m cells against 0.05 | – | 0.038 m³ |
| 0.067 m cells against 0.05 | – | 0.016 m³ |
| Share of energy lost in transfers | 30 to 39% | 7 to 11% |

**In time, yes. In space, not yet:** the difference shrinks steadily, but the finest pair still differs by 8% of what fell. The figures for the time step were taken before the kept part was turned, which hardly changes a collapse.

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

## Why the adaptive run drifts

Earlier I put this down to the border alone. A controlled test says there are two causes. Points stay points throughout, so changing form plays no part.

| Outside the resolved region | 0.1 m cells | 0.067 m | 0.05 m |
|---|---|---|---|
| Held still | 0.020 m³ | 0.048 | 0.057 |
| One tile moves elastically, then held | 0.022 | 0.022 | 0.025 |
| All moves elastically | 0.023 | 0.021 | 0.022 |
| **All moves, and yields 4 times earlier** | **0.007** | **0.005** | **0.005** |

About 0.2 m³ falls. The numbers are soil in the wrong place against a fully resolved run on the same cells.

- **The border held still makes the error grow on finer cells.** One moving tile is enough to stop that.
- **Yielding that starts too late leaves about 0.02 m³,** whatever the cells. Elastic surroundings are not enough: they have to be able to fail.
- **Neither cure is free.** One moving tile takes the work from about 35% to 47% of the full run. In the last two rows everything is worked out, so they explain the error but save nothing.
- Under 0.2% of what fell flew off the end of the floor and was taken out.

**What any adaptive scheme has to beat** is the same law on coarser cells everywhere:

| Cells everywhere | Off the 0.05 m run | Work |
|---|---|---|
| 0.2 m | 0.057 m³ | 0.4% |
| 0.133 m | 0.044 m³ | 2% |
| 0.1 m | 0.038 m³ | 6% |
| 0.067 m | 0.016 m³ | 32% |
| *Adaptive at 0.05 m, held border* | *0.034 to 0.057 m³* | *30 to 34%* |

At the same cost, coarser cells everywhere are two to three times as good. **Resolving some places and freezing the rest does not pay.** This bank is small and most of it fails, so a wide world may differ. That has not been shown. The first adaptive figure is with changes of form and the older transfer, the second from the table above.

## The same law at every size

The idea: matter as pieces made of pieces, like a fractal, with no size that is special. The two tests above ask for just that. Surroundings must move **and** be able to fail, only more coarsely.

**What makes it possible:** a piece holds only sums, so a piece of pieces is again a piece. Merging 16,000 pieces level by level up to one gives the same sums as merging them at once, to 11 digits, with every unit kept.

**What each size cannot show,** in the bank at its fastest:

| Piece size | Pieces | Motion not shown | Springs not shown |
|---|---|---|---|
| 0.05 m | 15,974 | 4% | 14% |
| 0.1 m | 2,086 | 7% | 17% |
| 0.2 m | 282 | 11% | 19% |
| 0.4 m | 48 | 16% | 22% |
| 0.8 m | 12 | 26% | 31% |

This share is never negative, needs no reference run, and means the same at every size. That makes it a candidate for deciding where to look closer, in place of a fixed limit on yielding. **Not tested in that role yet.**

The sailing autopilot of an earlier project works in the same way, and its rules carry over:

| Autopilot | Matter |
|---|---|
| A coarse chart guides and never rules | Large pieces always follow the full law, but where the detail matters the small ones decide |
| Soundings only where the course goes | Split only where a piece cannot show enough |
| The finished course is checked against the world itself | A split piece reports back; if its parent was wrong, the neighbours split too |
| A new course must be 5% better | Merging needs a margin, so nothing flickers |

**Where the likeness ends:** matter is not a true fractal. Cracks, grains and thin layers have sizes of their own, and an average cannot stand for them. There a piece must not merge ([contract](#the-matter-contract)).

## Pressure in filled passages

The earlier prototype pushed water into the rock. Now the water level and the storage under each roof are solved together (after Casulli and Stelling, from memory), and whole units are moved after.

| Case | Mass | Water above the roof | Rounds per step |
|---|---|---|---|
| Open passage | Off by 0 | None | 2 |
| Passage 0.1 m high, full | Off by 0 | None | 3 |
| Dip that stays full, like a U-tube | Off by 0; levels within 7 mm after 120 s | None | – |

This is a line of cells for one incompressible liquid. A network in two directions needs an iterative solver, whose cost is unknown. Trapped air is not included. Water in pores already has its own law (Darcy) in the engine.

## Which tree, if any?

**The engine has no quadtree.** It has a flat table of tiles, 16 × 16 columns each, with pages for what is in them ([08](08-storage.md)). Every column is equally wide. Gaia has a quadtree, for drawing the land.

**A tree only says where cells are fine.** It does not mend a form that lacks a stress, and plain coarser cells have already beaten one adaptive run (above). It pays only where fineness is needed in few places, such as the edge of a load. Cells needed there, all by the same rule: as fine as the distance to the edge asks, 12.5 mm at best, 0.2 m at most, 6.4 × 6.4 × 3.2 m of ground.

| Division | Cells | With a rim of neighbours read |
|---|---|---|
| Even cells | 67,000,000 | – |
| Quadtree sideways, full depth | 4,900,000 | – |
| Uneven lines right through | 172,000 | – |
| Octree, single cells | 117,000 | 3,100,000 |
| Octree, blocks of 2³ | 124,000 | 990,000 |
| **Octree, blocks of 4³** | **124,000** | **420,000** |
| Octree, blocks of 8³ | 432,000 | 840,000 |

- **A quadtree is the wrong shape here:** it divides the whole depth where only the top is needed, 40 times too much.
- **Best candidate, a combination:** the flat tiles stay for the land; a region that needs volume gets a shallow octree of small blocks, found through a table and not by walking down a tree. Blocks of 4³ cost 6% more cells than single ones and far fewer reads.
- **Others use blocks as well:** [GAMER-2](https://arxiv.org/pdf/1712.07070) has 8³ under an octree on GPUs. Its [first paper](https://arxiv.org/pdf/0907.3390) names 4³ and 8³ as usual and warns of the cost of single cells. A straight comparison on one GPU was not found.
- **Not for this:** k-d trees and trees of boxes find things and rays; they do not divide a field that changes each step. **Triangles divided in two** need no patches where sizes meet and stay a candidate.
- **These are counts, not times,** and one shape of load. Nothing is built. First the volume must be right, then its cells can be saved.

Run: `py -3 count.py` in `research/tree`, 1 s.

### Tensors, wavelets, graphs and neural networks

Asked: would a tree of compressed tensors, perhaps with a neural network, do better? **One part is worth having now: wavelets, as a sign of where to be finer. The rest is put off, not ruled out:** one field and summaries of papers cannot do that.

Tested on our own field, mud at failure under a strip, 128 × 64 cells. Share of the numbers needed for a mean error of 5%:

| | Coarser even cells | Tree, blocks of 4 | **Wavelets** | Low rank (tensor compression) |
|---|---|---|---|---|
| Pressure | 100% | 9% | **5%** | 9% |
| Upright less sideways stress | 25% | 10% | **7%** | 9% |
| Shear | 100% | 13% | **12%** | 14% |
| **Lasting strain (history)** | 100% | 27% | **17%** | **61%** |

| Idea | Verdict |
|---|---|
| Stress as a tensor in each cell | **Have it.** The volume form does this. It needs no new structure |
| Low rank, tensor trains | **Put off.** As storage it fails on history, the thing that must not be lost. In flows the rank [grows as they get complex](https://arxiv.org/pdf/2305.10784). Every new shear band would touch every number. For smooth fields or a costly solve it may still serve |
| Coarse field plus detail (wavelets) | **Accepted as a sign, to be tried.** Detail that is too great asks for finer blocks. A small mean error is no proof: one thin crack can decide for a wide place, so it is to be scored like the signs in [17](17-when-a-form-suffices.md). On processors it beat plain refinement [at the same accuracy](https://www.osti.gov/biblio/969012-adaptive-multiresolution-adaptive-mesh-refinement-case-study-euler-equations); in another study it saved [20 to 40% of the cells](https://eprints.soton.ac.uk/389850/1/M102604r1.pdf). For shallow water it [runs on GPUs](https://arxiv.org/pdf/2206.05761) |
| Same, as storage | Not now. A third to a half fewer numbers than blocks, but scattered ones; laws need them unpacked |
| Matter as a graph of regions that exchange | **Have it in effect:** cells that give and take across faces. As free lists of links it would lose the even blocks a GPU likes |
| Neural network for the laws or the solve | **Put off until a measured bottleneck calls for it.** Of 76 papers that claim to beat usual methods for flows, [79% compared with weak ones](https://arxiv.org/html/2407.07218v1). Exact accounts need not break: it could guess what crosses a face, and the engine gives and takes the same amount |
| Neural network to guess where to refine | Only if the cheap proofs of [17](17-when-a-form-suffices.md) prove too dear. They settle 71% of states already, for certain |

- The strip lies along the grid, which flatters low rank.
- One field, two dimensions, numbers and not times. The papers were read in summary only.

Run: `py -3 squeeze.py` in `research/tree`, 45 s.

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

- **Points with a volume.** In [CPDI](https://my.mech.utah.edu/~brannon/pubs/7-2011-SadeghiradBrannonBurghardt-NME.pdf) each point's domain deforms as a parallelogram. Its authors show better accuracy than GIMP once domains shear, and no false tearing in a long stretch, in two dimensions and for elastic matter. **Not tried here.**
- **Richer motion per point.** [PolyPIC](https://math.ucdavis.edu/~jteran/papers/FGGJT17.pdf) gives each point more than a straight-line motion, so less is lost and nothing has to be kept aside. It could replace the turned part and its fading. **Not tried here.**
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

**What still cannot happen:** two layers trading places. Mud thrown onto lava still ends up under it. That needs an order that belongs to the place.

**A first try** ([`order.py`](../../research/intervals/order.py)) keeps layers as they came to lie. Matter enters the next column at the height at which it left. Nothing is sorted.

| Test | Result |
|---|---|
| Mud on lava | Stays on top |
| Lava on weak and on strong mud | Presses weak mud aside; strong mud holds it |
| Sand, mud, sand, mud | All four stay |
| Other names for the same materials | The same units |
| Mass | Off by 0 |
| Mirror image of a random heap | **Not the same** |
| Energy, lava on weak mud | **Rises by up to 0.9% in a step** |
| Random heap | **Splinters into 812 layers** |

So the rule is right for simple cases, but **not fit for the engine**. It needs a sound way to join thin layers and to choose between two seams.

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

1. **Order that belongs to the place:** cure the splintering, the energy rise and the mirror fault in the prototype, then bring it into the column engine together with porosity by number.
2. **Two cell sizes that move together,** both with the full law. It has to beat coarser cells everywhere at the same cost, or it is not worth having.
3. **Splitting by what a piece cannot show,** against the fixed limit on yielding.
4. **Other transfers and steps** on the same simple motions: PolyPIC, CPDI, implicit and energy-keeping steps.
5. **A finer reference,** until two cell sizes agree to a few percent.
6. **Pressure** across connected filled regions in two and three directions.
7. Only then a GPU prototype, with its cost measured.

Not studied yet: fracture of whole solids, remapping onto moving grids, sampling that adapts inside a piece, and models for what lies below the grid.

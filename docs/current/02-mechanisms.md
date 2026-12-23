# 02 Every mechanism: built, next, or not worth it

For each: the law, where it holds, what must be remembered, and how to prove it. "Budget" is the 2 ms for physics.

## Built

| Mechanism | Law | Holds when | State | Proof |
|---|---|---|---|---|
| Friction and cohesion | Mohr–Coulomb | Slow to moderate flow | Bonds, water | Slope and slab limits |
| Ductile flow | Bingham yield stress plus viscosity | Thin, wide flows | Heat, for lava | Lava speed on a slope |
| Brittle or ductile failure | Bonds lost with slip | Sliding, not splitting | Bonds | Slab at 2 s: 4.4 against 0.23 m/s |
| Tall cuts | Culmann | Near-vertical faces | None | Height on three grids |
| Uneven load on grains | Rankine side pressures | Dry or soaked grains | None | Heap of lava on sand |
| Pore water, buoyancy | Weight and lift by how full the gaps are | Water table inside the layer | Soak | Soaked slope at half the angle |
| Seepage | Darcy | Slow flow | Soak | Dupuit's curve |
| Seepage through cemented ground | Kozeny–Carman | Clean grains | Cement | **Not tested yet** |
| Damp strength | Peaks when damp, zero when full | Sand | Soak | Damp sand stands |
| Melting, freezing, boiling | Heat book with latent heat | Even temperature in a layer | Heat | Ice half frozen on time |
| Drying | Sunlight ÷ latent heat | Sun-limited drying | None | 0.3% off |
| Dissolving, crystallising | First-order approach to a limit | Well-mixed water | Dissolved rock | Curve and full return |
| Cementing | Strength rises with cement | See below | Cement, bonds | Bank at Culmann's height |
| Healing | First-order at rest | Mud, snow | Bonds | 0.633 against 0.632 |
| Bearing a load | None of its own: weight on the columns, then all the laws above | Thing at least a cell wide | None | Archimedes; eight grounds ([06](06-solid-things.md)) |
| Chipping | Volume = energy ÷ strength | Rigid tool | None | 1.14 and 38.82 cm³ against 1.16 and 38.83 |
| Erosion and settling | Wear above a threshold | Sand in open water | Silt | Books only; **no experiment yet** |

### Is the cement strength realistic?

It is inside the measured range, but that range is wide.

| Cement by weight | Engine, crushing strength | Published |
|---|---|---|
| 0.9% | 0.24 MPa | 1.7 MPa (cement only where grains touch) |
| 1.2% | 0.31 MPa | 0.14 MPa (ordinary) |
| 3% | 0.79 MPa | About 0.5 MPa needs 3% or more in most earlier studies |

Source: [Almajed and others, 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6362242). Where cement forms matters more than how much. The engine tracks only how much.

## Next, in order

| Mechanism | Law | Needs | Proof | Why |
|---|---|---|---|---|
| **1. Ground temperature** | Heat conduction, one value per column | 1 number | Known depth of a frost front | Unlocks the next two |
| **2. Frost and heat cracking** | Damage while −8 to −3 °C and wet; thermal stress for quenched rock | Damage in rock | Published sandstone frost tests | Makes rubble and scree without scripts |
| **3. Snow and mud packing** | Density set by the largest past load | 1 number each | Snow density with depth | Footprints, firm paths. **Matters more now that things stand on it** |
| **4. Fatigue and creep of rock** | Damage grows with load ÷ strength | Same damage number | Time to failure under constant load | Cliffs that fail late |
| **5. Grain settling by size** | Settling speed by size | A second grain size | Layered deposits in a tank | Graded beds |

The frost window varies by rock, and [one study](https://tc.copernicus.org/preprints/tc-2023-120/tc-2023-120.pdf) warns against a single fixed range. I have read only summaries of that work so far.

## Not worth it at this scale

| Mechanism | Why |
|---|---|
| **Sand compacting under its own depth** | A measured sandstone trend ([Alaska](https://file.scirp.org/Html/6810.html)) shrinks the gaps by 0.3% at 10 m and 1.4% at 50 m. Nobody would see it. Snow and mud are different, so they are on the list above |
| **Pressure changing the melting point** | About 0.007 °C under 10 m of ice (0.074 °C per MPa, a textbook value). Matters for kilometres, not metres |
| **Bending and bouncing of ground** | Sound-speed waves need tiny steps. Rigid blocks can handle bounce |
| **Surface tension of open water** | Matters below a few millimetres; cells are 10 to 25 cm |
| **Diffusion of dissolved rock** | Centimetres in weeks. Flowing water carries it far faster |
| **General chemistry, rust** | Each reaction needs its own state. Add one only when a game need names it |
| **Electric and magnetic effects** | No effect on terrain |

These last reasons are estimates from textbook sizes, not tests.

## Capillary rise: a maybe

Water climbs centimetres to a metre in fine ground. The effect could matter for damp banks and salt crusts. It needs a rate that depends on how full the gaps are. Do it after ground temperature.

## Composition and structure

A second review proposed describing matter by what it is made of and how it is arranged, instead of by name. **The engine partly does this.** Rock, rubble, sand and cemented sand share one mineral and turn into each other with nothing lost. They differ in structure: how broken, how full of water, how cemented, how bonded. Strength is worked out from that each time and never stored.

| Proposal | Answer |
|---|---|
| Structure decides behaviour | Yes, and already the rule here. The next number to add is packing (density) for snow and mud |
| Replace the six layers with free mixtures | Not now. It would cost memory everywhere and need a new transport method |
| Simulate atoms | No. Use published measurements of the bulk material |
| Stiff for a moment, flowing over time (Maxwell) | Useful for ice and rock creep over years. Nothing in a game second needs it |
| Phase fields (energy decides melting and crystals) | Too fine: they need cells thinner than a crystal front |
| Tables or networks fitted to simulations | Only where a measured law is missing. None is at present |

These are judgements from general knowledge and summaries, not tests.

## Rules for adding one

1. It moves whole units that weigh the same on both sides.
2. If it changes strength, it goes in `strength()`. Waking then works by itself.
3. It comes with an exact answer or a published experiment.
4. It is timed. The busy case must stay under 2 ms.
5. No feature generators. Caves, dunes or strata must come out of the rules, or not appear.

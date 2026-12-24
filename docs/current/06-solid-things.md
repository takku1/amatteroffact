# 06 Standing, sinking, floating, chipping

A solid thing, such as a foot, a crate or a pick, is **weight on top of the columns under it**. That is the whole rule. The engine never asks what kind of surface it is on.

Matter that cannot hold the weight is squeezed out from under it. Water leaves until the thing floats. Rock, ice and dry sand hold until their own strength gives way. All of this comes from the laws that already move the ground.

Measured on 23 December 2026. Code: `press()` in `src/matter/src/matter.wgsl`, `Thing` in `lib.rs`. Tests: `tests/things.rs`.

## The same 120 kg on eight grounds

A box 0.3 m wide, on half a metre of each (lava 0.8 m):

| Ground | Sinks | What decides it |
|---|---|---|
| Rock, ice, dry sand, rubble | 0 | They can bear it |
| Soaked sand | 0.36 m | Water takes the grip from the grains |
| Mud | 0.49 m | Too weak, so it nearly floats |
| Loose snow | 0.48 m | Too weak and too light |
| Lava | 0.49 m | Floats; exact depth 0.494 m |

**The same spot changes its mind.** Ice that carried the box lets it through once it melts. Damp sand lets it in once it is soaked. Both grounds were asleep, and nothing told them to check.

## Proof

| Test | Result | Exact |
|---|---|---|
| Afloat in water, 100, 250, 500 kg | 0.0992, 0.2476, 0.4905 m deep | 0.0994, 0.2485, 0.4969 |
| Sliding down a 0.3 slope, grip 0.2, after 0.5 s | 0.4496 m/s | 0.4500 |
| The same with grip 0.4 | Stays | Stays |
| Push on a thing on floating snow: momentum of thing plus matter | 7.526 and 3.006 kg m/s | 7.5 and 3.0 |
| 100 J blow on hard rock | 1.14 cm³ chipped | 1.16 |
| 100 J blow on soft rock | 38.82 cm³ | 38.83 |
| The same pick set down gently | Nothing | Nothing |
| Print in damp sand, a minute after lifting | 39.8 cm, from 40.2 pressed | – |
| Print in water | Gone | Gone |
| Left alone on lava, mud, snow | Comes to rest | – |
| Mass and heat, every ground | Off by 0 | 0 |

"Exact" for the chips means energy ÷ the engine's crushing strength. It is not a rock experiment.

## How it works

1. Each column under the thing gets its share of the weight. It is stored in spare bits, so columns take no extra memory.
2. The weight enters the motion law as pressure on the top layer.
3. A spring finds the load the ground can bear. Its stiffness is a numerical means only, and its sag is taken out of the reported height.
4. The thing is stiff and level, so on ground that keeps a shape it rests on the high points.
5. Sideways it uses the same stick-or-slip law as the layers, and pushes the matter as hard as the matter pushes it.
6. Rock breaks where pressure passes its strength, or where a blow brings enough energy. Two parts of rock become three of rubble.

**In the API:** `World::place` puts things in the world, `push` sets the force on one, `things` reads them back.

**Cost:** 0.07 to 0.10 ms for 64 things. The matter they stir up costs more: 64 of them wading woke enough water to bring a sleeping 1 km² from 0.2 to 1.2 ms.

## Known faults

Found by the [atlas of experiments](experiments/README.md), none fixed yet:

- **Things get thrown** when the ground under them gives way: off loose snow (59), sand past its limit (46, 58) and thawing ice (09).
- **Walls that are not walls:** mended for loose ground and rock slopes ([23](23-a-body-in-matter.md)). A rock ledge of 0.6 of a cell still stops a thing.
- **Runs do not always repeat** once things press on moving ground (05, 08, 09, 13, 47, 61). With stronger barriers in `press`, two of three scenes repeated six times out of six and the third did not, so a race there is likely part of it, not all.

## Not built yet

- **Things do not turn or tilt,** and do not feel each other.
- **Loose ground cannot cover a thing.** Water, mud and lava can, if it has a height (`tall`): it floats, dives and gets stuck ([23](23-a-body-in-matter.md)).
- **Walking and swimming** need a controller that sets `stride`, the speed that feet or strokes try to go at. The grip it gets is here.
- **Digging** works as pressing, pushing and chipping. Lifting a spadeful out still means an edit list.
- **Suction** when pulling a foot out of mud is missing. For quicksand it is large: about 10,000 N at 1 cm/s ([Khaldoun and others, 2005](https://www.nature.com/doifinder/10.1038/437635a), read in summary).
- **Snow is pushed aside, not packed down,** and dry pits close too far. Prints in both are too weak.
- **A foot narrower than a cell** spreads its weight over the whole cell, so soft ground bears it too well. Use cells of 10 cm or less near feet.
- **Bearing strength** has not been compared with field tests.
- **At most** 256 things, each up to 13 cells wide.

## Is it new?

Parts are not. Sumner and others (1999) made footprints in columns of sand, mud and snow, and [Soft Walks](https://arxiv.org/pdf/2104.10898) does it in real time with a walking character. From summaries (the first through the second's pages), both set the response per ground type.

What I did not find is one rule that gives standing, sinking, floating and chipping from the matter's state, with exact mass. I searched briefly, so treat that as a lead, not a claim.

# 22 Water one can swim in

24 December 2026. The goal for water, what was found, and what to build next.

**Where things are.** The change to the engine is on the branch `stacks-second-form` (folder `Z:/gamematerialtest-stacks`), not on `main`. It was not tried in `play3d` yet. The files in `src/matter` here are untouched.

## Goal

Water in MatterBaby should look and feel at least as good as the water in Gaia's last worlds, and come from matter instead of from rules for water:

- One can wade in, float, dive, swim under the surface in any direction and come up again.
- A body floats, hangs or sinks by its weight and the room it takes. There is no swimming mode in the physics.
- What moves through water moves the water, and the water moves it.
- Waves, wakes, splashes and breakers follow from the motion.
- It looks like water from above and from below.
- Water wears land away, carries what it wears off and lays it down.

## How Gaia does it now

- The body is 1.7 m high with a density of 1020 kg/m3. The water it displaces carries its share of the weight.
- Past a certain depth a rule takes over: chosen swimming speeds (1.3 and 2.4 m/s), a chosen float height, drift with the current. This feels good, but it is a mode.
- Swimming does not move the water.
- The look: reflection by Fresnel's law, refraction, light absorbed along its path (0.33, 0.068 and 0.042 per metre in red, green and blue), light patterns on the bed, and a separate view from under the surface.

The feel and the look are worth keeping as the measure. The rules are not worth copying.

## Finding 1: bodies had no height

`Thing` had a weight and a footprint only, so it rested *on* water. `play3d` measured narrow crates floating at about 0.6 of the right depth. Broad flat boxes were already right (`floats_at_its_own_weight_of_water`). A second gap: with water on top, the sand or mud under the water did not bear the body; only the rock did.

**Tried:** `Thing::tall(height)`. A body with a height

- is pushed up by the weight of the water that would fill the room it takes, up to its full height;
- puts the same pressure on the water below it, so the water really moves aside;
- meets a resistance that grows with the square of its speed, up and down as well as sideways;
- is driven by the slope of the water round it;
- stands on whatever lies under the water.

A body without a height works as before.

Measured in `tests/immersed.rs`, on cells of 0.25 m, with a box 0.5 m square:

| Weight | Depth in the water | Exact |
|---|---|---|
| 50 kg | 0.199 m | 0.200 m |
| 100 kg | 0.408 m | 0.400 m |
| 200 kg | 0.804 m | 0.800 m |
| 300 kg | 1.259 m | 1.200 m |

- Let go under water, a light box rises and floats, one as heavy as water stays where it is, and a heavy one sinks and lies on the sand.
- A swimmer of 1.7 m is pushed under with 300 N, moves ahead under water with 200 N, and comes back up.
- Mass is the same to the last unit in every run.

**Not right yet**

- The body stays upright. It cannot lie flat to swim, tip or roll.
- Water has one speed from bed to surface, so a diver feels no difference between top and bottom.
- Water above a diver is not kept apart from water below. There is only one depth in each column.
- The heavy box dug 12 cm into the sand when it landed. Whether that is too much is not checked.
- Resistance uses assumed shape numbers (1.0 up and down, 0.5 along). They need a comparison with measurements.
- Only water works this way. Lava does not.

## Finding 2: what the water itself can and cannot do

Right already: a pool swings in 14.50 s against 14.45 s in theory (measured in `play3d`), and mass is exact.

Not possible with one height and one speed in each column:

- **Breaking waves, falls and splashes.** Water cannot overhang or leave the surface.
- **Short waves.** All waves run equally fast here. In nature long ones overtake short ones, which gives wakes and ripples their look.
- **Flow that differs with depth**, such as an undertow.
- **Water in rooms** under rock. The stacks (`research/stacks`) can do that, on the processor.

## Better ways, compared

| Way | Gives | Costs | Verdict |
|---|---|---|---|
| Columns with bodies that have a height | Floating, diving, wakes, floods | Almost nothing more | **Base. Tried, works** |
| Columns plus a second layer of short waves (Jeschke and Wojtan 2023) | Wakes and ripples that spread as in nature, on the same height field | More passes on the graphics card, not measured here | **Next for the look** |
| Drops thrown out where the surface breaks (Chentanez and Müller 2010) | Splashes, spray, falls | Drops must take their mass from the columns and give it back | **After that**, with exact mass |
| Several layers of water in each column | Undertow, currents that differ with depth | About as many times the work as layers | When diving needs it |
| Material points in a small space round the player (`research/immersed`) | One law for water, mud, sand and bodies in them | Much more work; at 0.1 m cells blocks float 25 to 40 % too deep | Keep as research |

The two papers are read in outline only. What they promise is not tested here.

## Order

1. Take `Thing::tall` over into `main` and give the walker of `play3d` a height of 1.7 m and a density near 1020 kg/m3. Push it where the camera looks while it is in water. Its present 80 kg on 0.4 m by 0.4 m would be a body of 500 kg/m3 at 1 m: a cork, not a swimmer.
2. Draw water from the columns on the card, without reading them back, with Gaia's optics from above and below.
3. Short waves as a second layer.
4. Drops where water breaks, with their mass on the books.
5. Water that wears and carries ground in the same step. The engine lifts and drops one kind of grains already.
6. A body that turns and lies flat.

## Done when

- Someone new to it can walk into the water, dive, look round, swim along the bed and come out without noticing a change of rules.
- Floating depth is within 5 % of exact, from 5 to 95 % under water.
- A body and the water it moves exchange the same momentum.
- Mass is exact, spray included.
- A step stays under 1 ms on 128 by 128 columns.

## Sources

- Jeschke and Wojtan 2023, [Generalizing Shallow Water Simulations with Dispersive Surface Waves](https://visualcomputing.ist.ac.at/publications/2023/GSWSDSW/).
- Chentanez and Müller 2010, [Real-time Simulation of Large Bodies of Water with Small Scale Details](https://matthias-research.github.io/pages/publications/hfFluid.pdf).
- [play3d findings](20-play3d-findings.md) for the swing of the pool and the crates.

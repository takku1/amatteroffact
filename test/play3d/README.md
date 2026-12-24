# play3d — walk a little character on live matter

Tiny 3D tech demo, Minecraft-flavoured but not voxel: a WASD-driven walker
moves over a live MatterBaby `World`. It sinks in mud, floats in water, and
gets hot near lava, all from the engine's own contact/support laws (`Thing`
+ `press()` in `src/matter`). The ground has visible depth: dug pits show
earthen walls, and the cutaway view exposes the rock and layer cake below.

## Run

From this folder:

```sh
cargo run --release
```

Headless engine check, no window (builds the world, shoves the crate,
prints where it ends up):

```sh
cargo run --release -- --smoke
```

Pictures without a window (lake from above, at the surface, under water), written to `screenshot/`:

```sh
cargo run --release -- --shots
```

## Controls

- `W A S D` — walk or swim (camera-relative): feet or strokes try to go 1.4 m/s, with `Shift` 4 m/s.
  What comes of it is up to the ground or the water
- `Space` — jump off what bears you, swim up in water; left `Ctrl` — swim down
- `F` — look through the walker's eyes, also under water
- Mouse drag — orbit camera, wheel = zoom (`←`/`→` orbit without a mouse)
- `E` — dig a scoop out of the top loose layer (real edit list, booked)
- `Q` — drop everything carried as loose sand
- `C` — print the column stack under the crate (rock + layer depths),
  plus a live field probe: the contact force the engine reports on the body
  (`bears`, N) against its weight, and the water velocity through the
  player's column. Read-only, never fed back into the forces.
- `V` — toggle the cutaway slice: a side view of the underground along the
  crate's row, rebuilt live from the engine's columns. Dig in this view to
  watch the pit and its strata.
- `R` — put the crate back at spawn
- `P` — pause time (rendering and camera keep going, matter freezes);
  `N` advances exactly one engine step while paused
- `G` — cycle gravity Earth → Mars → Moon → Jupiter, live via the engine's
  own runtime parameter path (shown in the title bar as `g9.81` etc.)
- `Esc` / close window — quit

The crate sinks in mud and snow, floats in water, and heats up in lava, all
from the engine's own contact laws. Mass taken by digging and mass dropped
stay booked in the ledger shown in the window title.

There are no water modes or sand modes. The walker is a body of 80 kg and 1.8 m, a little lighter than
the water it displaces, and wants the same strides everywhere; the material answers. A volumetric query over the live
columns (`src/bodyquery.rs`) measures what the body shares with matter —
submerged fraction, displaced volumes, buoyancy vs weight, contact area,
interpenetration, ground normal — and the title bar prints those numbers
(`sub 42%, b/w 1.02, sup 0.10 m²`) without ever feeding them back into the
forces. The walker's waterline tint and slope lean are drawn from the same
query. `C` prints the full per-column account.

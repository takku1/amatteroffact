# play3d — walk a body on live matter

Tiny 3D tech demo: a WASD-driven crate walks on a live MatterBaby `World`.
It sinks in mud, floats in water, and gets hot near lava, all from the
engine's own contact/support laws (`Thing` + `press()` in `src/matter`).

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

## Controls

- `W A S D` — push the crate (camera-relative)
- `Space` — hop (upward push)
- `Q` / `E` — orbit the camera
- `R` — put the crate back at spawn
- `Esc` / close window — quit

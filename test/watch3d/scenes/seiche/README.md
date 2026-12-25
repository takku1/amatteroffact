# seiche — lake slosh + floating crate

Engine asks: still 2 m lake, one end lifted 0.4 m at step 0, plus a 40 kg
crate (`Thing` with `tall`, no push, no stride). The wave and the float both
come from the engine's `press` contact — the crate file never touches forces.

Watch for: surface rocking end to end, crate bobbing without sinking, slow
decay as the motion law sleeps the tiles again.

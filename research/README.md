# Research

Experiments on writing matter down in other ways. **The engine in `src/matter` does not use anything here.** What the results mean is in [docs/current/09](../docs/current/09-representations.md).

**Rules.** An experiment stays while its result is quoted. Methods that failed stay as evidence. A method moves into the engine only when it is valid and measurably better, and then one version of it is kept.

## Run it

Everything runs on the processor, except `storage` and `steps`, which need a GPU. `steps` uses the engine as it is. Run from the folder named.

| Command | Folder | Shows | Must hold | Time |
|---|---|---|---|---|
| `cargo test --release` | `points` | The invariants below, on small cases | All pass | 2 s |
| `cargo run --release -- simple` | `points` | Translation, rotation, free fall, ringing, rest, collapse | Account closes | 1 min |
| `… frames` | `points` | One spinning body travelling, shifted, turned; six transfers | Same energy at any travel speed | 1 min |
| `… changes` | `points` | Points to pieces and back, 100 times | Momentum and spin kept, no energy added | 5 s |
| `… levels` | `points` | Pieces made of pieces, up to one for everything | Same sums as merging at once | 10 s |
| `… converge` | `points` | Time step and cell size | Differences shrink | 3 min |
| `… scales` | `points` | The full law on coarser cells everywhere | – | 3 min |
| `… border 0`, `1`, `2` | `points` | What the edge of the resolved region does, at 0.1, 0.067, 0.05 m | – | 15 s to 5 min |
| `… adaptive` | `points` | Changing form during a collapse | Units exact | 3 min |
| `cargo run --release --bin first -- one ref 8` | `points` | First version. **Its energy account is wrong**; kept as evidence | – | – |
| `py -3 order.py` | `intervals` | Layers in order of place, with repeats | Units exact; names do not matter | 1 min |
| `py -3 intervals.py` | `intervals` | Pieces with gaps: tunnels, splits, joins | Units exact | 25 s |
| `py -3 filled-passages.py` | `intervals` | Pressure in full passages, one line of cells | Units exact, nothing above the roof | 10 s |
| `cargo run --release` | `storage` | Five ways to store matter on a GPU | Same end state | 1 min |
| `cargo run --release --bin books -- 16 1 0.1 4` | `steps` | Energy that each GPU pass gives or takes, under a block | – | 1 min |
| `… --bin causes -- block 16 1 3`, or `wave 2 1 2` | `steps` | The same energy by cause: pressure, carrying, rubbing, contact, height | Pressure pays for height | 30 s |
| `… --bin cost` | `steps` | GPU time of a step with ever fewer tiles awake, and of one pressure sweep | – | 10 s |
| `cargo run --release --bin water` | `water` | Ways to step water: one step, by tile, implicit, against exact answers | Units exact, a lake at rest stays | 20 s |
| `… --bin flux` | `water` | The engine's way of moving water against flux solvers, on exact dams | Error shrinks with the cells | 20 s |
| `… --bin tiles` | `water` | Steps by tile in two directions: moving shore, corners, friction, grains | Units exact, a lake at rest stays | 50 s |
| `cargo run --release --bin dam` | `steps` | The engine itself against an exact dam, at five steps | Front at 5% of the depth within 1%, unless speeds are cut off | 15 s |
| `… --bin adapt` | `steps` | GPU time and error of one step sized for the whole world. Run it alone | – | 1 min |
| `cargo run --release --bin load` | `steps` | Does ground under a block come to rest, at three time steps | It should; at 1/120 s it does not | 1 min |
| `… --bin bear` | `steps` | The load at which the engine's ground gives way under a plate | It should not depend on the cell; it does | 1 min |
| `… --bin hold`, `… --bin pile` | `steps` | The load that ground bears without any body on it; how a loose bank comes to rest | Mud 4 × its strength, sand 110 kPa; slope at most the friction | 1 min |
| `cargo run --release` | `contact` | What a column must know. Parts: `bearing`, `body`, `grains`, `plane` (from above), `joined` (`-- joined`) | Exact load within 10% at 0.1 m (thin sand 20%); no overlap; never more energy than at the start | 1 min |
| `py -3 limit.py all` | `slip` | What ground can bear if columns are blocks, slices or volume. Needs SciPy | `edge` within about 1% of 205, 25.7 and 185 kPa | 8 min |
| `py -3 bound.py` | `slip` | The same loads closed in by two proofs | 25.7 kPa for mud and 185 for 30° lie between | 2.5 min |
| `py -3 admit.py 400` | `slip` | Signs that a column no longer suffices, scored on random grounds | Slices miss under 1% at threshold 1 | 2 min |
| `py -3 screen.py 200` | `slip` | Three answers: suffices, does not, uncertain; truth closed in by proofs | No proof in the wrong order | 2 min |
| `py -3 ground.py layer`, `mud`, `sand`, `cut` | `motion` | Ground as a volume in motion | Layer near 3.33 mm; mud nears 25.7 kPa; sand is **not** right yet | up to 25 s each |
| `py -3 count.py` | `tree` | Cells needed by each way of dividing space | – | 1 s |
| `py -3 squeeze.py` | `tree` | Numbers a field at failure needs as tree, wavelets, low rank | – | 45 s |
| `py -3 ground.py why 0` to `11`, `py -3 waves.py` | `motion` | Why sand loses its hold | Wave speeds squared below zero when sand widens less than friction | up to 55 s; 1 s |
| `py -3 rate.py` | `motion` | Whether strength that grows with speed makes sand sound, and at what size | Growth bounded below a millimetre only | 2 s |
| `py -3 compare.py <before> <after>` | `regress` | What changed between two runs of the scenes, by size | [14](../docs/current/14-programming-model.md#how-runs-are-compared) | 1 s |
| `py -3 bodies.py names` | `bodies` | Layers that belong to no material: one sand under two names, real borders, slopes (`grid`, `order`, `nearly`, `tilt`) | [19](../docs/current/19-partitions.md) | 20 min; `tilt` 5 s |
| `py -3 immersed.py trapped`, `bury`, `float` | `immersed` | One law for all matter with a body inside it: floating, held, buried | Light block rises in liquids, stays in sand and clay; floats 0.06 m too deep | 3 to 10 min |
| `cargo run --release --bin repeat` | `steps` | Twelve equal worlds side by side. Start three or four at once | No world parts; some do | 15 s |

**`tunnel` cannot be built:** only two of its source files are here.

`steps/attempts` holds changes to the engine as patches: `first-touch`, `one-height`, `wedge-per-face` and the two `stored-stress` were tried and rejected; `replay` steps saved states again and again, to see where equal runs part; `record-sums` and `larger-steps` are only for measuring. `steps/compare.py <folder>` compares scenes run with `larger-steps`. **Build `steps` from a clean copy of a commit** if someone is working on the engine: it uses the engine as it lies in the folder.

Times are for 32 threads. Output is in each `results` folder, from 23 December 2026. **No output is stored for `converge`, `adaptive` and `first`:** their figures in doc 09 come from earlier versions of this code and have not been run again since the clean-up. Nothing is random except where a fixed seed is set.

## Set-up of `points`

- **Method:** material points on a grid (MLS-MPM), quadratic kernel, explicit steps of 0.25 × cell / wave speed.
- **Soil:** 1600 kg/m³, stiffness 1 MPa, Poisson 0.3, friction 35°, cohesion 5 kPa that is gone after 5% plastic strain.
- **Bank:** 2.4 × 0.8 × 1 m, 20 kPa on a patch near the edge until 0.6 s, measured at 1.6 s. "Misplaced" is half the summed difference in height on 0.2 m tiles, times their area.
- **Account:** kinetic, height and elastic energy against work, plastic work, and four numerical paths, each measured by itself.

| File | Holds |
|---|---|
| `main.rs` | The solver, its account, the tests |
| `simple.rs` | Simple motions and frames of reference |
| `pieces.rs` | Pieces as sums, changing form, levels |
| `bank.rs` | The bank: resolved, coarse, adaptive, borders |

**Not here yet:** PolyPIC, GIMP, CPDI, implicit or variational steps, coupling between cell sizes, pressure in two or three directions.

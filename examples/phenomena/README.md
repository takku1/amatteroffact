# MatterBaby physical laboratory

**Scope of the current recordings** All seven tests use liquid water. See [rockfall and land-event readiness](LAND_EVENTS.md) for the video review, current solid mechanics and missing capabilities.

Open [the local review page](../../runs/lab/index.html) or play a single MP4 inside runs/lab/<case>. Each recording shows an open measuring cage in metres, a fixed camera and a simulated clock. The neutral plate sits below the zero plane so an escaped center remains visible. Red markers and the outside count are diagnostics. The cage, ruler and plate are scene references only.

## Run

From the repository root, use Python 3.12 with NumPy, SciPy, scikit-image, OpenCV, Blender 5.3 with Cycles, and FFmpeg with libx264. The local install also checks target/lab_lib for scikit-image. Use --blender with an executable path if Blender is outside PATH or the Windows default. --cpu bypasses OptiX. Rust and Cargo are needed only to simulate.

    py examples/phenomena/render.py --simulate --root runs/lab-next --width 1280 --height 720 --samples 16 --speed .125

This builds the current example, runs all seven experiments, renders each independently, writes a review page and returns the simulation check status. Exit 1 after successful encoding means a physical check failed. Inspect simulation.log and summary.csv. Choose a fresh root for each new simulation. The batch refuses to replace recorded inputs. Direct cargo run --release --example phenomena writes runs/lab by default and can replace data, so prefer the batch entry point.

To render saved data without running the engine, omit --simulate. This replaces the selected mode's existing outputs. Use a separate root to keep variants. Examples follow.

    py examples/phenomena/render.py --case waterfall tidal_bore --width 1920 --height 1080 --samples 64
    py examples/phenomena/render.py --case dam_breach --mode pressure --step 63
    py examples/phenomena/render.py --case whirlpool --camera 45 70 5.8 --clip .01 100 --speed .1 --fps 30
    py examples/phenomena/render.py --case control --mode points
    py examples/phenomena/test_lab.py
    py examples/phenomena/report.py runs/lab

--camera takes azimuth and elevation in degrees followed by distance in metres. --clip sets near/far camera planes in metres. --speed is simulated seconds per playback second. Frames use the nearest recorded state, always including the final state. Slow playback repeats images. --step selects an exact recorded step and produces one PNG. Default output is 1920 x 1080 at 24 fps, 48 samples, 0.2x. The delivered seven clips use 1280 x 720, 16 samples and 0.125x. Use the original debug.py only for the earlier eight-column runs/phenomena data and its combined review.mp4.

## Experiments

All seven water cases have 0.125 m cells, a 2 x 1.5 x 1.5 m domain, 5 ms steps, 20 C water, and gravity along negative Z. The run stops at the first invalid center or 1.5 simulated seconds. Cases are deliberately simplified. Rectangular releases are visible and the waterfall is a detached pulse. There is no simulated erosion or continuous inflow.

| Case | Initial condition |
| --- | --- |
| control | Level shallow pool |
| dam_breach | Off-center reservoir released onto dry floor |
| waterfall | Suspended water slab above shallow pool |
| flash_flood | Opposing corner releases |
| tidal_bore | Full-width height step |
| whirlpool | Tangential forcing applied in 16 regions through step 120 or first escape |
| raindrop_splash | Oversized cubic drop over shallow pool |

Pressure convergence, mass drift, containment, finite velocities and control motion are checked separately. Conservation of mass does not imply containment. See main.rs for exact conditions.

## Field contract and diagnostics

Version 1 stores a schema.json per case. The current adapter expects zero-origin bounds, fixed identities and unchanged ordering during these closed water tests. For another experiment, export the same CSV columns, including physical volume_m3 per sample, with correct material indices and liquid fractions. Set --cell and --bounds consistently. Compare the schema and material mapping when the engine changes. A new engine field requires an explicit adapter. Unsupported index values fail. Only use finite XYZ coordinates. The dense reconstruction has a 32-million-sample guard per material.

- particles.csv contains step, id, XYZ position in m and velocity in m/s, mass_kg, material, liquid, temp_c, density in kg/m3, pressure in Pa, deformation and volume_m3. Water volume is mass divided by 1000 kg/m3 for these tests. Pre-advection pressure is sampled at the particle's prior position, then displayed on its resulting position. Step zero has no pressure solve. Density comes from the current occupied cell. Samples occur every third step and on escape.
- series.csv contains every step. Occupied grid volume, reference water volume and rendered mesh volume are different measurements. geometry.csv records target and measured signed-mesh magnitude per material per displayed step. summary.csv reports maximum absolute relative error as percent.
- matter uses Cycles. points shows the original material point centers. grid overlays cell edges. wireframe exposes the reconstructed triangles. composition colors dominant material IDs (water blue, ice pale cyan, sand ochre, rock grey, mud brown, melt orange and snow white). Mixed stock fractions are not resolved.
- velocity is speed, temperature is Celsius, pressure and density use the recorded fields. deformation is det F, which stays at its initialized value for liquid points in this solver. It is not a liquid strain estimate. errors highlights out-of-domain centers. Inspect series.csv for global divergence and residuals.
- stress and contact accept optional scalar stress_pa and contact_n columns. They fail explicitly when absent. The water example does not export either. No force is inferred from position. Scalar ranges span the whole case. Unavailable samples are grey.
- The batch records source and binary SHA-256 digests and checks recorded CSV hashes before and after rendering. Review source_changed_during_build when the engine is under active development. The first supplied batch predates source fingerprinting. Its manifest records the executable and data hashes. The recheck folder contains a subsequent build manifest and separate snapshots. Its CSV files were byte-identical to the original inputs.

See [rendering decisions and limitations](RESEARCH.md).


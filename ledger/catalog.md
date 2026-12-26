# Validation catalog

Updated selected rows after 622eb45. PASS applies only to the indicated checks in [verification](../VERIFICATION.md) and [the ledger](consolidation.md). Remaining rows retain the intake audit for 9d4b384 with the initial local point synchronization changes. Each row is an experiment. INCONCLUSIVE means a numerical path exists but the required evidence is incomplete. UNSUPPORTED means a prerequisite is missing, even if a proxy test exists. These are readiness verdicts, not fabricated run results. Intake verdicts describe code inspection. Preserve failed runs separately from this intake assessment.

For promotion, archive the exact revision and local changes, material data, formulation, initial state, geometry, forcing, spacing, time step, duration, measured series, independent budgets and predeclared tolerances. Compare at equal physical time. Report PASS only if all criteria hold, FAIL for measured violations and INCONCLUSIVE for incomplete evidence.

## P0 ownership

| Experiment | Verdict | Required observation |
|---|---|---|
| Add after initialization | INCONCLUSIVE | Point, regional and material inventory increments equal request |
| Remove in flight | INCONCLUSIVE | Zero residual removed stock after another step and reload |
| Regional force | PASS | Target Δp = FΔt, isolated control Δp = 0 |
| Melt deforming solid | UNSUPPORTED | Energy, latent fraction and shear response through transition |
| Deform block | INCONCLUSIVE | Compare point support and deformed query and render bounds |
| Reload deformed matter | INCONCLUSIVE | F, Fp, hardening and future trajectory match uninterrupted run |
| Contact evolving matter | UNSUPPORTED | Compare contact locus and paired impulses with moving surface |
| Cross chunk boundary | INCONCLUSIVE | Compare translated trajectory and stock across partition |
| Mix distinct materials | INCONCLUSIVE | Each species retained under overlap, advection and extraction |
| Constitutive ablation | INCONCLUSIVE | Loaded stress and recovery change when stiffness is removed |

## A — Mechanics

| Experiment | Verdict | Required comparison |
|---|---|---|
| Constant velocity | INCONCLUSIVE | x₀+vt and constant F |
| Analytical free fall | INCONCLUSIVE | x₀+v₀t+gt²/2 and v₀+gt |
| Zero-gravity momentum | INCONCLUSIVE | Sum mv before and after internal forces |
| Arbitrary gravity | INCONCLUSIVE | Rotated free-fall trajectory and transverse drift |
| Sub-cell motion | INCONCLUSIVE | Physical displacement below h |
| Negative coordinates | INCONCLUSIVE | Transfer error under translation through zero |
| Multi-point P2G/G2P | INCONCLUSIVE | Nodal and point mass and momentum sums |
| Affine reproduction | INCONCLUSIVE | Nonconstant Ax+b and recovered A |
| Rigid rotation | INCONCLUSIVE | Rotation angle, FᵀF and spurious stress |
| Angular momentum | INCONCLUSIVE | Sum x×mv including any represented spin |
| Spatial convergence | INCONCLUSIVE | Error ratios for h, h/2, h/4 with time error controlled |
| Temporal convergence | INCONCLUSIVE | Error ratios for Δt, Δt/2, Δt/4 at fixed h |

## B — Fluids

| Experiment | Verdict | Required comparison |
|---|---|---|
| Hydrostatic profile | PASS | Pressure slope ρg and force balance with explicit walls |
| Long hydrostatics | PASS | 8,000 steps, RMS and peak speed, pressure error, force residual, divergence, density, volume and budgets across h, Δt and orientations |
| Isolated fluid free fall | INCONCLUSIVE | Center of mass trajectory and relative speeds |
| Sealed fluid | INCONCLUSIVE | Explicit wall flux, volume and pressure gauge |
| U-tube | UNSUPPORTED | Both levels, period and equilibrium |
| Communicating vessels | UNSUPPORTED | Final head difference and volume |
| Vertical jet | INCONCLUSIVE | Apex, speed profile and flux |
| Dam break | UNSUPPORTED | Front and depth traces against flume data |
| Poiseuille | UNSUPPORTED | Parabolic profile and discharge |
| Couette | UNSUPPORTED | Linear profile and moving wall shear |
| Taylor–Green | UNSUPPORTED | Periodic vortex amplitude decay |
| Sealed compression | UNSUPPORTED | Pressure-volume EOS |
| Sloshing | UNSUPPORTED | Tank mode frequency and damping |
| Curved 3D pipe | UNSUPPORTED | Pressure drop and secondary circulation |
| Surface tension | UNSUPPORTED | Spherical pressure jump 2γ/R |

## C — Contact

| Experiment | Verdict | Required comparison |
|---|---|---|
| Falling body | INCONCLUSIVE | Ballistic flight before explicit impact |
| Inclined plane | UNSUPPORTED | Slip onset and downslope acceleration |
| Off-center impact | UNSUPPORTED | Angular impulse r×J |
| Rotational collision | UNSUPPORTED | Spin transfer and restitution |
| Stacked bodies | UNSUPPORTED | Interface loads and penetration |
| Floating density sweep | UNSUPPORTED | Measured displaced fraction vs density ratio |
| Fully submerged | UNSUPPORTED | Integrated traction and paired reaction |
| Terminal sinking | UNSUPPORTED | Terminal speed at specified Reynolds number |
| Asymmetric load | UNSUPPORTED | Heel angle and restoring torque |
| Rotating submerged body | UNSUPPORTED | Torque and fluid angular momentum |
| Buried extraction | UNSUPPORTED | Force-displacement curve |
| Disconnected reaction | INCONCLUSIVE | Remote impulse zero and local impulse balance |

## D — Solids and grains

| Experiment | Verdict | Required comparison |
|---|---|---|
| Uniaxial compression | INCONCLUSIVE | Axial stress and lateral strain |
| Uniaxial tension | INCONCLUSIVE | Tensile modulus and transverse contraction |
| Volumetric compression | INCONCLUSIVE | Pressure vs det F |
| Simple shear | INCONCLUSIVE | Stress vs shear strain |
| Elastic loading and unloading | INCONCLUSIVE | Recovered energy and residual strain |
| Cantilever | UNSUPPORTED | Clamped tip displacement and root stress |
| Torsion | UNSUPPORTED | Torque vs twist with prescribed ends |
| Plastic deformation | INCONCLUSIVE | Yield residual, permanent strain and dissipated work |
| Angle of repose | UNSUPPORTED | Final slope distribution on specified base |
| Granular collapse | UNSUPPORTED | Runout, strain and final profile |
| Hourglass | UNSUPPORTED | Mass flux vs aperture |
| Footing | UNSUPPORTED | Load-settlement curve |
| Rock arches | UNSUPPORTED | Abutment thrust and failure load |
| Overhangs | UNSUPPORTED | Critical span and damage location |
| Tunnel excavation | UNSUPPORTED | Radial closure and hoop stress |
| Brittle fracture | UNSUPPORTED | Crack path and fracture energy |

## E — Thermal and multiphase

| Experiment | Verdict | Required comparison |
|---|---|---|
| Heat diffusion | UNSUPPORTED | Fourier mode decay |
| Thermal contact | UNSUPPORTED | Interface flux and equilibrium temperature |
| Stefan front | UNSUPPORTED | Front position vs square root of time |
| Water freezing | UNSUPPORTED | Plateau duration and latent energy |
| Lava cooling | UNSUPPORTED | Temperature and solidification depth |
| Snow compression and melting | UNSUPPORTED | Density, melt fraction and work |
| Saturated consolidation | UNSUPPORTED | Excess pore pressure and settlement |
| Capillary rise | UNSUPPORTED | Equilibrium height vs radius |
| Porous infiltration | UNSUPPORTED | Wetting front and cumulative flux |
| Sand settling | UNSUPPORTED | Relative settling speed and bed mass |
| Wet granular collapse | UNSUPPORTED | Runout vs saturation |
| Immiscible separation | UNSUPPORTED | Interface height and phase volumes |
| Compressible gas | UNSUPPORTED | Shock speed and density profile |

## F — Combined systems

| Experiment | Verdict | Required comparison |
|---|---|---|
| Waterfall erosion | UNSUPPORTED | Scour profile and sediment mass |
| Riverbank collapse | UNSUPPORTED | Retreat and failure surface |
| Cavern flooding | UNSUPPORTED | Fill rate and trapped gas pressure |
| Landslide into water | UNSUPPORTED | Runout and wave gauges |
| Dam failure with debris | UNSUPPORTED | Hydrograph and debris trajectories |
| Coastal erosion | UNSUPPORTED | Shoreline change and sediment budget |
| Sinkhole | UNSUPPORTED | Void growth and collapse load |
| Lava entering water | UNSUPPORTED | Vapor yield and energy balance |
| Ice fracture | UNSUPPORTED | Crack growth and critical load |
| Mixed equilibrium | UNSUPPORTED | Interface drift, stresses and heat flux |
| Extreme density ratios | INCONCLUSIVE | Transfer error and momentum by species |
| Extreme temperature and pressure | UNSUPPORTED | EOS and phase envelope |
| Long multiphysics | UNSUPPORTED | Coupled energy and species drift |

## G — Integrity and performance

| Experiment | Verdict | Required comparison |
|---|---|---|
| Species conservation | INCONCLUSIVE | Independent per-species sums vs external flux |
| Source/sink duration | PASS | Equal integrated rates under time subdivision |
| Overlapping additions | PASS | Exact stock for aligned and offset regions |
| Restore during contact | UNSUPPORTED | Contact impulses and pose after replay |
| Snapshot fuzzing | INCONCLUSIVE | Structured rejection without panic or partial mutation |
| Deterministic replay | INCONCLUSIVE | Canonical state hashes at each step |
| Partition invariance | UNSUPPORTED | Compare distinct spatial partitions |
| Chunk crossing | INCONCLUSIVE | Continuous trajectory and stock through seam |
| Sparse occupancy scaling | INCONCLUSIVE | Runtime and memory vs active count and separation |
| CPU/GPU equivalence | UNSUPPORTED | Matched trajectories, field norms and budgets |
| Million elements | INCONCLUSIVE | Peak memory, step latency and conservation |
| Long energy drift | INCONCLUSIVE | Independent total energy minus work and heat |

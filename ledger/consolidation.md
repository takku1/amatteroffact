# Material-point consolidation

## Intake and first checkpoint

HEAD 9d4b384 plus edits to particles.rs and volumetric.rs already included some point inventory and snapshot work. Both were incorporated. A second field update was still feeding cell-average velocities back to points, independent of the MPM force calculation. The projection was discarded on rebuild.

Points now own position, stock by generational handle, mass (stock sum), velocity, F, Fp, accumulated plastic strain, temperature, liquid fraction and porosity. Cell queries aggregate current point mass per grid volume, mass-weighted velocity, temperature and fractions, and the dominant material. An unaligned region seeds one point per intersection at its centroid with mass proportional to intersection volume. Remove selects point centers. Mixing preserves separate points. Material stocks do not yet resolve reacting chemical species. Angular momentum is orbital only for points. No damage state. Heat uses 4186 J/(kg K) for all materials, a water proxy with no latent heat. Fully liquid points skip elastic stress. Solid shear modulus remains a friction proxy, hardening is disabled. Stress uses a trial velocity gradient from shape functions, current volume from det(F) times mass/reference density and a cell-volume fallback for unknown materials. PIC is dissipative.

The explicit rigid plane uses one supporting-feature centroid with normal impulse -vn/(1/m + (r cross n) dot I^-1 (r cross n)) and Coulomb-limited slip impulse. Zero restitution. Speculative step can stop short by one step of travel. Euler rotation and single-point support limit general rolling and stacking. No matter/body coupling. No automatic floor, spawn contact, spring or buoyancy. The old landing checks now declare their plane. The old buoyancy fixtures contained no fluid and now check event semantics. Unconfined momentum is checked after accounting for gravity.

Snapshot v3 rejects v2. It stores point state, rigid state, external inputs, configuration, time debt and pending edits. Reads stage into a temporary backend. Query cells are rebuilt. Events are not replayed. Rates cover simulated substeps in a host advance. Re-stage for subsequent calls, including time debt.

Windows native Cargo 1.100.1 with RUSTC_WRAPPER unset. cargo test --no-fail-fast -- --nocapture exited 0. Tests/authority covers overlap, removal, a 20 N s impulse, cell crossing, truncation, deformed continuation, rates (10 ms at 10/5/2.5 ms, 1.95 and 0.10 kg), and solid versus shear-disabled relative speed (0.0499062514 versus 0.05 m/s at 1 ms). The 8000-step cycle test is unconfined fall. No evidence for a chunk allocator, renderer, melting or moving fluid contact. Test audit and catalog describe intake, not promotion decisions.

## Coupled pressure checkpoint

622eb45 supersedes the v3 checkpoint with v4 snapshots, pressure observations and explicit liquid boundaries. The ablation now uses identical solid inputs and disables only the stress branch in a backend unit test. Switching to a liquid had confounded the comparison by activating the new projection. The controlled result remains 0.0499062514 versus 0.05 m/s. The shared predictor precedes liquid projection even when a distant solid is present. See [measured results](../VERIFICATION.md) and [remaining work](../STATUS.md).

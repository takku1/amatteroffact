# Promotion decisions

Supersedes the F1 through F5 promotions at 9d4b384. Historical fixtures remain regression evidence only.

| Mechanism | Current decision |
|---|---|
| Hydrostatics | PASS for [the five aligned equilibrium runs](VERIFICATION.md). General moving interfaces and compressible EOS remain open. |
| Buoyancy | CONSERVATIVE ARCHIMEDES COUPLING (v1, 2026-12-26): displaced-mass integral over the voxel aggregate, impulse applied at the displaced-mass centroid, equal/opposite reaction distributed to the fluid particles in the overlapped cells. Momentum conservation measured (`tests/red_f2_momentum.rs`); equilibrium draft and ordering gates green (`tests/red_f2_draft.rs`). Limitations: axis-aligned submerged geometry (body rotation not accounted), cell-spread reaction rather than a surface integral, no drag â€” violent entries oscillate for >12 s. General dynamic traction remains open. |
| Rigid drop | Limited to free fall and an explicitly configured stationary plane. General torque and contact remain INCONCLUSIVE. |
| Granular flow | UNSUPPORTED as a calibrated nonlocal production model. |
| Solid mechanics | INCONCLUSIVE. Stress changes relative speed in an ablation. Recovery, dissipation and material calibration remain open. |

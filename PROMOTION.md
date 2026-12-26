# Promotion decisions

Supersedes the F1 through F5 promotions at 9d4b384. Historical fixtures remain regression evidence only.

| Mechanism | Current decision |
|---|---|
| Hydrostatics | PASS for [the five aligned equilibrium runs](VERIFICATION.md). General moving interfaces and compressible EOS remain open. |
| Buoyancy | UNSUPPORTED. Prescribed support and footprint reactions removed. Red gate recorded 2026-12-26: `tests/red_f2_draft.rs` (2 tests failing on the current code — body free-falls identically with and without a pool). Green requires conservative fluid traction on bodies. |
| Rigid drop | Limited to free fall and an explicitly configured stationary plane. General torque and contact remain INCONCLUSIVE. |
| Granular flow | UNSUPPORTED as a calibrated nonlocal production model. |
| Solid mechanics | INCONCLUSIVE. Stress changes relative speed in an ablation. Recovery, dissipation and material calibration remain open. |

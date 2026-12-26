# Promotion decisions

Supersedes the F1 through F5 promotions at 9d4b384. Historical fixtures remain regression evidence only.

| Mechanism | Current decision |
|---|---|
| Hydrostatics | PASS for [the five aligned equilibrium runs](VERIFICATION.md). General moving interfaces and compressible EOS remain open. |
| Buoyancy | ROTATION-AWARE ARCHIMEDES + TRACTION PLACEMENT (v2/N4, 2026-12-26): displaced volume by exact convex box-cell clipping (rotated bodies), impulse = displaced weight + quadratic form drag (Cd 1.0) + skin friction (C_F 0.004), equal/opposite reaction distributed to fluid particles in overlapped cells. The solved pressure field is integrated over the body faces by a verified traction integrator (exact for hydrostatic and linear-gradient fields) and the impulse is applied at its center of action, so angular response follows the real pressure distribution in dynamic fields. Momentum conservation measured (`tests/red_f2_momentum.rs`, `tests/n2_budgets.rs`); draft/ordering gates green. Limitations: the raw traction force is NOT applied (coarse-resolution solver noise; awaits a finer pressure solve), no added-mass tensor, reaction remains cell-spread rather than a surface distribution on the fluid side. |
| Rigid drop | Limited to free fall and an explicitly configured stationary plane. General torque and contact remain INCONCLUSIVE. |
| Granular flow | UNSUPPORTED as a calibrated nonlocal production model. |
| Solid mechanics | INCONCLUSIVE. Stress changes relative speed in an ablation. Recovery, dissipation and material calibration remain open. |

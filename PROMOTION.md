# MPM promotion record (per-fixture, honest)

| Fixture | Bench result | Production status |
|---|---|---|
| f0 transfer | PASS (2.78e-19) | PROMOTED tent partition-of-unity + P2G/G2P/grid_mass + F evolve; full cycle in production step |
| f1 hydrostatic | PASS | PROMOTED implicit projection-as-EOS (K→inf); compressible branch red |
| transport | n/a | PROMOTED conservative donor-cell flux (RED retired) |
| f2 buoyancy | PASS run F | GREEN-ISH — volume-integrated traction, equal/opposite reaction; draft trajectory + ordering measured (`f2_draft_equilibrium_trajectory`); quantitative 0.8 calibration pending |
| f3 drop/ledger | PASS settled window | GREEN-ISH — ledger closes; displacement gate not reproduced |
| f4 granular | PASS separation 0.207 | RED — cooperative drag measured (`f4_granular_separation_measured`); μ(I)+NGF cooperativity law (ξ) still missing |
| f5 elastic | PASS ordering+rebound | RED — SK stress + additive strain decomposition E=Ee+Ep + von Mises return mapping wired to internal forces (`constitutive_units_sk_and_yield`, `f5_elastic_compression_and_rebound`); multiplicative F-decomposition (polar/SVD) + hardening still missing |

Production step runs the full MPM cycle (P2G → SK/return-mapped stress → internal forces → G2P → F evolve → advect) on every World::advance. Moduli and yield are material-derived (`friction_for_index`/`yield_for_index`). Remaining gaps: F-decomposition (multiplicative), traction integral certification vs. analytic draft, GPU volumetric execution, compressible EOS branch.

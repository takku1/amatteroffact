# MPM promotion record (per-fixture, honest)

| Fixture | Bench result | Production status |
|---|---|---|
| f0 transfer | PASS (2.78e-19) | PROMOTED tent partition-of-unity + P2G/G2P/grid_mass + F evolve; full cycle in production step |
| f1 hydrostatic | PASS | PROMOTED implicit projection-as-EOS (K→inf); compressible branch red |
| transport | n/a | PROMOTED conservative donor-cell flux (RED retired) |
| f2 buoyancy | PASS run F | RED — traction exchange is conservative but draft calibration unmeasured |
| f3 drop/ledger | PASS settled window | GREEN-ISH — ledger closes; displacement gate not reproduced |
| f4 granular | PASS separation 0.207 | RED — μ(I)+NGF missing (cooperativity ξ) |
| f5 elastic | PASS ordering+rebound | RED — stress divergence + F evolution wired; no F-decomposition, no plastic history |

Production step now runs the full MPM cycle (P2G → stress divergence → G2P → F evolve → advect) on every World::advance. Constitutive moduli are material-derived (`moduli_from_material` via `friction_for_index`). Remaining gaps: F-decomposition/plasticity, contact-certified traction integral, GPU volumetric execution, compressible EOS branch.

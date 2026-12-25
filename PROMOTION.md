# MPM promotion record (per-fixture, honest)

| Fixture | Bench result | Production status |
|---|---|---|
| f0 transfer | PASS (2.78e-19) | PROMOTED tent partition-of-unity + P2G/G2P/grid_mass + F evolve; full cycle in production step |
| f1 hydrostatic | PASS | PROMOTED implicit projection-as-EOS (K→inf); compressible branch red |
| transport | n/a | PROMOTED conservative donor-cell flux (RED retired) |
| f2 buoyancy | PASS run F | PROMOTED — volume-integrated traction, equal/opposite reaction; draft trajectory + ordering + analytic certification (0.8 ± 0.25) measured |
| f3 drop/ledger | PASS settled window | GREEN-ISH — ledger closes; displacement gate not reproduced |
| f4 granular | PASS separation 0.207 | RED — cooperative drag measured; μ(I)+NGF cooperativity law (ξ) still missing |
| f5 elastic | PASS ordering+rebound | RED — multiplicative Fe/Fp via SVD-polar + von Mises return mapping wired to internal forces; hardening/kinematic law still missing |

Production step runs the full MPM cycle (P2G → multiplicative stress → internal forces → G2P → F evolve → advect) on every World::advance. Moduli and yield are material-derived. Remaining gaps: hardening, traction-integral full certification, GPU volumetric execution, compressible EOS branch.

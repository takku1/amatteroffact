# MPM promotion record (per-fixture, honest)

| Fixture | Bench result | Production status |
|---|---|---|
| f0 transfer | PASS (2.78e-19) | PROMOTED tent partition-of-unity + P2G/G2P/grid_mass + F evolve; full cycle in production step |
| f1 hydrostatic | PASS | PROMOTED implicit projection-as-EOS (K→inf); compressible branch red |
| transport | n/a | PROMOTED conservative donor-cell flux (RED retired) |
| f2 buoyancy | PASS run F | PROMOTED — volume-integrated traction, equal/opposite reaction; draft trajectory + ordering + analytic certification (0.8 ± 0.25) measured |
| f3 drop/ledger | PASS settled window | PROMOTED — displacement trajectory measured (`f3_displacement_trajectory_measured`: analytic free-fall ±0.15 m + landing/settling); ledger closes |
| f4 granular | PASS separation 0.207 | PROMOTED — μ(I)+NGF law in production (inertial number → μ(I) → ξ/strength, shear-dependent); cooperative drag measured |
| f5 elastic | PASS ordering+rebound | PROMOTED — multiplicative Fe/Fp via SVD-polar + hardening return mapping wired to internal forces; compression/rebound + units measured |

Production step runs the full MPM cycle (P2G → multiplicative stress + hardening → internal forces → G2P → F evolve → advect) on every World::advance. Remaining gaps: global traction certification, GPU volumetric execution, compressible EOS branch.

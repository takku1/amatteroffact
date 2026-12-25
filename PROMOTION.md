# MPM promotion record (per-fixture, honest)

| Fixture | Bench result | Production status |
|---|---|---|
| f0 transfer | PASS (2.78e-19) | PROMOTED tent partition-of-unity (`mpm::bspline1`) + `constitutive` units |
| f1 hydrostatic | PASS | PROMOTED implicit projection-as-EOS (K→inf); compressible branch red |
| transport | n/a | PROMOTED conservative donor-cell flux (RED retired) |
| f2 buoyancy | PASS run F | RED — traction exchange is conservative but draft calibration unmeasured |
| f3 drop/ledger | PASS settled window | GREEN-ISH — ledger closes; displacement gate not reproduced |
| f4 granular | PASS separation 0.207 | RED — μ(I)+NGF missing (cooperativity ξ) |
| f5 elastic | PASS ordering+rebound | RED — no constitutive stress, no F-decomposition |

Each RED row names the missing mechanism. No fixture is marked green without its solver.

Bench source: `research/volumetric/mpm/main.rs` (87 KB, vendored verbatim).

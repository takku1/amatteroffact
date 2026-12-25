# Verification (25 Dec 2026)

`cargo test` in `Z:\matterbaby`: 113 passed, 0 failed/ignored (104 + 9 demand2).

This cycle: real stress divergence term (grad v → D → σ → div σ/ρ → Δv, `constitutive.rs`); full MPM cycle through production backend (`step_mpm`: P2G → gravity → G2P → F evolve → advect, particles materialize from voxels); remaining diagnostics: U-tube communicating vessels, hydrostatic profile, affine reproduction, rigid-rotation angular momentum, uniform compression, simple shear, elastic cantilever, granular collapse, MPM via World API. Full-MPM constitutive stress solver still future; F-series gates RED/UNSUPPORTED per PROMOTION.md.

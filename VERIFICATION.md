# Verification (25 Dec 2026)

`cargo test` in `Z:\matterbaby`: 119 passed, 0 failed/ignored (118 + F3 drop gate).

This cycle: F5 hardening (yield_eff = yield0 + H·pbar, pbar accumulated per particle); F4 μ(I)+NGF law (inertial number I → dynamic friction μ(I) → cooperativity ξ and strength; explicit smoothing capped at 0.2 for CFL-style stability, documented); F3 displacement gate (analytic free-fall ±0.15 m + landing). F3/F4/F5 all meet measured gates → PROMOTED. Remaining: global traction certification, GPU volumetric execution, compressible EOS branch.

# Verification (25 Dec 2026)

`cargo test` in `Z:\matterbaby`: 54 passed (contract 10 + conservation 5 + cross_oracle 4 + fixes 11 + full3d 2 + generalized_rules 1 + honesty 5 + oracle3d 5 + oracle_check 2 + research_fixtures 5 + research_fixtures_legacy 5 + trajectory 4), 0 failed. Full 3D, no heightfield/columns/`[f64; 2]`.

P0s fixed: stock-based multi-material conservation (no overwrite), Source/Sink rate*dt + capped, conservative traction with fluid reaction + integrated torque, variable-density projection with Neumann boundaries returning post-correction divergence, full-state snapshot (cell/ledger/pressure/rot/angvel/μ) with checked decode + World::save/restore, honest CI.

Branches: `archive-gpu-engine` (cbf7d1d) preserved on origin; MPM vendored at `research/volumetric/mpm/`. GPU 93 tests + atlas stay read-only in `Z:\gamematerialtest`, not re-run.

```
test result: ok. 54 passed; 0 failed
```

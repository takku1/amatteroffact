# Verification (25 Dec 2026)

`cargo test` in `Z:\matterbaby`: 49 passed (contract 10 + cross_oracle 4 + fixes 11 + full3d 2 + generalized_rules 1 + honesty 5 + oracle3d 5 + oracle_check 2 + research_fixtures 5 + trajectory 4), 0 failed. Full 3D, no heightfield/columns/`[f64; 2]`.

Launch bug fixed: gravity integrates bodies (`vel.z -= g·dt`), contact gated to real support (fluid/solid/spring); no impulse in free flight. Trajectory tests assert pose/velocity at two times (fall → land, zero contact in flight, draft by pose ordering, friction never adds momentum). Snapshot μ byte-exact; RuleSet derives μ from MaterialDb.

Research: penalty spring + traction buoyancy (doc 26), SIMPLE+ω+jv, fixtures f0–f5 sweeps. 93 GPU tests + atlas stay read-only in `Z:\gamematerialtest` (`cbf7d1d`), not re-run.

```
test result: ok. 49 passed; 0 failed
```

# Verification (25 Dec 2026)

`cargo test` in `Z:\matterbaby`: 78 passed (atlas 3 + campaignA 4 + campaignBG 3 + conservation 5 + contract 10 + cross_oracle 4 + fixes 11 + full3d 2 + generalized_rules 1 + honesty 5 + hydro_buoy 2 + mpm_promoted 1 + oracle3d 5 + oracle_check 2 + red_transport 1 + research_fixtures 5 + research_fixtures_legacy 5 + runs_writer 1 + trajectory 4 + validation 4), 0 failed/ignored.

Conservative donor-cell flux transport replaced nearest-cell: sub-cell drift leaks downwind with inventory conserved (1000 kg exact, fluxdbg run). Voxel gravity now honors world gravity vector. Campaign B-G slices (dam 3000 kg, sealed 20 J, momentum cone) quantitative. F1 loose band, F2 pose ordering, F0 tent promoted; F1-F5 + FV still red in PROMOTION.md. Runs/<name>/ files written by runs_writer test.

```
test result: ok. 78 passed; 0 failed
```

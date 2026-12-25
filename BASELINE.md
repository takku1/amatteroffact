# Baseline (Z:\gamematerialtest, read-only, 25 Dec 2026)

Source commit `cbf7d1d` — "Split validated: SIMPLE+omega+jv-closure+erode-mask f1 PASS".
Remote `https://github.com/takku1/matterbaby.git`. Workspace `Z:\matterbaby` was empty;
this repo is a rebuild, not a clone. `gamematerialtest` untouched; no `target/` readback.

## Reproduced / inspected
- `src/matter` (wgpu, Vulkan): lib 688 lines, ask 118, contact 91, main 134, materials 158 + `matter.wgsl`.
- `rust-toolchain.toml` 1.100.1; rustc 1.100.1.
- `earth.toml`: 6 layers (rubble/sand/mud/lava/water/snow) + 4 rock strengths; all values `Assumed` provenance.
- `docs/STATUS.md`: 93 tests pass, 4 known-fault skipped; atlas 73 scenes: 21 credible, 29 partly, 7 incorrect, 3 inconclusive, 13 unsupported.
- Volumetric bench `research/volumetric/mpm` (87 KB main.rs): f0/f1/f3 green (f1 @24, also @32/16000), f2 PASS, f4 granular burial PASS, f5 elastic PASS; stiff-EOS rerun clean; execution-ledger audit stands (naive explicit projection rejected).
- `cargo test` on source attempted; stopped before completion (wgpu build cost) — no source modification needed for verdicts below.

## Known defects preserved (not fixed to satisfy packaging)
Hydrostatics failed on historical volumetric baseline; ignored contact failures; several approximations (sand waves grow, groundwater leaks/slow, fast water capped, solid things spurious spikes). CI config changes explicitly permitted in target.

## Preservation
Constants, provenance (`Assumed`), integer µm in legacy backend, ledger/limit names, scene counts, and retirement-ledger findings carried into `earth_db()`, `Capabilities`, and docs without overstating physical validity.

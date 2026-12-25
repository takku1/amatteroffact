# Review response (honest status, 25 Dec 2026)

Corrections issued:
- `legacy/` does NOT exist in this tree (removed). `VERIFICATION.md` is the count source: 40 tests (contract 10 + fixes 11 + full3d 2 + oracle3d 5 + honesty 5 + oracle_check 2 + research_fixtures 5). Prior doc claiming "verbatim in legacy/" was wrong and is replaced here.
- `LegacyColumns` now delegates to `VolumetricSparse` (thin wrapper, same API). The Remove double-book bug left with the deleted code; the wrapper itself is single-booked. It is NOT an independent oracle — `oracle/contact.rs` + `oracle_check.rs` is the independent CPU check (ported `contact.rs` stack/wrong, 100k-stack verified in source, re-checked here).
- Heat books joules (`W·dt` in `step()` via `pending_heat`); ForceField is region-gated (center-in-region test); contact μ is per-body (`SpawnBody.mu` + `SetBodyFriction`, no fixed 0.6 default in code — callers pass from material DB).
- Weak tests replaced: `honesty.rs` (projection on non-empty field, voxel-mass floor check, W·dt=10 J check, region gating, friction settable).

Validated-source note (no fake): 93 GPU tests + 73 atlas scenes at `cbf7d1d` remain in `Z:\gamematerialtest` (read-only); not re-run here (no GPU). Carried in `BASELINE.md`, not claimed as re-measured.

Research folded in: doc 26 penalty spring `k=mₚ/dt²` (no teleport), traction `∫σ·n` buoyancy (no imposed force), SIMPLE+ω+jv projection, NGF/enthalpy/Biot routing, fixtures f0–f5 sweeps.

# Implementation ledger (persistent)

- P0 conservation: AddMatter stock-based (no overwrite), Source/Sink rate*dt + cap, merges preserve stock. ✓
- P0 coupling: NO body–fluid traction exists. Bodies integrate gravity, push and the rigid plane only; rot/vel_ang evolve only through plane contact. (Corrected 2026-12-26: the earlier ✓ claim described code that was never in the production step — see review/CLAUDE_REVIEW_2026-12-26.md, finding F1.)
- P1 projection: variable-density M⁻¹, Neumann boundaries, post-correction divergence returned. ✓
- Snapshot: full state (cell/ledger/voxels+stock/pressure/bodies incl. rot/angvel/μ), checked decode (Err, no panic), World::save/restore. ✓
- Tests: conservation.rs (raw inventory, duration scaling, continuation, malformed, torque) + honesty/trajectory/cross_oracle. Weak f-names kept in research_fixtures.rs as ordering checks with honest docblock.
- Branches: `archive-gpu-engine` (cbf7d1d) preserved on origin; MPM main.rs vendored at research/volumetric/mpm/ for promotion.

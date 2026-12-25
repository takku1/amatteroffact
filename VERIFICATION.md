# Verification (25 Dec 2026)

`cargo test` in `Z:\matterbaby`: 104 passed, 0 failed/ignored.

P0 fixes from a9e9c96 audit: gravity clamp removed (replaced with wall-geometry reaction; free fall accelerates, walls arrest); fluid reaction derived from actual buoyancy impulse (sign correct, equal/opposite); pressure traction now volume-integrated F=ρ_eff·V_sub·g (Archimedes, resolution-independent); discarded stress_trace call replaced with stress-driven internal force contribution. New demand.rs: free-fall vs sealed, vertical jet, impulse-balance sign, buoyancy at three resolutions. Full-MPM stress solver still future; F-series gates remain RED/UNSUPPORTED per PROMOTION.md.

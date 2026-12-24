# 26 — Volumetric prototype: first contact, measured

24 Dec 2026. The isolated CPU MLS-MPM prototype (`research/volumetric/mpm`)
now runs fixtures f0–f3 green: transfer math exact, hydrostatic mid-column,
emergent buoyancy both directions, momentum ledger bounded, displacement
closes. Nothing here is a second engine; it is the experimental bench doc 25
asked for, and every mechanism below names the production gate it implies.

## Fixture results (all green, `mpm.exe` exit 0)

| Fixture | What it gates | Result |
|---|---|---|
| f0 transfer round-trip | P2G/APIC/G2P math | velocity exact, \|F−I\| ≤ 2.78e−19 |
| f1 hydrostatic, cells=24 | pressure linear in depth, quiescent | graded bins 2–5 within 30%, surface 0.44 cells, vmax 0.04 |
| f2 buoyancy sweep | 500 kg/m³ rises, 1500 kg/m³ sinks | floater 0.30→0.42, sinker 0.30→0.27 and sinking |
| f3 drop + ledger | settled-window residual < 3.5%, displacement ±30% | residual 2.8e−2, displacement 0.0020 vs 0.0021 m³ |

f2 gates emergence (direction + neighborhood), not calibration: rise/sink run
~100× slower than analytic terminal velocity (contact overdamping, §8).
f3 gates the settled window; the impact transient is reported, not gated.

## What broke, in order, with mechanisms

1. **Volumetric grid clamp = rigid added mass.** Clamping every node inside
   the body coupled ~a body-volume of water to it per step; light bodies saw
   ~10×g yanks. Replaced by surface-only contact (penalty §5). The clamp is
   retired, not tuned.
2. **exclude() sign error.** The reaction was subtracted instead of added:
   momentum was created and buoyancy pointed down. f2 diagnosed it (floater
   pinned to the floor).
3. **Velocity-only contact carries no static pressure.** Exchanging only
   inward normal velocity leaves a floater sinking through still water.
   First fix (measured −V·∇p force) worked, then double-counted the contact
   patch once the penalty spring existed (sinker hovered mid-water). Removed:
   buoyancy now EMERGES from penalty-integrated contact pressure. This is the
   strongest result of the turn.
4. **Position teleport is an active pump.** Teleporting overlap to the
   surface erased the expansion motion that relieves shell compression, so
   impact compression froze permanently (drop hovered at 0.263, gentle
   release at 0.169 — path-dependent rest states). Replaced by a penalty
   spring (k = m_p/dt², sub-grid penetration, booked both sides). Teleport
   is retired.
5. **Drag shell-reaction builds a co-moving jacket.** Distributing −F·dt over
   the shell dragged 6+ kg of water with the 1–4 kg body, killing relative
   velocity and overdamping sink/rise ~100×. Drag is now phenomenological
   (Stokes + quadratic, sphere constants), reaction booked as non-physical
   exchange. Resolved-vs-phenomenological split is explicit in the ledger.
6. **Small-nodal-mass shrapnel.** Halo nodes (air-side scatter mass) got
   f/m accelerations ~100× normal plus gravity, and g2p fed it back as
   surface ejecta. Fix: halo integrates gravity + walls but never f/m;
   velocity extrapolated from massive neighbors (4 sweeps). mcut = mean
   particle mass. Extrapolation impulse is booked apart (share ~1e−3).
7. **Ledger bookkeeping had three bugs.** Net-momentum denominator collapsed
   to 1.0 at rest (→ path-length scale); wall sign flipped (→ fake O(1)
   residual pinned at ~1); hold-phase books leaked into the experiment
   (→ fake step-0 residual ~90). All fixed; the ledger now verifies every
   booked exchange.
8. **f1 needed lab hygiene, not solver fixes.** Bottom-gap seeding slammed
   the pool; uniform lattice + stratified J excited a tank seiche (viscous
   time ~100 s, never damps in-run); instant sampling caught ±30% swings.
   Fix: floor seeding, pre-compressed consistent init, time-averaged bins.
9. **Surface datums.** Max-y catches ejecta spikes; upper-mean measures 3/4
   depth. Top-0.5%-fraction used everywhere (couple, f3 release/end).
10. **Seiche aliasing in f3.** Release caught a crest (datum 0.514 on a
    0.485 pool); end window < seiche period faked 50% excess displacement.
    Fix: critically-damped hold (lab procedure, books reset), phase-split
    run (dynamic ledger, then damped static measurement).
11. **Boundary error scales ~1/dx: no refinement convergence at walls.**
    cells=32 churns harder than 24. Folded stencils + velocity projection
    carry load without compression (floor bin reads 74%, over at 32) and
    ratchet seiche into the books (~2.7% ledger floor). Production needs
    boundary-conforming gradients (ghost nodes / cut-cell). Architectural
    gate, same class as the engine's contact defects.

## Standing limitations (gated, not hidden)

- det(F) liquids freeze history: no shear relaxation, no bulk (J)
  relaxation, no pressure equilibration after teleport-free contacts.
  Consequences measured: path-dependent rest states, permanent impact
  densification, squeeze-film hover (sinker still sinking at 1.5 cm/s after
  3 s). J/tr(C) evolution and bulk viscosity are the next constitutive step.
- Contact is ~100× overdamped (rigid-plastic normal projection strangles
  around-flow into piston mode). Timescale calibration is explicitly out of
  scope; directions and equilibria are right.
- f1 grades bins 2–5 only: free-surface roughness (~2dx) above, floor
  projection below. Both named, both bounded.
- Ledger structural floor 2.7–3.5%: fold interpolation + C-reservoir
  parking + seiche ratchet. Closes to booked terms; noise is quantified.

## Classification movement (§15 ledger)

- Volumetric transfer math: researched → numerically verified (f0).
- Hydrostatic support: → physically validated, mid-column (f1).
- Two-way body coupling: → implemented + reproduced (f2, f3);
  conservation → numerically verified to a quantified floor.
- Ghost-node BCs, J relaxation, contact calibration: unsupported (gated).
- Retired: grid clamp, teleport contact, imposed −V·∇p, shell-reaction
  drag, max-y/upper-mean/absolute datums, instant sampling, sticky walls.

## Next

Granular + elastic fixtures (f4 burial, f5 moduli/energy return) on the
same bench; J-relaxation experiment; ghost-node wall prototype. play3d
adopts the validated mechanisms only (penalty contact, no teleport, no
imposed buoyancy) — the lab stays behind the bench, not ahead of it.

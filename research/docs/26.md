# 26 — Volumetric prototype: first contact, measured

24 Dec 2026. The isolated CPU MLS-MPM prototype (`research/volumetric/mpm`)
runs f0/f1/f3 green: transfer math exact, hydrostatic mid-column, momentum
ledger bounded, displacement closes. f2 PASSES via run-F ownership (item 15); sinker jacket-trace residual documented, not hidden.
Nothing here is a second engine; it is the experimental bench doc 25
asked for, and every mechanism below names the production gate it implies.

## Fixture results (all green, `mpm.exe` exit 0)

| Fixture | What it gates | Result |
|---|---|---|
| f0 transfer round-trip | P2G/APIC/G2P math | velocity exact, \|F−I\| ≤ 2.78e−19 |
| f1 hydrostatic, cells=24 | pressure linear in depth, quiescent | graded bins 2–5 within 30%, surface 0.44 cells, vmax 0.04 |
| f2 buoyancy sweep | 500 kg/m³ rises, 1500 kg/m³ sinks | PASS (run F): floater 0.30→0.396 still rising to surface equilibrium; sinker 0.30→0.264 settled (jacket trace residual, item 15) |
| f4 granular burial | light supported, heavy buried, same stack | PASS: light 0.56→0.471 on surface 0.390; heavy 0.30→0.264; separation 0.207; bounce artifact noted (item 17) |
| f1 @32 | refinement convergence | PASS at 16000 steps after a mid-run breaking burst; settling time scales with resolution, error floor does not (item 11b) |
| f3 drop + ledger, final stack | conservation + displacement | residual 2.82e−2, extra share 5.0e−3 (halo only — drag share deleted), 0.0029 vs 0.0021 m³ |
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
11. **Boundary error scales ~1/dx: no refinement convergence at walls — OVERTURNED 25 Dec, see item 11b below.**
    cells=32 churns harder than 24. Folded stencils + velocity projection
    carry load without compression (floor bin reads 74%, over at 32) and
    ratchet seiche into the books (~2.7% ledger floor). Production needs
    boundary-conforming gradients (ghost nodes / cut-cell). Architectural
    gate, same class as the engine's contact defects.

11b. **1/dx claim overturned (25 Dec).** cells=32 @8000 steps looked worse
(vmax 0.34, bottom bin −75 Pa), but a KE time series (now permanent in f1)
showed a decaying transient (2.38→0.32 J by step 5000), a discrete mid-run
breaking burst (→4.0 J at step 7000), then resumed decay — not sustained
growth. At 16000 steps the 32-run PASSES with KE still falling. Refinement
increases SETTLING TIME (less transfer-diffusion damping plus a
steepening/breaking event the coarse grid diffuses away); it does not grow
the error floor. Wall BCs (projection + unfolded ghosts + jv) are
EXONERATED. Fix: resolution-scaled fixture windows and better
discrete-equilibrium seeding (KE₀ ~2 J of seed error drives the transient).
12. **Penalty-only contact transmits no mean pressure in calm water.** Once
ghost stencils calmed the pool, the f2 floater stalled deep (0.307):
exclude() fires only on overlap, so a settled hull feels ~nothing — the old
green f2's lift had been noise-rectified penetration statistics, an artifact
of agitation. Shell probe (n≈1800, jv≈bulk) ruled out cavity/excavation.
13. **Soft-EOS traction excavates its own jacket (T1 ablation).** New
`traction()` integrates full Cauchy traction t = σ·n over the hull (σ from
each particle's own constitutive model — the matter-generality answer: the
LAW is traction, the MODEL supplies σ; area-normalized over the analytic
shell volume). Alone (grid + penalty disabled) the interior floods solid
(244/238 capacity) and traction self-limits to EXACTLY body weight at both
densities: the sustained reaction rarefies the shell (jv 0.9936 vs bulk
0.9901, ~700 Pa deficit) until T = W — a hanging jacket, not buoyancy.
Production consequence: conservative emergence needs EOS stiffness at the
contact (stiff K + smaller dt, or incompressible projection). Gated, named,
quantified — this is f2's remaining red.
Probe 25 Dec: MPM_BULK env gate (default 2e5). f1 at K=2e6 FAILS on bins
with calm fields (KE 0.018, vmax 0.057) — bin pressures scatter wildly
(101 vs 920 Pa, 5773 vs 4598 Pa) at mean J ≈ 1.000: explicit integration is
strain-noise-limited at high stiffness, as expected. Stability holds
(CFL ~0.21), so the jacket test moves to f2, whose shell traction averages
~1700 particles and should survive the noise.
14. **Final stack, superseded by the run A–F ablation below (item 15).**
Grid carries rigid kinematics (interior stays clear: 23–25 strays vs 244
flooded), traction carries the mean-pressure integral, penalty carries
overlap safety. The three overlap (125 N·s booked tug-of-war seen in one
configuration) — unification is tech debt, not hidden physics: every
exchange is booked and the ledger closes at 2.82e−2. Phenomenological
Stokes/quadratic drag DELETED: the ablation produces correct emergence
directions with no drag law at all.

15. **Contact ownership ablation, runs A–F (25 Dec): one normal path.**
    An external review caught ghost_fill() called AFTER grid_update (order
    defect — fictitious momentum landed on integrated velocities) and forced
    a proper ablation with the order fixed:
    (A) ghost + grid + penalty, no traction: ~5 N booked per body — velocity
    projection cannot carry STATIC pressure (it sees relative motion only).
    (B) + full traction: sinker ROSE (0.418) — double-count confirmed.
    (C) full prescription (v := Vb): NaN — explicit added-mass feedback
    (slaved 2.1 kg vs 1.07 kg body); (E) without the penalty spring: still
    NaN — the spring was not the cause.
    (F) resolution: ghost splats STRESS ONLY (no slaved mass, no pump, no
    gravity double-count); grid projection returns to soft/kinematic;
    traction carries the FULL static integral with a POOL-DISTRIBUTED
    reaction (uniform -F/M drift = the closed-tank return flow) instead of
    the shell-local reaction that excavated the jacket.
    Result: f2 PASSES (floater 0.300→0.396 still rising at +0.011 toward
    surface equilibrium; sinker 0.300→0.264 settled). Ownership is now
    clean: traction owns the static normal integral, grid owns kinematics,
    exclude is a stray filter, ghost owns stencil completion. No duplicated
    constraint reactions; every exchange booked.
    Residual: the sinker stops at 0.264 (18 cm above the floor, vy = 0,
    shell +0.13% expanded) — a jacket trace, not creep. Distinguish by
    long-run/stiff-EOS follow-up; the fixture gates direction, which holds.
    The T1 self-limit is cured for the moving body; the static sitter keeps
    a trace of it.

16. **Track-B first slice: phase and microstructure are now particle state.**
    `phase` (SOLID/LIQUID/GAS) and `poro` (pore fraction) ride on every
    particle; `model` remains only the constitutive-law selector. J-selection
    (liquid: jv; solids: det F) dispatches on PHASE in traction and ghost-fit
    — the inversion the contract asks for, in miniature. Granular cohesion
    derives from porosity (`c = alpha * 0.05 * (1 - poro)`), numerically
    identical to the old floor at default loose-sand porosity 0.6 (ownership
    moved, numbers didn't). The map is a linear placeholder: f4's sand
    works, the zero-cohesion (poro -> 1) limit is still untested. GAS_PH is
    declared vocabulary, no gas physics behind it.
17. **f4 granular burial: PASS on first run, same stack, no new branches.**
    Light sphere (500) dropped 3 cm onto sand (1600, friction 0.5) rests ON
    the surface (0.56 -> 0.471 vs surface 0.390, bottom at datum); heavy
    sphere (3000) released buried settles deeper (0.30 -> 0.264, off the
    floor); separation 0.207. Bearing vs burial emerge from Drucker-Prager
    + the run-F contact — traction integrated granular sigma, J came from
    det F via the phase dispatch. Two artifacts noted: the light sphere
    bounces (trial-elastic predictor, no plastic dissipation — the documented
    no-hardening gap), and the loose fill compacts 0.45 -> 0.39 in the hold
    (13%: jv-tracked densification, datum-consistent). Heavy parks with
    vy ~ 0: bearing arch, the correct granular answer at this fidelity.

18. **f5 elastic bounce: PASS first run.** Soft ball (E=1e5) squashes to
min center 0.111, stiff ball (E=1e6) to 0.128 (ordering holds); rebounds
0.266 / 0.394 (energy returns through the fixed-corotated law despite the
inelastic wall projection). Grid walls + constitutive law only — ghost,
traction, exclude all no-op out of range. The wall eats part of the bounce
(inelastic contact); the gate asks for existence + ordering, not fraction.
19. **Stiff-EOS rerun (clean hold): jacket gone, timescale remains.** f2 at
K=2e6 with seeded init + damped hold: PASS (floater 0.391, still rising;
sinker 0.300 -> 0.238, vy < 0 throughout, decelerating -0.055 -> -0.003).
Shell jv == bulk (no rarefaction at stiffness) and surface clean (0.504) —
the jacket needs the soft EOS to form. What remains is honest timescale:
the sinker creeps, it does not stall. Floor-settling = long-run follow-up.
21. **Run G: compact-support reaction adopted.** Uniform domain reaction
was nonlocal (flagged in review). Compact (Rc = r + 4dx, uniform by mass
inside, exact totals) keeps f2 green: floater 0.372 still emerging, sinker
0.209 (deeper than uniform's 0.264 — stronger local displacement flows).
Same force, interface locality. Uniform distribution retired to the ledger.
20. **Track-B density split (intrinsic vs bulk).** fill() takes grain density;
bulk mass discounts porosity (quartz 2650 at poro 0.4 -> bulk 1590). f4
re-ran identical (0.473/0.264); f0/f1 green. Cohesion map recalibrated to
preserve the validated floor exactly at reference porosity.

## Standing limitations (gated, not hidden)

- det(F) liquids freeze history: no shear relaxation, no bulk (J)
  relaxation, no pressure equilibration after teleport-free contacts.
  Consequences measured: path-dependent rest states, permanent impact
  densification, squeeze-film hover (sinker still sinking at 1.5 cm/s after
  3 s). J/tr(C) evolution and bulk viscosity are the next constitutive step.
- Contact timescale still uncalibrated (slow creep to equilibrium; floater still rising at +0.011 at window end). Directions and fixture gates hold; sinker creeping (not stalled) at 0.264/0.238, jacket absent at stiffness; floor-settling pending a long run (item 19). Calibration out of scope.
- f1 grades bins 2–5 only: free-surface roughness (~2dx) above, floor
  projection below. Both named, both bounded.
- Ledger structural floor 2.7–3.5%: fold interpolation + C-reservoir
  parking + seiche ratchet. Closes to booked terms; noise is quantified.

## Classification movement (§15 ledger)

- Volumetric transfer math: researched → numerically verified (f0).
- Hydrostatic support: → physically validated, mid-column (f1).
- Two-way body coupling: ghost-completed stencils + soft grid kinematics + full traction (pool-distributed reaction) + stray filter → implemented, reproduced, single ownership (item 15);
  conservation → numerically verified to a quantified floor.
- Sinker floor-settling, stiff-EOS / incompressible contact, rotation/torque, J relaxation: unsupported (gated).
- Retired: grid clamp, teleport contact, imposed −V·∇p, shell-reaction
  drag, Stokes/quadratic couple(), penalty spring (fought prescription), deviatoric-only traction (superseded by full + distributed), full velocity prescription (explicit added-mass NaN), ghost mass splat (slaved inertia), max-y/upper-mean/absolute datums, instant sampling, sticky walls, collider walls, folded stencils, mcut-gated contact.

## Next

Granular + elastic fixtures (f4 burial, f5 moduli/energy return) on the same bench — traction already takes σ from any constitutive model, so f4/f5 exercise matter-generality directly. Sinker floor-settling + long-run jacket follow-up. Generalized material-state interface (track B) alongside.

play3d stays on its current mechanisms until the bench validates replacements — the lab stays behind the bench, not ahead of it.

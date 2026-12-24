# Contact-state investigation (P1b+P3, unified)

> **Continued in [15](15-what-a-column-must-know.md).** The spring is not tuned further. The text below is unchanged.

Pit support, burial, position drift and phantom walls are investigated together, not as separate defects.
Treating them independently already cost one cycle: a damping fix that cured the launch but broke energy and
momentum partition, and burial support that caught the dive but destroyed footprint persistence. Both were
reverted. The retune teleport is gone (tag `contact-p1a-teleport-cure`, commit `797b7d2`); the 22 m residual is tracked, not fixed.

## Established facts

- The reported height equals the ground height by construction while in contact (`height() = z + give`
  collapses to ground when penetration is uniform). The crate's true state is the unobserved `(z, v)`.
- The `(z, give)` split walks by metres during violent transients (observed −9 m). Nothing restores it.
- Load-preserving retune teleported the reported height by metres (fixed by deletion; springs keep length).
- The high-point touch rule blinds pit floors past half a cell of rim; uniform deep penetration then catapults.
- The lagged damper reference can cancel the spring across the whole bisection bracket (escape at constant v).
- Launch magnitude varies between runs on identical code (3 to 32 m); only bounds are asserted. See P2.
- Damping the sag rate (relative, critical) keeps pick energy and push momentum exact; damping absolute
  velocity breaks both. Do not relitigate without new evidence.

## Hypotheses

- **H1 (shared limit):** the crate problem and the cave problem are the same representational gap — the column
  cannot say which matter is *below* (support, bearing) versus *beside* (confinement, friction) a body, nor
  which surfaces touch. If proven, it guides representation research (P5/P6) instead of accumulating workarounds.
- **H2:** snow slosh speed is a matter-side driver (0.5 m infill in 0.25 s); contact only amplifies.
- **H3 (resolved):** distinguish the physical position from internal coordinates. The split `(z, give)` is
  representational freedom ONLY if every observable — reported height, contact forces, matter loading, energy —
  is invariant under its redecomposition. The current split is not invariant (ease teleported height, ranking
  blinded support, the lagged damper reference cancelled the spring), so the acceptance criterion stands:
  no drift with observable consequences. Any future split must carry an invariance proof, not an assumption.

## Experiment matrix

Same mechanisms throughout; vary mass, stiffness, cohesion, friction, geometry, gravity, timestep, resolution.
No material-specific rules: behaviour follows properties and constitutive laws.

1. Rest on rigid flat ground (equilibrium depth, settle time, no bounce).
2. Rest on deformable material (sink depth vs bearing expectation).
3. Partial support at an edge (tip or bridge, no tunnelling through).
4. Surrounded laterally, unsupported below (shaft: fall, do not hang on walls).
5. Inclined and irregular contact surfaces (slide vs stick, no phantom walls).
6. Burial in loose, cohesive and saturated material (support vs confinement).
7. Footprints after unloading (persistence in damp/cohesive, refill in dry/loose).
8. Snow compaction and recovery under repeated loading.
9. Repeated loading and unloading (no ratchet, no drift accumulation).
10. Long-duration resting contact (gauge walk bounded, walls correct).
11. Multiple interacting objects (shared cells, deterministic outcome).

Each experiment states its physical expectation *before* running, with an independent justification
(literature value, analytical solution, convergence limit). Record timestep (`dt`, `dt/2`, `dt/4`) and
spatial (`dx`, `dx/2`) convergence for every equilibrium and transient claim.

## Acceptance (all required before contact mechanics are declared corrected)

- No spontaneous launches in passive resting configurations.
- No gauge drift; no phantom walls after long rests.
- Footprint, momentum and energy tests preserved with unweakened tolerances.
- Stable equilibrium with appropriate transient response.
- Mechanical energy and momentum accounted (elastic, kinetic, gravitational, dissipated).
- Timestep and spatial convergence demonstrated.
- Deterministic execution on the supported configuration.
- Full 73-scene atlas rerun with updated verdicts.
- Step time measured against the pre-change baseline (2 ms budget holds).

A correction that passes one experiment while invalidating another is rejected until the discrepancy is
understood. Consult unilateral contact, compliant contact, complementarity, contact manifolds and
distributed continuum contact literature before inventing mechanism.

## Falsified paths (do not retry without new evidence)

- **Absolute-velocity damper** (damp the thing's own velocity): breaks pick energy (−30%) and push momentum
  (+10%) on moving ground, which needs ground-following. Fails the suite it was meant to save.
- **Gauge transfer** (fold `give` into `z` each step): freezes falling — with tops near zero, `give_new = −rise`
  exactly cancels the position update. The split is not pure gauge; it carries sub-step penetration dynamics.
- **Burial/uniform touch** (support wherever matter stands over the underside): catches the dive but loads pit
  walls, and the pit refills — damp-sand prints vanish (21 cm and gone vs 40 cm and standing). Two variants
  (grid-scale, body-scale) fail identically, so the threshold is not the issue.
- **Absolute damper part at 0.15 of critical**: 26 m launch, worse than the defect. Absolute damping inside the
  implicit solve destabilises instead of settling; mechanism unclear, do not relitigate by ratio.
- **Relative damper part at 0.15 of critical**: 4/9 tests red and the crate falls through the world (−488 m).
  The lagged reference is unfixable by ratio — bounded or not, it cancels the spring during fast motion.

What survives: retune removal (landed), relative critical damping on the sag rate (exact on moving ground),
the bisection solve itself, and the height-identical-to-ground identity as a diagnostic lens.

## Literature grounding

- Compliant/penalty contact replaces rigid constraints with smooth forces; stiffness then limits step size
  and smoothing can bias impact (affinedrift contact notes). Our spring is this family; the pick test guards
  the impact bias directly.
- MuJoCo formulates soft contact as convex optimisation (Gauss principle): each contact follows a reference
  acceleration `a_ref = −b·v − k·r` with `solref = (timeconstant, damping ratio)`, default damping ratio 1.
  Our damper coefficient is the same ratio-1.0 choice (`2·√(k·m)`), so the formulation is textbook — the defect
  is the *lagged* reference (`spring.z` = last step), where MuJoCo evaluates penetration fresh each solve.
  A correct fix needs a fresh ground-velocity reference, which the column state does not carry (see H1):
  columns store matter positions, not their velocities, so relative motion must be inferred across steps.
- Takeaway: keep the penalty spring + bisection (implicit, stable), fix the reference freshness and the
  support geometry; do not invent new damping laws.

## H1 discriminator result

Pit in bare rock (no loose layers): the crate falls 0.3 m and rests on the pit floor exactly (0.700 m,
zero gauge, exact weight, vz 0). The solver core is sound. Under snow the same geometry dives — so the
pit-trap lives in the loose-layer contact law, which reads only the top layer: buried rock never bears
(`most` goes 1e30 under any film), support follows rim ranking instead of loading, and squeeze-out recedes
the equilibrium the gauge then chases. The column state carries the strata (`rock`, `kind`); the law ignores
them. Fix bearing and support there; the representation question (H1 side-vs-below geometry) stays open for
overhangs and true cavities, which this experiment does not cover.

## Leading hypothesis for P1b

Wall loading refills the print because damp-sand walls lack cohesion in the model — check `bond_pa`/healing
data for sand (A8 direction) before touching support again. If cohesive walls stand under load, burial-style
support may stop breaking footprints, and the pit-trap fix becomes a data change plus side-vs-below geometry
instead of another forcing rule. Verify against avalanche and sandcastle scenes before adopting.

## Probe matrix results (all in `src/matter/tests/zz_probe.rs`, scratch, deleted before merge)

- **exp7 (3000 kg plate on damp sand, press profile):** pristine rule tunnels — z to metres below rock
  while reported height sits at the surface and the sand barely moves. The anchor runs away, not the body.
- **exp8 (single crate, snow slosh vs gauge):** pit dives 0.5→0.05 with rim heave 0.5→0.53, reports riding
  the pit — matter and gauge move together until the floor blinds.
- **exp9 (pit infill, no crate):** fills to ~0.3 and STAYS (static from t=1.75, no ringing, no heave). Matter
  alone is stable — the slosh needs the crate. The instability is coupled, not matter-side.
- **exp10 (single crate on fully sintered snow, bond 254):** WORSE than fresh — launch to 4.3 m, then fall
  with z to −7.1 while height reports 1.13 and rock stays at 1.0. Cohesion is not the lever; brittle fracture
  plus the pit-trap is. Trace: sink → floor blinds → free-fall through own pit → rock plane catches with a
  sustained ~3×-weight spring → ballistic launch → second dive. The 8 m gauge split is a `sag/total`
  division by near-zero as `total` vanishes, not a slow drift; free flight itself is gauge-clean
  (z == height, give 0). Acceptance (no observable drift) stands — the corruption is partial-blind contact.
- **touch=1 (high-point loop replaced by touch 1 for firm cells):** exp10 rests (min z −0.57, max height 1.76
  in the drop-in transient, converges to 1.03, no launch, no tunnel). The dive/launch is the touch rule.
  Cost: footprints regresses (pressed 21 cm, 0 retained vs 40 cm + standing) — concentration lost.
- **Body-following touch** (`touch = 1 − |top − z − give|/reach`, surface-to-underside distance; then with a
  swept window `reach = 0.5dx + |vz|dt`): press phase recovers concentration (40 cm, same as baseline) but
  the 3000 kg plate still tunnels (slower, decelerating −7.2→−4.7, bears 1.75× weight at z −8.8). The plane
  rule lags fast bodies: per-step motion outruns the window, and one plane cannot serve rock cells (sag ~0)
  and sand cells (sag metres) at once. State-dependent touch spirals: blindness → ballistic → faster →
  blinder. touch=1 cannot spiral (state-independent) but cannot concentrate either.
- **High-point 40 cm print vs touch=1 21 cm print:** on flat ground both rules give touch 1 everywhere, so
  the depth difference develops dynamically — high-point ranking is symmetry-breaking (rich-get-richer onto
  fewer cells). Whether the narrow-deep-standing print or the wide-shallow-refilling dent is the physical
  one is UNRESOLVED; the test currently enshrines the narrow one. Do not tune touch to rescue it until the
  symmetry-breaking question and the half-dt matter-rest finding ([11], problem 14) are checked.

## Refined mechanism (two launch paths, one gauge artifact)

1. **Blindness spiral (light bodies):** pit floor drops >half a cell below rim → high-point touch → 0 →
   spring force vanishes → free-fall through own pit → rock-plane slam → sustained multi-weight spring →
   ballistic launch (4 m single-crate, 55 m exp59 class). Matter is a coupled participant (squeeze-out digs
   the pit, infill heaves), not the driver (exp9).
2. **Soft-spring overshoot (heavy bodies):** spring stiffness is stability-capped
   (`0.12(dx/dt)²/max(soft)`, "stiffest spring the matter can follow"), not strength-capped: equilibrium sag
   for the 3 t plate on sand is ~2 m, so it must sink through the rock plane before force balances, then
   rebounds from metres of compression. No bearing-capacity/plastic limit exists; the rock catch arrives too
   deep. Implicit coupling or a bearing-capacity limit is the principled fix (P6-scale numerical methods).
3. **Gauge artifact:** `give = sag/total` → ∞ as `total` → 0 under partial-blind contact. Free flight and full
   contact are gauge-clean. Guard with a clamp as backstop only; the fix is keeping `total` > 0 (engagement).

## Predictions to test next (in order)

1. Swept-window plane-touch with a per-step travel clamp (`|fall_to·dt| ≤ dx/2`, CFL-style for contact) —
   keeps engagement during fast approach without changing rest behavior.
2. `give` clamp as a backstop (small-sag contract already documented on `Thing::height`).
3. Half-dt footprint retention (checks [11] problem 14 interaction before touching the test).
4. Narrow-vs-wide print physics: which displacement field matches damp-sand bearing behavior.
5. Implicit spring coupling / bearing-capacity limit for heavy bodies (P2 press-race work should cover the
   same code; do both together, measuring p95/p99 GPU time against the baseline).

## Candidate verdict (tested, NOT landed — shader reverted to pristine, suite 10+1 green)

Tested all of prediction 1–2 plus an overlap backstop, then reverted. Spec: plane-touch
(`touch = 1 − |top − z − give|/reach`, `reach = 0.5dx + |vz|dt`) + Courant clamp
(`high` clamped to ±0.5dx/dt after the bisection, matching the matter face-speed caps) + overlap backstop
(if plane-touch engages <1% of the footprint while a surface sits above the underside plane, the overlap
is contact — "no interpenetration without contact"; silent whenever the plane rule engages).

- **Falsified: `give` clamp** (`give` to [0, 10dx]). The plane references last step's `give`; clamping it
  saturates the plane while the body keeps moving → mismatch → blindness → 980 cm sink. Removed.
- **exp10 (light crate, sintered): RESTS.** Settles buried on rock (height 1.023, vz → 0, bears = weight
  exactly, snow infills around it). Worst excursion min z −2.34, no launch (was −7.1 + 4.3 m launch).
  Blindness spiral fixed for light bodies; residual: 3 m dive-and-emergence transient, still too deep.
- **exp7 (3000 kg plate): NOT fixed.** Bottoms out at z −9.1 around t 2.6 (decelerating −6 → 0, height steady
  at 1.10), then rebounds at the +6 clamp. Slow catch + clamped rebound = still a hop. Soft-spring
  overshoot needs bearing-capacity/floor semantics (prediction 5), not engagement.
- **Footprints: press phase identical (39–40 cm), retention still red** (−0.08 mound vs +0.2 retained).
  exp12 shows why: pristine digs a narrow pit (floor 0.11, rim 0.6+, perches on rim); the candidate leaves a
  uniform bulb (0.55–0.60, sits in it). exp11 shows retention is dt-driven: candidate at half dt retains
  +0.40. So the retention discrepancy is missing compaction (STATUS #11: no density state, bulb can't lock)
  plus the matter rest defect ([11] problem 14) — not the touch law. Do NOT tune touch to rescue it.
- **Drop-in interpenetration** (crate placed 0.5 into the pack) ejects under pristine, emerges gently under
  the backstop. Overlap backstop kept as a required piece of any plane-touch landing.

Landing is blocked on: (a) heavy-body bearing-capacity semantics, (b) compaction/rest for retention.
Next: land the rest fix first (second agent's problem 14 lane), then re-test candidate retention at full dt;
pursue prediction 5 for heavy bodies alongside P2. No shader change ships from this round.

# Contact-state investigation (P1b+P3, unified)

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

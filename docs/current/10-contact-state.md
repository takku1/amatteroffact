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
- **H3:** the gauge walk is harmless once support is geometric (position follows from support, not vice versa).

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

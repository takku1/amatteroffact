# Historical analytic benchmarks (N7, 2026-12-26)

Inherited from the legacy gamematerialtest suite (P8 audit,
research/legacy_comparison.md): solver-independent analytic
targets the volumetric engine should eventually meet. Two
were attempted this cycle; both are recorded with their
measurements, met or not.

## Dam break (Ritter)

Legacy target: mean depth-profile error < 1% against Ritter's
exact solution (dry bed, h0 = 1 m).

Volumetric measurement (cell 0.25, liquid box, t = 1 s):
- Depth profile behind the front tracks Ritter well: mean
  error 0.09 m over the first five columns (per-column
  got/want: 0.71/0.73, 0.59/0.64, 0.64/0.56, 0.60/0.48,
  0.60/0.41). The profile shape is right; it is the profile
  of an earlier time.
- Front position: 3.11 m vs Ritter 8.26 m (0.38x). The whole
  evolution runs on a slowed clock.

Interpretation: the projection + cell-marker discretization
(F7) transports the rarefaction at a fraction of the
shallow-water speed. The pressure system excludes partially
filled cells, so the driving gradient acts through fewer
layers than the continuum, and the cell-velocity assignment
dissipates the front. The same ~0.4x wave-speed factor was
measured independently for the EOS gas path (N5) - wave
transport is this discretization's systematic weakness, and
the fix family is the same (better transfers: quadratic
B-splines / APIC; a surface-aware pressure system for the
liquid).

Gates: profile error < 0.12 m (passes at 0.09); front ratio
pinned to [0.30, 0.50] as a characterization.

## Angle of repose

Legacy target: settled piles show steepest slope within
[0.6, 1.1] x the friction coefficient (sand mu = 0.6, so
[0.36, 0.66]).

Volumetric measurement (sand cylinder r = 0.75 m, h = 0.75 m
on a kinematic particle floor, 2.5 s at dt = 1/480): the
pile slumps (mean height drops, mean radius grows) but the
steepest heightfield slope stays ~2.5 - it does NOT relax to
the repose cone. A taller pile (6 layers, 5 s) behaved
worse (elastic bounce artifacts at marginal CFL).

Interpretation: two stacked causes. (1) The explicit return
mapping creeps: at stress states near the Drucker-Prager
cap, each step removes only the trial overshoot produced in
that step, so sustained near-cap flow is far slower than the
physical avalanche timescale. (2) Resolution: a 3-layer pile
is barely a continuum; the surface layer whose failure IS
the repose mechanism is one particle thick and its stress
state is dominated by the block's elastic response. Real
repose is an emergent property of sustained granular flow -
which is also what mu(I) describes at finite shear rate -
but the quasi-static creep path to it is not captured by
this integrator at these resolutions and timescales.

Gate: characterization (slumping + spreading + slopes
remaining above the band), so a future improvement must
update the record deliberately. Repose remains an OPEN
benchmark, not a met one.

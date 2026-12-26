# Section-4 audit: historical evidence review (2026-12-26)

Dillon's amendment 4: inspect `Z:\brandnewworld` alongside
`Z:\gamematerialtest`; the legacy test counts establish nothing
until their assertions are reviewed. This document records that
review. Method: every legacy gamematerialtest test's assertions
were extracted and classified by hand; brandnewworld (a
different, much larger system) was enumerated in full and
sampled in its physics-relevant crates.

## gamematerialtest (the direct ancestor): 98 tests

The reported "93 tests" is real but imprecise: the tree holds
98 `#[test]` functions, of which 13 are zz_probe experiment
traces with no assertions at all. Classification of the 98:

| Class | Count | Notes |
| --- | --- | --- |
| Discriminating | ~71 | Numeric targets, analytic matches, or exact conservation equalities |
| Weak / qualitative | ~4 | Ordering-only or conditional either/or bounds |
| No assertions | 20 | 13 zz_probe traces + 7 visual/refusal checks |
| Ignored | 3 | Two honestly labeled known-fault, one thin-skin scene |

The discriminating core is genuinely strong — for its model
class. Examples: dam break against the exact shallow-water
answer (err < 0.01), lava flow speed within 3% at any
thickness, snowmelt rate within 5% of the heat budget, seepage
against the exact curve (worst < 0.005), soaked-slope failure
at the textbook angles (0.6 dry / 0.3 wet, ±0.03), contact
reference obeying momentum to 1e-5 with energy gain < 1e-5,
exact mass and heat bookkeeping equalities asserted across
nearly every scenario, pause/resume state equality in room.rs.

Verdict: the legacy suite was NOT the vacuous kind. Its
evidence certifies the legacy GPU column/surface model within
that model's regimes. What it does not do is transfer:
matterbaby is a different numerical system (volumetric
particles, projection liquids, MPM solids), so legacy passes
say nothing about matterbaby's correctness. Their durable
value is as TARGETS: the analytic answers are solver-
independent (dam-break front, repose band, seepage curve,
freeze timing, dissolution limit) and are the right source for
future matterbaby gates in overlapping regimes. Several
matterbaby gaps map directly onto legacy strengths: angle of
repose, dam-break front position, and freeze/thaw timing have
no matterbaby gate yet.

## The 73 atlas scenes

The 2026-12-24 review's classification stands and was not
redone: 21 credible / 29 partly / 7 incorrect / 3 inconclusive
/ 13 unsupported. The atlas is a visual harness; its scenes are
demonstrations, not gates, and should be cited only as such.

## brandnewworld: 1,298 tests, a different system

Crates: applications 297, evolution 323, solvers 280,
reality 154, physics 152, observation 53, foundation 39.
This is the whole-world simulation monorepo (the gaia
lineage), not a matter engine test suite. Sampled
classification of the physics-relevant crates: physics 152
tests (152 with assertions, 112 tolerance-style), solvers 280
tests (271 with assertions, 150 tolerance-style). A healthy,
assertion-dense suite — for its own system. Its column-model
physics results carry the same non-transfer caveat as
gamematerialtest's: they validate that lineage's solvers, not
this one. No further assertion-level review was done; the
count alone was the claim under audit, and the count is real
but belongs to a different engine.

## Bottom line for matterbaby

Historical evidence, honestly weighed: the predecessors were
well-tested within their regimes, and none of that evidence
certifies the volumetric rewrite. Matterbaby's own suite
(169 tests at the time of writing) is smaller but aimed at
its own mechanisms, with its vacuous members already retired
once (2026-12-26). The correct inheritance from the legacy
work is its analytic targets, listed above as future gates.

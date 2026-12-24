# Corrected-dynamics directive (principal direction, 24 Dec 2026)

**Principle:** physical truth outranks backward compatibility with a bug. Hold the corrected-dynamics line: no tolerance adjustments merely to get green tests. Some tests may be validating a numerical defect rather than matter; distinguish those before MatterBaby becomes Gaia's foundation.

**For each regressed test:** establish the expected result independently of the old implementation; classify the discrepancy (physics, integration, settling time, resolution, measurement, miscalibrated assertion); run timestep and spatial convergence studies; separate transient from equilibrium; change an assertion only with documented mathematical, physical or numerical justification; preserve the original test and measurements in the research record.

If corrected damping exposes another defect, fix that mechanism instead of compensating.

**Verify the damping formulation dimensionally** (effective mass, stiffness, timestep dependence, contact geometry, energy dissipation). It must hold at any timestep, not just 1/120 s.

**Add permanent regression tests:** spontaneous launches, passive contact energy generation, timestep sensitivity, resting equilibrium.

## Priorities

1. Correct and validate contact dynamics, including reconciling the regressed tests.
2. Eliminate the press-pass race with deterministic, conservative accumulation. Evaluate performance; do not blindly serialize.
3. Resolve the z/give gauge drift. One unambiguous physical position for contact, collision, movement and observation.
4. Serial-target CI; determine whether parallel-test failures are contention or a shared-resource defect.
5. Rescue tunnel research as a runnable, reproducible experiment. Gaps, cavities, pressure, flooding, support and collapse emerge from matter and laws. No cave-specific mechanics.
6. Continue arbitrary-arrangement and multiscale research against the optimized baseline.

Keep experimental representations out of the stable engine until they show correctness, convergence and a measured accuracy-versus-cost advantage. Keep verified behavior, numerical invariants, approximate models, known defects and experimental research explicitly distinct.

## Architectural end-state (decided)

MatterBaby becomes an independently maintained, reusable physical simulation library consumed by Gaia through a versioned interface. Gaia keeps no separate copy of the same mechanisms. MatterBaby stays a scientific laboratory; Gaia consumes verified releases.

## Finding classes (six distinct problems, not one cleanup)

120× damping defect; contaminated validation oracle; press-pass concurrency defect; position gauge drift; test-infrastructure contention; interval fragmentation.

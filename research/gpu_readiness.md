# GPU readiness assessment (N8, 2026-12-26)

Verdict: the physics formulation is portable; the current
DATA STRUCTURES are not. A GPU port is a re-implementation of
the storage/transfer layer against the same constitutive
core, not a translation of this code. No GPU code exists in
this repo (capabilities report gpu: Unsupported, honestly).

## What transfers cleanly

- Per-particle constitutive work: the return mapping, EOS,
  damage law, and elastic energy are small fixed-size matrix
  computations (3x3 SVD via Jacobi rotations in svd3) - ideal
  GPU per-thread work, no communication.
- The particle state is a flat record (mass, pos, vel, F, Fp,
  pbar, dmg, material, fractions) - a struct-of-arrays layout
  is a mechanical transformation.
- The kernel stencil is small and fixed (2x2x2 linear today;
  3x3x3 if the quadratic B-spline upgrade lands first - and
  it SHOULD land first, since it is also the fix for the
  N5/N7 wave-transport deficits).

## Blockers, in order of severity

1. **FP64.** Everything is f64. Consumer GPUs (the RTX 4090
   on the dev machine included) run FP64 at 1/64 rate - a
   naive port would be SLOWER than this CPU code. A port
   therefore needs f32 or mixed precision, which changes the
   numerics: every verified gate in the suite (several assert
   at 1e-6..1e-9) must be re-measured, and some (the exact
   budget closures) will not survive f32. Decision required
   before any port: which quantities stay f64 (accumulations,
   totals) and which go f32 (transfers, stress).
2. **HashMap sparse grid.** All grid storage is
   HashMap<VoxelCoord, _> with per-entry heap values. GPU
   needs a hashed or sorted-array grid (e.g. sort particles
   by cell key, build cell ranges by scan) rebuilt per step.
   This is the standard MPM GPU architecture and the bulk of
   the port's work. It also fixes the CPU superlinearity
   noted in research/performance.md.
3. **The pressure CG.** The liquid projection assembles a
   sparse system over full cells with HashMap indexing and
   runs a scalar CG. GPU equivalent: matrix-free CG over the
   sorted cell array (feasible - the operator is a stencil),
   but the current code's per-row Face records and sequential
   convergence checks need rework, and the F12 symmetry
   invariants must be preserved exactly.
4. **Determinism / ordering.** Several paths iterate HashMaps
   (buoyancy cell order affected results measurably in P1 -
   a nondeterministic flake was traced to iteration order).
   GPU scatter uses atomics with nondeterministic summation
   order by default. The suite's exact-equality gates assume
   a fixed order; a GPU backend needs its own gate tolerances
   and cannot share the CPU backend's snapshot-exactness
   claims.
5. **Host round-trips.** Snapshot/restore, totals, and the
   traction integrator read the full state on CPU. A GPU
   backend needs to keep state resident and make totals a
   reduction, or accept a transfer per query.

## Recommended sequence (when GPU work starts)

1. Quadratic B-spline transfers on CPU (fixes N5/N7 wave
   deficits; widens the stencil the GPU port will use).
2. Sorted-array grid on CPU behind the same Backend trait
   (proves the layout, removes HashMap costs, keeps every
   gate green in f64).
3. Precision study: rerun the gate suite with f32 transfers
   on CPU to learn which gates survive - before writing any
   GPU code.
4. GPU constitutive + transfer kernels (wgpu compute; the
   legacy engine's GPU experience is in the gamematerialtest
   tree), CPU fallback retained as the reference oracle.
5. GPU pressure solve last (hardest, and liquids are the
   path Gaia needs least urgently at scale).

Until step 2 lands, "GPU-ready" would be a claim about
intent, not about this codebase.

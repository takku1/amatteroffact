# MatterBaby execution ledger (persistent, single owner as of 25 Dec 2026)

Cycle: inspect → research → select → implement → test → investigate → correct → revalidate → document → commit → next. Reports are checkpoints, not stops.

## Done (with commit)

- Ghost-node grid + projection walls + jv-from-divergence (f1 green @24). [f0f1 green]
- 1/dx claim overturned: KE series, cells=32 PASS @16000, settling-time scaling.
- Traction contact (matter-general Cauchy law) + phenomenological drag deleted.
- Run A–G ownership: grid kinematics + ghost stress + full traction (compact Rc = r + 4dx reaction) + stray filter. f2 green.
- Track-B slice: phase/porosity fields, J-by-phase, cohesion-from-porosity, intrinsic-vs-bulk density split (quartz 2650/poro 0.4).
- f4 granular burial green (light rests, heavy buries, separation 0.207). f5 elastic green (ordering + rebound).
- Docs 26/27/28, STATUS decision rows, lab README ledgers, CI bench wiring (f0/f1/f4/f5 blocking, f2/f3 informational), reviewspec + plan recorded.
- Stiff-EOS f2 rerun (K=2e6, clean hold): PASS, no jacket trace, sinker creeping (timescale, not stall).
- H1 CLOSED: 60000-step f2 sinker settled to floor rest (center 0.080). Timescale confirmed; no jacket stall. (Prior session result, recorded here.)
- P0-a projection run H: SIGN BUG found and fixed (Jacobi source was +rho*div/dt, an anti-projection: f0 velocity x1.83 in one sweep, f1 div 0.63 -> 1.08, then NaN). Bisection: iters=0 PASS (scaffolding inert) -> iters=1 FAIL (solver) -> sign check -> fixed. f0 green with proj isolation (proj:0, transfer exactness 2.78e-19).
- Naive explicit projection REJECTED as drop-in: fights soft-EOS pressure (double-counted volumetric response), agitates settled pool (f1 drift 0.43m, bins skewed, 45% div residual), slows buoyant rise. Booked (proj_acc, PLUS-signed like extra_acc) + wall BC re-clamp (respects BCs, booked to walls). Default fixtures now proj:0 (opt-in via field or MPM_PROJ_ITERS); iters=0 is pure divergence telemetry, byte-identical physics to baseline (verified: current-tree f1 == 9e4223d f1 to the digit).
- Methods correction: off-gate f1 runs (2000 steps) FAIL on baseline too — transient sampling, not regression. True gate is 8000 steps; compare equal physical durations. CI (f0/f1/f4/f5 defaults) green.
- Section B first number (f1-c): nodal force residual a = f/m + g over settled bulk-liquid nodes: mean 1.07 m/s^2 (11% of g), max 25.3 m/s^2 (2.6x g) over 4313 nodes, while bins pass. Local cancellation, not true discrete equilibrium. Pool still seiching (drift 0.39m); settled-pool variant queued.

## Active hypotheses (all provisional until measured)

- H1 (timescale): sinker depth residual is overdamped contact dynamics, not force-balance stall. TEST: 60000-step f2 (running/launched).
- H2 (projection): REFRAMED per overhaul directive. Naive explicit projection rejected (EOS fight, agitation, 45% residual). Next: compatible operators (D/G/M, A = D M^-1 D^T), Augmented-MPM volumetric/deviatoric split, MAC investigation, well-balanced audit. STATUS: redesigning from Section B measurements.
- H3 (NGF): granular needs cooperativity length + critical state; DP alone fails repose/size-effect. STATUS: queued behind H2.
- H4 (torque): traction integral over hull gives torque; needs angular state + arbitrary geometry. STATUS: queued.

## Blocked / deferred (with reason)

- Sinker floor-settling proof: needs H1 long run (in flight).
- Gas phase: declared vocabulary only (GAS_PH warns); needs EOS + compressible path (P0-a side).
- f4 zero-cohesion limit, plastic volume/dilatancy: needs H3.
- Watch3D volumetric backend + telemetry spec: needs P1 production interfaces (bigger than bench; queued).
- Sparse GPU: needs validated reference first (explicitly deferred per plan).

## Run I outcome (f1-c localization, this batch)

- Quartile max residual (domain-height quartiles; pool fills y~0-0.485):
  Q0 [0,.25): 5.20e0 (n=1764); Q1 [.25,.5): 2.53e1 (n=2544);
  Q2: 1.42e1 (n=5, surface sliver); Q3: none.
- Worst imbalance sits in the UPPER pool (free-surface zone): one-sided
  quadrature + missing pressure BC, classic. Lower-half max 5.2 (0.53g) also
  structural, not slosh alone. Diagnostic-only edit verified physics-neutral
  (re-run byte-identical: vmax 0.0451, drift 0.38626, residual 1.072/25.28).
- Next: damped-settle variant (quiescent pool, true-equilibrium number),
  then free-surface pressure-BC investigation.

## Run J outcome (damped-settle f1, MPM_SETTLE_DAMP=0.98, prefix 3000 steps)

- Residual: mean 9.03e-1 (was 1.07), max 1.85e1 (was 2.53e1), n=4362.
  Quartiles: Q0 3.10, Q1 10.4, Q2 surface sliver 18.5 (n=7). Quieter pool
  (div 0.096 vs 0.162) but max still ~1.9g upper-pool: structural, not slosh.
- Gate verdict: f1 FAIL. Upper bins read 55-65% of theory (h=0.156: 846 vs
  1533; h=0.219: 1385 vs 2146) while the free run read 82-89%. Damping
  changed the MEASURED equilibrium -> equilibrium is PATH-DEPENDENT.
- Interpretation (major, feeds state-ownership audit): bin pressures are a
  FOSSIL of transient compression frozen into jv, not a live force balance.
  Free run slammed harder -> more frozen J -> readings closer to theory BY
  LUCK. Damped run froze less -> reads low. Nodal residual (18.5 max) is the
  honest metric; bins pass/fail on frozen history. jv must become live
  volumetric state (or pressure must come from a constraint solve), not an
  unrelaxed history variable. This is the section F audit, now evidence-backed.

## State-ownership audit outcome (this batch)

- Ownership table (code-verified): LIQUID stress reads jv only (F dead but
  evolved); GRANULAR/ELASTIC stress reads det(F) only (jv dead but evolved,
  line 604 ungated). p2g force uses reference volume V0 with Kirchhoff
  stress (consistent). fill() seeds F isotropic + jv=jt analytic (start
  consistent); f1 then drifts off analytic equilibrium (f1-g behavior).
- Gap |jv-det(F)| over 42527 liquid particles at f1 end: mean 1.7e-4, max
  2.6e-3. NO live contradiction in the pool regime — both volumes fossilize
  TOGETHER. Defect = missing relaxation (both owners frozen), not dual
  ownership. Dead-state evolution is waste + confusion; gating deferred
  (no physics change, f0 needs F updated).
- Next: operator-compatibility diagnostic (D/G adjoint mismatch on live pool
  state), then Augmented-MPM volumetric/deviatoric split.

## Operator-compatibility diagnostic outcome (MPM_PROJ2 idempotence probe)

- f1 24/1500, iters=60, double correction: first 3.009->1.766, second
  1.766->1.379. Second pre-div EQUALS first post-div (no new divergence
  introduced); second solve reduces further (22%). Operators are
  COMPATIBLE (monotone convergence); the 45% residual is SLOW JACOBI on
  the masked Dirichlet system, not incompatibility. Needs Krylov/multigrid
  when projection returns (directive section D confirmed).
- Double correction churns the pool violently (residual mean 322, Q3 has
  792 nodes, f1 FAIL): projection+EOS fight is an ENERGY PUMP. Never combine
  explicit EOS pressure with projection — operator split is mandatory, not
  optional. Evidence recorded; probe stays opt-in.
- Ownership gap under churn 8.4e-3 (shear-driven, consistent).
- Next: volumetric/deviatoric split — liquid pressure from constraint solve
  only (no EOS double-count), with grid->particle pressure write-back.

## Split campaign outcome (runs K, L, M + sweeps + full)

| Variant | Result | Mechanism |
|---|---|---|
| K: overwrite, pp=0 init | Instant death | Vacuum collapse before solve responds |
| L: overwrite + EOS init | Dead in 20 steps (1.1e5 m/s) | Write-back erases equilibrium: converged solve finds ~0 correction on a balanced pool, overwrite deletes the init |
| M: SIMPLE-update (pp+=dp) + init, jacobi-60 | Calm, drains -71 Pa/step | Systematic expansion bias +0.016/s perceived; pp halves in ~20 steps |
| M + jacobi-300 | Violent (div 2.9, +11 kPa/step pump) | Converged collocated solve overcorrects noise -> oscillation |
| M full 8000 | NaN (tension blowup) | Drain hits pp<=0, no tension handling, collapse |

- Decisive measurements: seed mean pp 2451.7 Pa (print-label bug fixed: was
  printing the sum); EOS clean-pool signed div +7.9e-4/s (~0, quartiles
  small) vs split +1.58e-2/s (split-INDUCED bias, lower-pool expansion);
  drain matches Poisson gain (rho*dx^2/dt x 0.016 ~= 51 Pa vs -71 observed).
- Uniform ~45% drain at all depths rules out mask-edge dilution. Floor
  appears to fight the drain (bottom bin relatively highest) while the
  interior cavitates -> tension NaN. End state never reaches equilibrium.
- VERDICT: collocated-Jacobi projection cannot carry the pressure in any
  variant (erasure / drain / overcorrection). The formulation is suspect,
  not just the iteration count. Next per directive D: staggered-MAC
  prototype + compatible D/G operators (adjoint-verified), Krylov solvers.
  Split code stays opt-in (MPM_SPLIT) as the future consumer of a
  converged, compatible pressure solve.

## Under-relaxation outcome (MPM_OMEGA, run N)

- pp timeline at full gain was OSCILLATORY-GROWING, not draining: seed 2452
  -> 1700 (100) -> 4456 (200) -> 8290 (300) -> 8774 (500). Growth ~0.25%/
  step, numerical mode ~400 steps. The 20-step "drain" was the first
  downswing. Lagged explicit pp loop rings: textbook.
- MPM_OMEGA=0.3: trajectory bounded 1578-2194 (no growth). Full 8000-step
  run: write-back bias -0.9 Pa/step (was -71), signed div -5.7e-3 (small),
  bottom bin 3843 vs 4598 (84%). SIMPLE loop STABILIZED (keep omega).
- Remaining defect: pool AGITATED (vmax 1.06 vs 0.045 EOS, residual mean 84
  vs 1.07, floor max 8891). Cause: 45%-residual Jacobi feeds SOLVER NOISE
  into pp every step -> noisy forces stir the pool perpetually. Bounded and
  unbiased now, but noisy. Fix = converged smooth solve (CG/staggered per
  directive D), not more damping. Ownership gap 0.06 reflects the churn
  (jv/detF disagree after violent motion) — settles when the pool settles.

## Eroded-mask split: FIRST CONSTRAINT-PRESSURE f1 PASS (run O)

- Hypothesis: fringe div (+0.12 surface sliver vs ~0 bulk) is quadrature
  noise from one-sided support; the solve mistakes it for physics and tilts
  pp. Fix: MPM_ERODE=1 solves only where the 6-stencil is fully supported.
- Result: div source drops 10x (0.078 -> 0.025), signed div +1.1e-4 (~0).
  Bins 77/83/84/90/90/77% (ALL within the 30% gate; bottom-bin artifact
  shared with EOS baseline). vmax 0.049 (EOS 0.045), drift 0.31.
  Residual mean 2.76 (EOS 1.07, same order), max 22 (EOS 25).
  Write-back bias -0.47 Pa/step (negligible). f1 PASS.
- Verdict: volumetric/deviatoric split VALIDATED with SIMPLE-update +
  omega=0.1 + jv-from-pp closure + eroded mask. Standard practice (don't
  solve noise), documented, opt-in. Residual 10% + fringe exclusion are
  the remaining approximations: CG/staggered next for accuracy, then
  f2-split (buoyancy) and f3-split (ledger) revalidation.

## Next actionable

1. Section B: localize f1-c residual by depth/region; damped-settle variant for true-equilibrium number; gate later.
2. State-ownership audit: jv vs det(F) vs particle volume/density consistency (liquid F unused but frozen; granular gaps noted).
3. Compatible pressure operators per overhaul directive (Augmented-MPM split; volumetric/deviatoric; MAC prototype vs collocated).
4. Torque/angular state on the traction integral (needs pressure foundation stable first).
5. P1-a NGF bench (queued behind foundation; no calibration against incorrect pressure).

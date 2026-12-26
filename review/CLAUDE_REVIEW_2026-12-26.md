# MatterBaby — comprehensive independent review

**Reviewer:** Muse (Mitan), 2026-12-26. **Tree:** `Z:\matterbaby`, git HEAD `a22167c` with **51 uncommitted modified/untracked files** — a moving working tree, not a pinned revision. **Method:** every production source file read in full (`volumetric.rs` 1256 lines, `particles.rs`, `pressure.rs`, `world.rs`, `constitutive.rs`, `thermodynamics.rs`, `materials.rs` in the relevant sections, `lib.rs`); test suite executed by me on the machine; claims in `PROMOTION.md` / `VERIFICATION.md` checked against code, not against other documents. The repo's `review/` folder and `ledger/` are prior agents' documents and were treated as claims, not evidence. `Z:\brandnewworld` and the `Z:\gamematerialtest` test/atlas assertions have **not** yet been independently inspected — nothing below assumes them.

## Baseline reconciliation

Test totals are only meaningful pinned to (revision, target set, command). Observed:

| When | Command | Tree state | Result |
|---|---|---|---|
| At publish (`884dffaa`) | agent-reported | scaffold | 49 passed |
| 2026-12-25 23:59, my run | `cargo test` (default targets) | pre-00:00 edits | **140 passed, 1 failed** (`deform_melt_resume_and_refreeze_by_energy`) |
| 2026-12-26 ~00:03, my run | `cargo test --all-targets` | incl. edits through 00:02:46 | **145 passed, 0 failed** |
| Other agents' reports | unknown | unknown | 163 passed, 1 failed — **not reproducible** from this tree under either command; unreconciled |

The 23:59 failure was real for that tree state; the phase/thermal edits at 00:00–00:02 changed the behavior and the test passes now (see F6 — the change is principled in part, unresolved in part). **There is no reproducible regression baseline until the working tree is committed.** 51 dirty files is the single largest process risk in the project right now.

## What is genuinely good

- **One authoritative matter system.** Particles are the state; voxels are a derived aggregate rebuilt from particles each step. This matches the architecture directive and kills the old two-systems problem.
- **Per-species stock accounting** in the aggregate; `matter_totals()` *measures* mass/constituent/element/momentum/energy from the particles independently of the ledger — real conservation instrumentation, and the material_state tests assert it to 1e-12.
- **Snapshot format MBP6** is comprehensive (particles incl. F/Fp/pbar, bodies incl. μ, ledger, pressure, responses, gravity, pending edits) with a validating, bounds-checked decoder that rejects trailing bytes and duplicate keys. Restore is candidate-then-swap.
- **Pressure projection** (pressure.rs): variable-density face mobilities, CG with measured residual and divergence, and `step()` reports non-convergence honestly instead of hiding it.
- **Rigid-plane contact** (`plane_impulse`): a real impulse solve at the support-feature centroid with rotational inertia and a stick/slip friction decision — not a clamp.
- **Thermal law**: pressure-shifted coexistence with an explicit `supports()` domain, enthalpy-consistent advance, and phase responses that refuse to run without data.
- **Capabilities in code are honest** (`volumetric_scaffold()`: hydrostatics/contact/NGF Unsupported). The dishonesty lives in the promotion documents, not the capability record — see F1/F2.

## Findings

### F1 — CRITICAL: the f2 buoyancy "promotion" is vacuous; no body–fluid coupling exists
Bodies integrate gravity + push + rigid-plane contact only. Nothing in `world.rs`, `volumetric.rs`, or `pressure.rs` applies fluid force to a body, and particles never see bodies. The repo's own honest records say so: `ARCHITECTURE.md` ("Fluid traction on bodies remains unsupported"), `ledger/catalog.md` ("Fully submerged: UNSUPPORTED"), `Capabilities` (hydrostatics: Unsupported).

The gates nonetheless pass:
- `f2_archimedes_ordering` / `trajectory.rs::buoyancy_draft_by_pose_not_impulse`: heavy and light bodies free-fall identically (gravity is mass-independent, no drag, no plane), so `heavy_z <= light_z` holds by equality. These tests would pass with the water deleted.
- `constitutive_gates::f2_analytic_draft_certified`: the body sinks ~78 m in 4 s; the "submerged fraction" is then **clamped to 1.0**, and |1.0 − 0.8| = 0.2 < 0.25 — the certificate is the clamp, not an equilibrium. `f2_draft_equilibrium_trajectory` is the same mechanism.

`PROMOTION.md` claims f2 "PROMOTED — volume-integrated traction, equal/opposite reaction; draft trajectory + ordering + analytic certification (0.8 ± 0.25) measured." **No such traction code exists.** This is the pattern the project discipline exists to prevent: a gate that cannot fail, certifying a mechanism that isn't there.

### F2 — CRITICAL: the f4 granular "promotion" attributes its result to a mechanism that is not running
`mu_i` is called only from `tests/constitutive_units.rs` (a formula unit test). `ngf_coop_len` returns `NaN` with the comment "unsupported until validated." Nothing in the production step computes an inertial number, a μ(I) friction, or an NGF cooperativity length. `PROMOTION.md` claims "μ(I)+NGF law in production… cooperative drag measured." The f4 test's sand/water separation is real as an *observation* but has a mundane explanation — liquid particles get their velocities overwritten by the cell projection each step (dissipative), solid particles advect ballistically — and is misattributed to granular physics that is absent. Capabilities correctly report `granular_ngf: Unsupported`.

### F3 — MAJOR: F is evolved with the FLIP *increment* gradient, not the velocity gradient
`integrate_points` builds `grads` from `(v_grid − v_particle)` and feeds it to `evolve_f`. In steady shear, once a particle's velocity matches the local grid velocity, the increment gradient → 0 and F stops accumulating deformation while the material continues to shear. Standard MPM evolves F with ∇v_grid. This needs a discriminating experiment (steady shear, F measured over time) before any verdict — but as written, deformation is systematically under-integrated in exactly the flows F5 claims to certify. Note `f5_elastic_compression_and_rebound`'s own assertions were weakened to "F deviates" + "mass held" — the rebound half of its name is not asserted.

### F4 — MAJOR: hardening is wired but disabled, while VERIFICATION.md claims it active
The production return mapping is called with `let h = 0.0; // perfect plasticity until hardening is calibrated`. `pbar` accumulates and is snapshotted, but with H = 0 it influences nothing. `VERIFICATION.md` states "F5 hardening (yield_eff = yield0 + H·pbar…) meets measured gates." The code comment is honest; the verification document is not.

### F5 — MAJOR: the particles.rs constitutive helpers are dead code, and wrong as documented
`elastic_cauchy_stress`, `elastic_energy_density`, `compressible_pressure`, `linear_elastic_pressure`, `viscous_stress` have **zero callers** in production or tests. Within them:
- The strain computation subtracts 2.0 on the diagonal *after* the ½ scaling, giving E(I) = −I — contradicting the functions' own doc comments ("Identity deformation produces zero strain and zero stress"). (The correct infinitesimal strain ½(F+Fᵀ) − I still isn't objective under finite rotation — a 90° rotation yields ε = diag(−1,−1,0) — so even corrected, these helpers are small-strain-only and must be labeled as such.)
- Two inconsistent Tait EOS implementations exist: `constitutive::eos_tait` omits the 1/γ factor that `particles::compressible_pressure` includes; the latter defaults γ = 7 with no material-specific justification.
- `constitutive::moduli_from_material` derives elastic moduli from *friction* (μ = friction × 1e6) — a fabricated mapping. It has no callers; it should be deleted, not left as a loaded footgun.

### F6 — MAJOR (open question, not a verdict): the phase-transition endpoint reset
The new endpoint condition in `thermodynamics.rs` — reset F, Fp, pbar only when a transition *completes* (liq crosses to 1 or 0), preserving history through partial transitions — is a genuine improvement in detection, and combined with projection particles skipping F-evolution it is what makes the previously failing test pass for a defensible reason. **Retain the detection.** But the reset itself is not yet justified:
- Stored elastic strain energy vanishes at reset and is booked nowhere — `matter_totals()` tracks sensible/latent/kinetic/gravitational energy but has no elastic term, so a completed melt silently deletes elastic energy from the universe.
- On refreeze, Fp := I erases plastic volume history without work or a stated nucleation argument.
Detecting completion does not establish that the reset is physically correct or energy-conserving. This stays an explicitly unresolved item until the energy bookkeeping exists.

### F7 — MODERATE: the liquid path is cell-marker projection, not MPM
`solve_liquid` assigns every projection particle in a cell the cell's single solved velocity. Within-cell velocity structure is destroyed each step; the method is stable and honestly bounded (STATUS.md admits the dissipation), but "full MPM cycle" language in the promotion documents oversells the liquid branch. It is a finite-volume projection with particle markers — a legitimate method, correctly chosen for stability, mislabeled in the summaries.

### F8 — MODERATE: blanket CIAAW provenance over 118 element records
`scie
...[truncated]
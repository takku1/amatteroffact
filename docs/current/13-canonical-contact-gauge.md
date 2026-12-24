# 13. Canonical contact gauge (P1b+P3 plan, paused)

> **Tried since, in a copy, and rejected.** The diagnosis below stands: `z` and `give` drift apart without bound. The fix in
> section 3 keeps the crate swinging for 10 s and fails six tests for things that pass today, while the launch test passes.
> Defining the anchor from last step's sag makes the spring add up past errors, and the damping is too weak for that where
> ground flows. See [12](12-time-steps.md#two-remedies-that-were-tried-and-rejected). The text below is unchanged.

Status: investigation complete, fix designed but NOT implemented. Work paused to avoid
conflicting with the second agent's in-flight contact work. No engine file was changed for
this plan; the only workdir edit is `exp15_gauge_energy_audit` in `src/matter/tests/zz_probe.rs`.

## 1. What was proven and how

All numbers below come from executed probes at `df268eb` (shader) / `76278e7` (tree),
RTX 4090 over Vulkan, rustc 1.100.1, dt 1/120. Scene: 150 kg crate contact-placed at
height 1.00 on 0.5 m snow over 0.5 m rock (`resting_crate_never_leaves_loose_snow` replica).

- The launch test's energy metric mixes gauges: kinetic energy from anchor velocity
  `vz` plus potential energy from underside `height() = metres(z) + give`. Over the first
  2.5 s sampled every 2 steps (`exp15_gauge_energy_audit`), the mixed gauge peaks at
  +268 J while the anchor-consistent gauge (vz with z) peaks at +2 J. The +239 J test
  residual is dominated by gauge mixing, not by created physical energy.
- The anchor gauge is nevertheless NOT physical either. Fine trace (`exp15b.csv`, 10 s):
  the anchor `z` falls to -1.6 (1.6 m under the world floor), `give` grows to +2.18,
  anchor `vz` swings +-1.5 m/s, all while the observable underside `height()` sits still
  at 0.54-0.56. Final rest: z = -0.34, give = +0.88, height = 0.537, bears = weight exactly.
- The underside falls faster than free fall during the early plunge (2.25 m/s at 13 cm of
  penetration vs 1.59 free-fall), consistent with displacement being counted twice: once
  in the anchor integration, once in the sag recomputation (hypothesis, not yet isolated;
  see section 4).
- `give` is supposed to be millimetric spring sag (the test comment says so). 2.18 m is a
  degenerate decomposition, not a spring.

## 2. Root cause: the (z, give) split has a null direction

In `src/matter/src/matter.wgsl`, press pass:

- `b.give` is OVERWRITTEN every pass from memoryless sag bookkeeping
  (`b.give = sag / total`, ~line 1064). It has no dynamics of its own.
- `b.z` is INTEGRATED every pass (`b.z += fall_to*dt + deep + ease_off + ground term`,
  ~line 1096).
- Observable height is DERIVED: `height() = metres(z) + give` (`lib.rs` ~line 160).

So `(z - d, give + d)` leaves height unchanged: a null direction. Nothing in the dynamics
damps motion along it, and the trace shows it random-walking metres. Worse, `give` feeds
back into forces: `spring = vec3(stiff, damp, b.give)` (~line 981) makes last step's give
the `spring.z` reference for the `presses` damper term (~line 874) and the `rock_bearing`
call (~line 1025). The roam therefore steers forces, not just bookkeeping.

## 3. Planned fix: canonical gauge in the writeback (no ABI change)

Keep the `Thing` layout (`lib.rs` untouched). Make the decomposition canonical each pass:

1. Before the `b.give` overwrite (~line 1064), save `give_old = b.give` (thread-local).
2. In the writeback (~line 1092-1099), integrate the ONE physical position, the underside:
   `h_new = metres(b.z) + give_old + fall_to*p.dt + deep + ease_off`.
3. Keep `b.give = sag / total` as the diagnostic sag, then define the anchor from it:
   `b.z = units(h_new - b.give) + ground-tile term`.

Effect: height integrates exactly the physical increments (same D as today, no more, no
less); the anchor can no longer roam because it is defined as height minus sag. The
(z, give) null direction collapses by construction. Forces are then evaluated at the true
position, so trajectories WILL change wherever roam was steering them (snow rests,
deep-sand falls): full re-verification required, but that change is the point.

Explicitly NOT planned: body-side viscous damping (trialled and reverted Dec 2026; it voids
legitimate drop energy indiscriminately, sand press 38 cm -> 7 cm -- note left in shader),
touching `presses`/`rock_bearing` force laws, touching the `Thing` struct or `lib.rs`.

## 4. Open questions the rerun must answer (in order)

1. After canonicalization, rerun `exp15`: anchor must stay within sag of the surface,
   `vz` must match numerical `dh/dt`, no metre excursions. If the underside STILL falls
   faster than free fall, the physical increments themselves double-count matter motion
   (`deep`/`ease_off` vs chip/compaction) -- that becomes the next defect, separate fix.
2. `things` suite: launch residual (mixed gauge) should collapse if `give` goes
   quasi-static; footprints press depths must stay ~38 cm (they measure real drop energy;
   any collapse repeats the damper failure mode and rejects the change).
3. Tracked launch test stays `#[ignore]`d until it passes unmodified (hold-the-line: no
   tolerance or assertion changes without documented physical justification; a gauge
   change to anchor-consistent booking is justified ONLY if the engine fix alone does not
   land it, with the conjugate-variable argument written into the test comment).
4. Full 73-scene atlas at the fix commit: hashes vs `df268eb` baseline (expect thing-scene
   movement, pure-matter scenes bit-identical), surprise flips (expect zero regressions,
   scene 59 stays as-expected), BOOKS clean, p50/p95/p99/max ms/step vs 0.156/1.09/1.23/1.23.
5. Serial CI (`things`, `contacts`, `limits`, `room`, `physics` one target at a time) green
   before commit. Record adapter, backend, driver, toolchain, commit in the report.

## 5. File coordination with the second agent (do not clobber)

- Mine (this lane): `src/matter/src/matter.wgsl` (uncommitted: reverted-damper note only),
  `exp15_gauge_energy_audit` tail hunk in `src/matter/tests/zz_probe.rs`.
- Theirs, DO NOT TOUCH: `src/matter/src/lib.rs` (incl. `loads()`, `Gpu` backend change),
  `src/matter/tests/things.rs` (incl. their hunks and the `#[ignore]`d launch test),
  `src/matter/tests/steps.rs`, `.github/workflows/ci.yml`, `docs/current/11-*`, `12-*`,
  `research/steps/`, `research/water/`, `docs/STATUS.md` (staged).
- Shared scratch: `src/matter/tests/zz_probe.rs` also holds their `exp13`/`exp14`. My hunk
  is appended at the end, no overlap; keep it that way.
- Their in-flight items I know about: buried-rock bears, rank-floor touch, exp13 floor-press
  trace, exp14 launch trace, time-step cause/cost analysis, water research. My canonical-gauge
  change will move thing-scene trajectories, so it should land as one commit AFTER their
  contact work lands, or coordinated with them -- otherwise we chase each other's hashes.

## 6. Standing constraints on this work

- Hold the corrected-dynamics line: no tolerance/assertion changes to green a fix.
- A fix passing one experiment while invalidating another is rejected pending investigation.
- Dissipation must live in the matter response with a ledger entry, never voided body-side.
- MatterBaby stays an independently maintained library; no Gaia-side copies of mechanisms.
- Scratch probes stay out of the deliverable (`zz_probe.rs` header: deleted before merge).

# HANDOFF.md — Current Checkpoint and Next Implementation Actions
## Revised: 2026-12-25 (revision 98e1531)

This document captures the current state of MatterBaby engine development and specifies the next concrete implementation actions. It should be read in conjunction with:
- **LAND_EVENTS.md** — Environmental phenomena as validation catalog
- **CAPABILITIES.md** — Implemented/unsupported mechanisms table
- **DEPENDENCIES.md** — P0–P8 dependency framework and priority ordering

---

## Current Development Checkpoint

**Revision:** 98e1531 (main branch, pushed to GitHub)
**Date:** 2026-12-25
**Engine state:** 128 passing checks (reported by `cargo test --no-fail-fast`)
**Files modified:** 34 files including `LAND_EVENTS.md`, `CAPABILITIES.md`, `DEPENDENCIES.md`, `phenomenon.md`, source files

### What's Been Completed (Since Earlier Sessions)

| Item | Status |
|---|---|
| LAND_EVENTS.md revision | ✅ Rewritten with inverted matrix philosophy |
| CAPABILITIES.md | ✅ New: mechanism status table |
| DEPENDENCIES.md | ✅ New: P0–P8 dependency framework |
| phenomenon.md | ✅ Updated to match new document structure |
| Gap analysis claims | ✅ Reconciled against current source |
| Outdated claims corrected | ✅ Latent heat, phase kinetics, heat capacity, material identity, hydrostatics |
| Duplicate phenomena removal | ✅ Lava dome collapse / volcanic eruption duplicate removed |
| Dimension separation | ✅ 4+ physical dimensions established (not phenomenon-specific) |

### What Remains From Previous State

| Item | Status |
|---|---|
| 128 passing tests | ⚠ Reported; actual count may vary |
| `silicate.intact` without E/nu | ❌ Single highest-priority gap |
| General body contact | ❌ Only explicit rigid plane |
| Two-phase phase interface | ⚠ Relaxation model works; no interface |
| Chemical transformations | ❌ Not started |
| Multiscale execution | ⚠ Scaling not benchmarked |

---

## Immediate Next Actions (Next 2-4 Weeks)

### Week 1: Material Property Fix (P2 Unblock)

**Task:** Add `young_modulus` and `poisson_ratio` to rock material definitions

**Target files:**
- `src/materials.rs` — `earth_db()` function, `silicate.intact` (wire_id 6) and related definitions
- Verification: `cargo test --test material_state` should pass with stress computation

**Specific changes needed:**
1. `silicate.intact` (wire_id 6): add `young_modulus: 50e9 Pa` and `poisson_ratio: 0.25` (typical crustal rock values)
2. `silicate.weathered` (wire_id 7): same properties, possibly different values
3. `silicate.fractured` (wire_id 8): same
4. `silicate.weak` (wire_id 9): same
5. Consider whether `quartz.loose-fine` properties should be updated (currently has small-strain estimate: E=200ksf≈9.576 MPa, ν=0.25 — but this is 4 orders of magnitude too small for crustal rock)

**Verification:** After changes, drop a `silicate.intact` block and verify elastic stress computation matches analytical solution (σ = λ(tr ε)I + 2με).

**Dependencies unblocked:** This enables P2 (continuum mechanics), which is the dependency for P3, P5, P7.

---

### Week 2: General Body Contact (P3 Minimal)

**Task:** Generalize contact from explicit rigid plane to general body-to-body contact

**Target files:**
- `src/backends/volumetric.rs` — contact kernel generalization
- `src/backends/legacy.rs` — if contact code exists there
- `src/world.rs` — body setup for contact experiments

**Specific changes needed:**
1. Replace single "explicit rigid plane with one supporting-feature centroid" with general contact kernel
2. Implement per-feature support (each body can have multiple contact features)
3. Implement Coulomb friction with configurable μ
4. Implement configurable restitution e (currently zero)
5. Implement angular impulse r×J transfer for off-center impacts
6. Keep rigid plane as valid test case (regression)

**Verification:** 
- Stacked body drop (two bodies, top one falls onto bottom one)
- Off-center collision with spin transfer
- Comparison against physical drop videos

**Dependencies unblocked:** Enables P3 fully, which is dependency for P5 (fracture) and many environmental phenomena.

**Estimated effort:** 2–3 weeks for contact kernel + friction model + impulse transfer; 1 week for validation experiments.

---

### Week 3: Fracture and Damage (P5 Skeleton)

**Task:** Implement minimal damage variable + crack propagation

**Target files:**
- `src/materials.rs` — damage variable per material point
- `src/backends/volumetric.rs` — damage evolution and stress disable
- `tests/custom_materials.rs` — new test for fracture

**Specific changes needed:**
1. Add `damage` field (0.0 = pristine, 1.0 = fully failed) to point state
2. Implement damage evolution: Ḋ = f(σ, D, ε_eq) — simple form: damage accumulates with equivalent strain
3. When D ≥ D_critical, disable elastic stress (mark point as "failed")
4. Implement simple crack propagation criterion (max principal stress exceeds threshold)
5. Add test: impact test with visible crack and fragment separation

**Verification:** Impact test with `silicate.intact` block shows crack initiation, fragment count, momentum conservation.

**Dependencies unblocked:** Requires P2 (elastic stress) and P3 (contact at rigid plane level). This is the mechanism that enables rock fragmentation, crater formation, fault slip.

**Estimated effort:** 1–2 weeks for damage model + crack criterion + test; 1 week for validation.

---

### Week 4: Two-Phase Phase Interface (P6 Minimal)

**Task:** Implement moving interface traction between phases

**Target files:**
- `src/thermodynamics.rs` — phase interface traction law
- `src/backends/volumetric.rs` — two-phase coupling
- Existing relaxation model extension

**Specific changes needed:**
1. Extend relaxation model to include spatial phase interface
2. Implement vaporization/boiling criterion (pressure below vapor pressure + temperature above saturation)
3. Add latent heat release/absorption at interface
4. Basic two-phase relative velocity (optional, can be deferred)
5. Validation: controlled solidification/melting with latent energy measurement

**Verification:** Heat `silicate.melt` or cool `h2o.bulk`/`h2o.sintered` and measure phase fraction vs time, enthalpy, temperature plateau matching expected latent heat behavior.

**Dependencies unblocked:** Requires P1 (thermodynamics + phase fractions + relaxation model). Current relaxation model is validated; this extends it with spatial interface.

**Estimated effort:** 1–2 weeks for interface model + latent heat coupling + validation; 1 week for tests.

---

## Quarter Roadmap (P0–P8 Priorities)

| Quarter | Primary Goal | Dependent Mechanisms | Success Criteria |
|---|---|---|---|
| **Q1 (Jan 2027)** | P2: Material E/nu + elastic stress | P0 ✅ | `silicate.intact` computes stress; test passes |
| **Q2 (Apr 2027)** | P3: General body contact | P2 (in Q1) | Stacked body drop; off-center with spin |
| **Q3 (Jul 2027)** | P5: Fracture + damage skeleton | P2 (Q1) + P3 (Q2) | Impact test: crack + fragments + momentum |
| **Q4 (Oct 2027)** | P6: Two-phase interface | P1 (partially) | Melting/freezing with latent energy |
| **Q1 2028** | P7: Chemical transformations skeleton | P1 + P6 (partial) | Simple oxidation test with heat release |
| **Q2 2028** | P4: Diffusion enhancement | P1 + advection | Passive scalar advection-diffusion test |
| **Q3 2028** | P8: Multiscale execution | All above | Million-element performance benchmark |

**Note:** Quarters are targets; actual timing depends on code complexity and validation rigor. Some mechanisms can overlap (e.g., Q2 and Q3 can start once P2 minimal is confirmed).

---

## Validation Hierarchy (Per Mechanism)

Each mechanism must pass these validation tiers, in order:

| Tier |Requirement | Must Pass Before |
|---|---|---|
| **T0: Compilation** | Code compiles without panic | Always (prerequisite) |
| **T1: Conservation** | Mechanism conserves mass/momentum/energy | T0 |
| **T2: Acceptance test** | At least one quantitative test passes | T1 |
| **T3: Reproducibility** | Test passes on repeated runs (3/3) | T2 |
| **T4: Cross-validation** | Test passes with different parameters/h-configurations | T3 |

**Mechanisms failing T2 are "unsupported" per CAPABILITIES.md, even if code compiles.** This is the definitive gate.

---

## Known Issues and Workarounds

| Issue | Workaround | Permanent Fix |
|---|---|---|
| `silicate.intact` has no E/nu | Use `quartz.loose-fine` for elastic stress tests (has small-strain E/nu) | Add E/nu to all rock definitions (immediate next action) |
| Missing heat capacity → refusal | Provide heat capacity fact or accept water proxy | Add material-specific heat capacity (part of P1 improvement) |
| Rigid plane only for contact | Use plane as baseline; document general contact as future work | General body contact (Week 2 task) |
| Latent heat relaxation no spatial coupling | Use relaxation model for fraction vs time tests; defer phase interface | Two-phase interface (Week 4 task) |
| No granular collapse | Use `quartz.loose-fine` with friction for semi-granular tests | Granular contact network (part of P3+P5) |

---

## How to Use This Document

**For contributors:**
1. Read **DEPENDENCIES.md** to understand mechanism dependencies
2. Read **CAPABILITIES.md** for current status of each mechanism
3. Start with highest-priority unblocked mechanism (currently: P2 material properties)
4. Ensure any new mechanism passes T0→T2 validation hierarchy
5. Record governing equations and scientific provenance (no undocumented mechanisms)

**For maintainers:**
1. Keep this document in sync with source code changes
2. Update mechanism status in CAPABILITIES.md when implementing/fixing
3. Update dependency minimal satisfaction in DEPENDENCIES.md
4. Ensure LAND_EVENTS.md remains consistent as environmental validation catalog
5. Run the validation hierarchy (T0→T2) for any new mechanism before marking supported

**For users:**
1. LAND_EVENTS.md describes what environmental phenomena can be validated (not what the engine currently does)
2. CAPABILITIES.md describes what the engine can currently do (implemented + verified)
3. DEPENDENCIES.md describes the roadmap (what will be implemented and in what order)
4. The engine's capabilities are growing — check the latest revision for current status

---

## Philosophy Recap (From User Review)

> "The objective is not to teach MatterBaby how to create 155 phenomena.
> The objective is to teach MatterBaby how matter behaves so those phenomena can emerge without the engine knowing their names."

**This handoff embodies that philosophy:** We are not implementing 155 features. We are implementing 8 foundational physical mechanisms (P0–P8) whose interactions can produce those phenomena. The dependency framework ensures we build the right things in the right order, and the validation hierarchy ensures everything is quantitatively verified.

**Do not stop at documentation.** Continue implementing, testing, diagnosing and correcting the highest-priority unblocked mechanisms.

---
*This document is a living checkpoint. It should be updated whenever:
- A new mechanism is implemented (add to CAPABILITIES.md, update DEPENDENCIES.md)
- A validation test is added or changed
- Dependency priorities are re-evaluated
- The roadmap is reprioritized*

Current revision: 98e1531, 2026-12-25*
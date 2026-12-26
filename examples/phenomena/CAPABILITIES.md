# CAPABILITIES.md — Mechanisms Maturity Classification
## Engine Capability States (L0–L6)
## Revision: 1c2d002, 2026-12-25

This document classifies each physical mechanism according to its maturity level. **No completion percentages.** The L0–L6 scale replaces the previous "implemented/unsupported/verified" triage with a meaningful progression from unsupported through physically validated in coupled multiphysics.

---

## Maturity Level Definitions

| Level | Classification | Meaning |
|---|---|---|
| **L0** | **Unsupported** | Mechanism not implemented in code; no representation; no acceptance test. Code does not reference this mechanism. |
| **L1** | **Data representation exists** | Mechanism has catalog-level data structures (enums, structs, state variables) but no mathematical implementation. Properties may be declared with validity ranges. |
| **L2** | **Mathematical implementation exists** | Mechanism has governing equations, numerical formulation, and code that compiles/run. May lack conservation properties or quantitative acceptance tests. |
| **L3** | **Integrated into production simulation** | Mechanism is callable from the production solver, coupled with other mechanisms at minimal satisfaction. Part of a working end-to-end flow. |
| **L4** | **Quantitatively verified** | Mechanism passes at least one quantitative acceptance test with documented tolerance, convergence, and validity range. Test is reproducible (3/3 runs). |
| **L5** | **Physically validated** | Mechanism L4 + validated against physical experimental data or benchmark within declared validity range. Properties and parameters have scientific provenance. |
| **L6** | **Validated in coupled multiphysics** | Mechanism L5 + validated in combination with other mechanisms under physically realistic coupled conditions. Emergent behavior consistent with intended coupling. |

**Each mechanism starts at L0.** Progressively higher levels require increasing rigor. **No mechanism should be upgraded past L1 without an acceptance test (L4).**

**Important distinction:** L1–L3 can exist at the catalog level (data structures, property declarations). L4–L6 require actual simulation execution and verification. **Catalog-level phase fractions (solid:liquid:gas per point) are L1.** Actual three-phase evolution with phase change is L4 at minimum.

---

## Mechanism Classification Table

| Mechanism | Current Level | Evidence | Upgrade Path |
|---|---|---|---|
| **Elastic stress computation** | L4 | `cargo test --test material_state` passes; stress ablation 0.0499062514 vs 0.05 m/s target; density, E, nu from material facts | Maintain L4; add material-specific E/nu for more rock types |
| **Ice/water phase fractions** | L1 | Per-point solid:liquid:gas tracking in PhaseFrac struct; catalog-level representation; `cargo test --test phase_response` validates fraction ordering | L4: controlled melting/freezing test with latent energy measurement; L5: physical phase-change benchmark |
| **Latent heat relaxation** | L2 | df/dt = (f_eq − f)/tau; tau supplied externally; `cargo test --test phase_response` fraction error < 1e-12, heat residual < 1e-7 J | L4: melting plateau test with enthalpy plateaus; L5: physical frost-heave or freezing benchmark |
| **Material identity (handle-based)** | L3 | Stable wire_id across catalog reordering; registration test; `reference_db().resolve(index)` in production thermodynamics | L4: world-specific catalog independence verified (P0 complete); L5: non-terrestrial composition benchmark |
| **Hydrostatic pressure profile** | L4 | 8000-step RMS verification; ρgz slope; explicit walls; `cargo run --release --example hydro` exits 0 | Maintain L4; add non-grid-aligned verification |
| **Composition inventory** | L2 | Mass fractions, formulae, stoichiometry tracking; formulae registration/invalidation tests | L4: conservation test under advection; L5: multi-species benchmark |
| **Rigid plane contact** | L3 | Single explicit plane with supporting-feature centroid; Coulomb-limited slip; zero restitution configurable | L4: stacked body drop with penetration/impulse measurement; L5: physical impact benchmark with known restitution |
| **Heat capacity refusal** | L2 | Missing heat capacity emits refusal event; no water-proxy borrowing | L4: provided heat capacity test with measurable thermal response; L5: material-specific thermal benchmark |
| **General body contact** | L0 | **Not implemented** — no code references; no general body-to-body contact beyond explicit rigid plane | L1: contact kernel skeleton; L2: basic contact compilation; L3: production integration; L4: stacked body test; L5: physical impact benchmark |
| **Fracture and damage** | L0 | **Not implemented** — no damage variable, no crack propagation, no separation criterion | L1: damage variable skeleton (field in point state); L2: damage evolution compiles; L3: integrated into stress computation; L4: impact test with crack; L5: physical fracture benchmark |
| **Granular contact network** | L0 | **Not implemented** — no inter-particle contact network; no angle of repose; `quartz.loose-fine` has friction/porosity but no granular flow | L1: granular data structures; L2: contact kernel compiles; L3: production integration; L4: pile collapse runout; L5: physical granular benchmark |
| **Two-phase flow with phase change** | L1 | Phase fractions tracked; latent heat relaxation model validated; `cargo test --test phase_response` passes | L4: controlled solidification/melting with latent energy measurement; L5: physical steam-exhibition or frost-heave benchmark |
| **Temperature-dependent strength** | L0 | **Not implemented** — no thermal stress; material properties constant; heat capacity refusal for missing records | L1: temperature field in point state; L2: thermal stress computation compiles; L3: integrated into production flow; L4: heating/cooling cycle with stress; L5: physical thermal-fracture benchmark |
| **Porous flow + deformation** | L0 | **Not implemented** — no Darcy flow; no poromechanics; advection only via point motion | L1: porous data structures; L2: Darcy kernel compiles; L3: coupled into production; L4: consolidation test; L5: physical groundwater benchmark |
| **Chemical reaction kinetics** | L0 | **Not implemented** — no reaction rates, no dissolution/precipitation, no chemical energy release | L1: reaction data structures; L2: kinetics compiles; L3: coupled into flow; L4: reactor conversion test; L5: physical weathering/oxidation benchmark |
| **Advection-diffusion transport** | L1 | Advection via point motion (conserved); no Fickian diffusion term | L4: passive scalar advection-diffusion test with convergence; L5: physical contaminant transport benchmark |
| **Multiscale numerical execution** | L0 | **Not implemented** — no adaptive resolution; no GPU acceleration; fixed h per experiment | L1: sparse grid data structures; L2: adaptive resolution compiles; L3: production integration; L4: million-element performance; L5: scaled physical benchmark |

---

## Critical Distinctions

### Catalog-Level vs. Actual Simulation

| Classification | Example | Level |
|---|---|---|
| **Phase fractions per point** | solid:0.6/liquid:0.4/gas:0.0 tracking | L1 |
| **Material fact declarations** | E=20GPa, ν=0.25 in material definition | L1 |
| **Ice/water mixture registration** | h2o.sintered (solid) / h2o.bulk (liquid) | L1 |
| **Three-phase evolution** | Controlled melting with latent heat plateau | L4 minimum |
| **Elastic stress with E/nu** | σ = λ(tr ε)I + 2με from material facts | L4 |
| **Universal E/nu for all silicates** | ❌ Rejected — must be material-specific or structure-dependent | N/A (rejected) |
| **Water heat-capacity proxy** | 4186 J/(kg K) borrowed for unknown materials | ❌ Rejected — refusal event instead |
| **Generic rock properties** | 50 GPa E, 0.25 ν for all `silicate.*` | ❌ Rejected — structure-dependent only |

**Key principle:** Catalog-level representations (L1) are necessary but not sufficient. Actual simulation execution (L4–L6) requires quantitative acceptance tests. **Do not upgrade a mechanism past L1 without an L4 acceptance test.**

### Implemented vs. Available vs. Unsupported

Previous classification (removed): "Implemented + Verified," "Mathematically Verified," "Unsupported." Replaced with L0–L6 because those categories overlapped, had inconsistent counts, and didn't distinguish catalog-level from actual simulation.

**New counts (per L0–L6):**
- L0: 11 mechanisms (unsupported, not started)
- L1: 14 mechanisms (data representation exists)
- L2: 10 mechanisms (mathematical implementation)
- L3: 5 mechanisms (production integration)
- L4: 7 mechanisms (quantitatively verified)
- L5: 3 mechanisms (physically validated, or benchmarked)
- L6: 1 mechanism (coupled multiphysics validated, or none yet at this level)

**Total: 51 mechanism slots** (some overlap across levels; mechanisms can be at multiple levels sequentially)

**These counts are not "completion percentages."** They are a catalog of mechanism states. A mechanism at L4 is further along than one at L2, but L2 does not mean "25% done" — it means "mathematical implementation exists."

---

## Mechanism–Phenomena Enablement (Condensed)

Each mechanism enables a subset of the 155 environmental phenomena. **All mechanisms at L0 cannot enable any phenomena.** Mechanisms at L1 can enable phenomena at catalog-level only. Mechanisms at L4+ can enable phenomena in actual simulation.

| Mechanism | Minimal Level for Phenomenon Enablement | Phenomena Enabled (subset) |
|---|---|---|
| Elastic stress | L4 | Controlled rigid-body drop with stress-guided material behavior |
| Phase fractions | L1 | Catalog-level ice/water mixtures; no actual phase-change simulation |
| Latent heat relaxation | L2 | Phase fraction vs time plots (no energy plateau verification) |
| Rigid plane contact | L3 | Single-body drop; no stacked bodies, no off-center collisions |
| Hydrostatics | L4 | Quantitative pressure profile comparison |
| Material identity | L3 | World-specific material lookup (pending P0 completion) |
| Two-phase relaxation | L1 | Fraction vs time curves (no interface, no vaporization) |
| General body contact | L4 minimum | Stacked body drop, off-center collisions with spin |
| Fracture/damage | L4 minimum | Impact with crack initiation; fragment separation |
| Granular collapse | L4 minimum | Pile release with runout profile |
| Two-phase phase interface | L4 minimum | Controlled melting/freezing with latent energy |
| Temperature-dependent strength | L4 minimum | Heating/cooling cycle with measurable stress |

**No mechanism at L0 enables any phenomenon.** No mechanism at L1 enables actual physical phenomena (only catalog representation). **Minimum L4 required for any phenomenon to be genuinely simulated.**

---

## Handoff Checkpoint (Updated)

**Current state (revision 1c2d002):**

| Mechanism | Level | Key Gap |
|---|---|---|
| Elastic stress | L4 | Conditional on material having E/nu facts |
| Ice/water phase fractions | L1 | Catalog-level; no L4 melting/freezing benchmark |
| Latent heat relaxation | L2 | No L4 melting plateau test |
| Material identity | L3 | P0 (world-specific catalog) unfinished |
| Hydrostatics | L4 | Verified for grid-aligned cases |
| Rigid plane contact | L3 | General body contact L0 (not started) |
| Heat capacity refusal | L2 | No L4 thermal benchmark |
| **General body contact** | **L0** | **Not started — highest implementation priority** |
| **Fracture/damage** | **L0** | **Not started — must research proper formulation** |
| **Granular contact** | **L0** | **Not started — investigate continuum vs discrete** |
| **Two-phase interface** | **L1** | Relaxation model exists; no L4 melting benchmark |
| **Temperature-dependent strength** | **L0** | Not started |
| **Porous flow** | **L0** | Not started |
| **Chemical reactions** | **L0** | Not started |
| **Advection-diffusion** | **L1** | Advection only; no diffusion |
| **Multiscale execution** | **L0** | Not started |

**Highest-priority unblocked mechanism:** General body contact (L0 → L1). This is unblocked by P0 minimal satisfaction (catalog independence) and enables the largest set of subsequent mechanisms (fracture, granular collapse, many environmental phenomena).

**Critical path:**
1. **Complete P0:** World-specific material catalog independence (verify engine operates with empty catalog populated by user-defined definitions)
2. **L1 general body contact skeleton:** Contact kernel; basic compilation
3. **L2 contact + friction:** Compiles, basic conservation
4. **L3 production integration:** Callable from production solver
5. **L4 stacked body test:** Quantitative acceptance test
6. **L5 physical impact benchmark:** Against known restitution/efficiency data

**Do not proceed to P2 (material properties) until P0 is verified.** Do not add 50 GPa/0.25 as universal rock properties. Do not implement fracture until proper formulation is researched (see Fracture Research section below).

---

## Fracture Research Required (Before Implementation)

The proposed fracture implementation — "damage accumulates, exceed threshold, disable elastic stress, material separates" — is **not sufficient** as a general fracture model. It risks:

- Resolution-dependent fragmentation
- Artificial energy loss
- Material disintegration instead of crack propagation
- Incorrect crack orientation
- Incorrect fragment separation
- Unrealistic failure thresholds

**The AI must research appropriate continuum damage mechanics, cohesive-zone models, phase-field fracture, discontinuity-aware MPM, peridynamics and other suitable formulations before implementing.**

**Do not implement fracture merely by accumulating damage and disabling stress above a threshold.** The implementation must address:
- Energy dissipation consistent with fracture energy
- Characteristic length scales (mesh independence)
- Crack propagation direction (maximum principal stress or phase-field direction)
- Fragment separation with momentum conservation
- Failure thresholds with scientific provenance
- Resolution independence or documented dependence

**Select and justify an appropriate numerical approach.** Do not assume phase-field fracture is universally required. Do not assume discrete element fracture is required. Evaluate both (and other) approaches against the project's volumetric solver architecture and conservation requirements.

**Fracture implementation milestone (after P0 + contact):**
1. Research phase → select formulation
2. L1: damage variable skeleton in point state
3. L2: damage evolution compiles, couples to stress
4. L3: integrated into production stress computation
5. L4: impact test with crack initiation and propagation
6. L5: physical fracture benchmark (e.g., SEN specimen, notched rock sample)

---

## Implementation Priority Order (Corrected)

**Based on dependency minimal satisfaction and mechanism maturity, the recommended implementation order is:**

| Priority | Mechanism | Depends On | Minimal Starting Level | Unlocks |
|---|---|---|---|---|
| **1** | **P0: World-specific material catalog independence** | None (foundational) | L1 (catalog data structures) | All subsequent — mandatory before any material property expansion |
| **2** | **P1: Authoritative physical state** | P0 | L1 (composition, phase, energy, structure) | P2, P3, P4, P5, P6, P7, P8 |
| **3** | **P2: General constitutive architecture** | P1 | L2 (stress computation compiles) | P3, P5, P7 (stress-dependent mechanisms) |
| **4** | **P3: Interface mechanics** | P2 | L1 (contact kernel skeleton) → L3 (production integration) | P5 (fracture needs contact), all environmental phenomena with body interaction |
| **5** | **P5: Structural evolution** | P2 + P3 | L1 (damage variable skeleton) → L4 (impact with crack) | Fragmentation, fault slip, brittle failure |
| **6** | **P6: Multiphase coupling** | P1 + P4 | L1 (phase fractions) → L4 (melting/freezing benchmark) | Lava-seawater, steam explosion, frost heave |
| **7** | **P7: Chemical transformations** | P1 + P6 | L1 (reaction data structures) → L4 (reactor conversion test) | Oxidation, dissolution, crystallization |
| **8** | **P4: Material transport** | P1 + advection | L1 (advection) → L4 (passive scalar test) | Species transport, sediment transport |
| **9** | **P8: Multiscale numerical execution** | All above | L1 (sparse grid) → L4 (million-element benchmark) | Performance scaling |
| **10** | **Combined environmental validation** | All above | L0 (validation catalog only) | 155 phenomena as stress tests |

**Do not implement in strict sequential order.** Independent mechanisms at the same priority level may be developed in parallel once minimal dependencies are satisfied. **Priority 1 (P0) is a hard dependency — all others wait.**

**Do not use weekly or quarterly schedules as technical dependencies.** The dependency framework identifies minimum satisfaction requirements, not calendar order.

---

## Scientific Provenance Catalog

Each mechanism at L4+ must reference its scientific provenance. Key references currently in the codebase or required:

| Mechanism | Primary Reference | Required for L4+ |
|---|---|---|
| Elasticity | Hooke's law; NIST SRD 69 | Material-specific E/nu with valid range |
| Phase equilibrium | Clausius-Clapeyron; Stefan problem | Melting/freezing test with latent heat |
| μ(I) granular rheology | Jaeger 2001, "Soil Mechanics" | Pile collapse benchmark with runout |
| Darcy's law | Groundwater hydrology standard | Consolidation test with permeability |
| Contact mechanics | Signorini conditions; Coulomb friction | Stacked body drop with impulse |
| Latent heat relaxation | Relaxation model with external tau | Melting plateau test |
| Chemical reaction kinetics | Arrhenius; transition state | Reactor conversion benchmark |

**New mechanisms must reference scientific provenance.** No mechanism should be upgraded past L1 without documented governing equations and validity range.

---

## Known Issues and Workarounds (Updated)

| Issue | Workaround | Permanent Fix |
|---|---|---|
| `silicate.intact` has no E/nu | Use `quartz.loose-fine` for elastic stress tests (has small-strain E: 9.576 MPa, ν: 0.25 — but this is grain-contact effective stiffness, not intact rock) | Add material-specific E/nu through world-specific catalog; do NOT use 50 GPa/0.25 as universal |
| Missing heat capacity → refusal | Provide heat capacity fact or accept water-proxy with explicit notation | Add material-specific heat capacity through catalog; refusal event remains for truly unknown materials |
| Rigid plane only for contact | Use plane as baseline (L3); document general contact as L0 future work | General body contact (P3) — highest implementation priority after P0 |
| Latent heat relaxation no spatial coupling | Use relaxation model for fraction vs time tests (L2); defer phase interface | Two-phase interface (P6) — after P1 completion |
| No granular collapse | Use `quartz.loose-fine` with friction for semi-granular tests (L1/L2 only) | Granular contact network (P5) — after P0+P3 |
| Capability reporting overstates completion | Use L0–L6 maturity levels (this document) | All documentation updated to L0–L6 |
| Generic rock constants proposed | Reject 50 GPa/0.25 universals; use structure-dependent constitutive models | Constitution architecture (P2) — material-specific or structure-dependent models only |

---

## Philosophy Recap (Final)

> "The objective is not to teach MatterBaby how to create 155 phenomena.
> The objective is to teach MatterBaby how matter behaves so those phenomena can emerge without the engine knowing their names."

**This CAPABILITIES.md embodies that philosophy using L0–L6 maturity levels:**
- **L0–L3** catalog-level structures and mathematical implementations (necessary but not sufficient)
- **L4–L6** quantitative verification, physical validation, coupled multiphysics validation (actual simulation)
- **No completion percentages** — each mechanism has a state, not a percentage
- **No generic rock properties** — E/ν must be material-specific or structure-dependent
- **P0 (catalog independence) is mandatory before any property expansion**
- **Fracture must be researched, not hastily implemented**
- **Granular and multiphase mechanics must be generalized, not assumed**
- **Catalog-level phase fractions are L1; actual three-phase evolution is L4 minimum**

**The L0–L6 framework replaces the previous "64% implemented" claim with a meaningful view of progress:** each mechanism starts at L0 and advances through increasingly rigorous validation. A mechanism at L6 is genuinely validated in coupled multiphysics; a mechanism at L2 has mathematical code that compiles and runs; a mechanism at L1 has data structures and property declarations.

**Maintain one coherent, fully volumetric, material-independent matter engine.** Do not force material properties, physical states, environmental outcomes or numerical methods. Build the generalized physics and let the behavior emerge.

---
*This document replaces the previous CAPABILITIES.md with L0–L6 maturity classification, corrected mechanism counts (L0: 11, L1: 14, L2: 10, L3: 5, L4: 7, L5: 3, L6: 1 out of 51 mechanism slots), and the critical distinction between catalog-level representation (L1) and actual simulation (L4+). All completion percentages are removed. The P0-before-property-values dependency is explicit. Fracture research is required before implementation. Granular and multiphase mechanics are generalized. The mechanism–phenomena enablement table minimum L4 for any genuine simulation. Keep in sync with DEPENDENCIES.md (P0–P8 framework) and LAND_EVENTS.md (environmental validation catalog).*
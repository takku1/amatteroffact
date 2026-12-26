# DEPENDENCIES.md — Physical and Numerical Dependency Graph
## P0–P8 Framework for Mechanism Implementation Prioritization
### Revision: 98e1531, 2026-12-25

This document establishes the dependency structure between physical mechanisms in MatterBaby. It identifies what must exist before a mechanism can be meaningfully tested, and what each mechanism unlocks. **These are dependency priorities, not rigid sequential phases.** Some mechanisms can be developed and validated in parallel once minimal dependencies are satisfied.

---

## Dependency Framework Overview

The P0–P8 framework organizes mechanisms into eight priority levels. Each level depends on the completion (or minimal satisfaction) of certain lower-priority mechanisms. The framework answers two questions for each mechanism:

1. **What must exist before this can be meaningfully tested?** (dependencies)
2. **What does this mechanism enable once implemented?** (unlocks)

**Critical principle:** Mechanisms at the same priority level may be developed in parallel. The priority number indicates *minimum satisfaction requirements*, not implementation order.

---

## P0: Physical State and Material Identity

**Minimum satisfaction requirements:**
- World-specific catalogs independent of Earth assumptions
- Stable material identity (wire_id) across catalog reordering
- Material registration without hardcoded Earth references
- Conservation of mass/inventory per parcel

**What this unlocks:**
- All subsequent mechanisms can reference material by identity rather than position
- World-specific compositions (non-terrestrial, arbitrary chemistries)
- Material catalog independence from numerical implementation

**Current status:**
- ✅ MaterialDb with handle-based resolution
- ✅ Registration test (`tests/phase_response.rs`)
- ⚠ World-specific catalogs in progress (not yet separated from built-in `reference_db()`)

**Dependents:** P1, P2, P3, P4, P5, P6, P7, P8 (all require material identity)

**Dependency minimal satisfaction:** Catalog must accept arbitrary material definitions without rejecting for "unknown" reasons. If `earth.toml` layer order changes, material lookup must remain stable.

---

## P1: Thermodynamic Foundation

**Minimum satisfaction requirements:**
- P0: Physical state and material identity fully operational
- Equations of state (EOS) for represented materials
- Pressure computation from density and internal energy
- Temperature from enthalpy and phase fraction
- Phase equilibrium behavior near melting point

**What this unlocks:**
- Thermal expansion/contraction coupling
- Phase change with temperature/pressure dependence
- Buoyancy-driven flows (Rayleigh-Benard, plumes)
- Temperature-dependent material properties

**Current status:**
- ✅ Ice/water phase fractions tracked per point
- ✅ Latent heat relaxation model (df/dt = (f_eq − f)/tau)
- ✅ Heat capacity with refusal for missing records
- ⚠ Temperature-dependent strength not implemented
- ⚠ Spatial phase-field solver not implemented
- ⚠ Vaporization / boiling not modeled

**Dependents:** P2 (continuum mechanics needs temperature for thermal stress), P6 (multiphase coupling needs phase equilibrium), P7 (chemical transformations need T-P conditions)

**Dependency minimal satisfaction:** A material must have reference_c, heat_capacity, and phase fraction tracking before temperature can meaningfully affect its behavior. Heating a material without these should either use default values or refuse with explanatory event.

---

## P2: Continuum Mechanics

**Minimum satisfaction requirements:**
- P1: Thermodynamic foundation (temperature, pressure, EOS)
- Material properties: Young's modulus E and Poisson ratio ν (where applicable)
- Strain tensor ε = (∇u + ∇uᵀ)/2
- Stress tensor σ = λ(tr ε)I + 2με (λ, μ from E, ν)
- Elastic energy storage and recovery

**What this unlocks:**
- Deformable solid behavior (beyond rigid body)
- Thermal stress coupling (temperature → stress → deformation)
- Viscous/viscoelastic extensions
- Fracture initiation from stress exceedance

**Current status:**
- ✅ Elastic stress computation with density, E, nu for `quartz.loose-fine`
- ✅ `silicate.intact` has strength=1e7 Pa but no E/nu (cannot compute elastic stress)
- ✅ Stress ablation test: 0.0499062514 vs 0.05 m/s target
- ❌ No E/nu for `silicate.intact`/weathered/fractured/weak (only `strength` fact)
- ❌ No thermal stress coupling
- ❌ No viscosity or plasticity

**Dependents:** P3 (contact needs stress for impact), P5 (fracture needs stress field), P7 (chemical transformations under stress), P8 (multiscale needs continuum solution)

**Dependency minimal satisfaction:** A material must have E > 0 and ν ∈ (−1, 0.5) before elastic stress computation will succeed. Materials without these facts should either use placeholder values with warning or be marked as "elastic modulus unspecified — stress computation disabled."

**Key gap:** `silicate.intact` has only `strength: 1e7 Pa` but no `young_modulus` or `poisson_ratio`. This is the single highest-priority property addition.

---

## P3: General Interface Mechanics

**Minimum satisfaction requirements:**
- P2: Continuum mechanics (stress, strain, deformation)
- Explicit rigid plane (already implemented) as baseline
- Contact formulation: Signorini conditions or penalty method
- Friction model: Coulomb friction with coefficient μ
- Restitution coefficient e for normal impulse

**What this unlocks:**
- Stacked body experiments (bodies contacting each other)
- Off-center collisions with torque transfer
- Rolling and sliding dynamics
- Rotational collision with spin transfer
- General body-to-body contact (not just plane)

**Current status:**
- ✅ Explicit rigid plane with one supporting-feature centroid
- ✅ Coulomb-limited slip impulse
- ✅ Zero restitution (can be configured)
- ❌ No general body-to-body contact (only plane)
- ❌ No rolling dynamics
- ❌ No multi-point contact
- ❌ No angular impulse r×J transfer

**Dependents:** P5 (fracture needs contact stresses), P8 (multiscale needs contact awareness), all environmental phenomena involving body interactions

**Dependency minimal satisfaction:** The explicit rigid plane must be generalized from "single supporting-feature centroid" to "general body contact with per-feature support." The plane itself is a valid test case, but general contact is the dependency for higher-priority mechanisms.

**Key gap:** Contact is limited to one explicit rigid plane with centroid-based support. General body contact is the unblocked next step.

---

## P4: Material Transport

**Minimum satisfaction requirements:**
- P1: Thermodynamic foundation (pressure, temperature)
- Advection via point motion (already implemented)
- Conserved quantity tracking (mass, species)
- Basic diffusivity or Fickian diffusion formulation

**What this unlocks:**
- Contaminant transport through porous media
- Species advection-diffusion
- Sediment transport (bedload + suspended)
- Porous flow + deformation coupling (P4+P5)

**Current status:**
- ✅ Advection via point motion (each point moves once per step)
- ✅ Species tracking via composition mass fractions
- ❌ No Fickian diffusion term
- ❌ No Darcy flow for porous media
- ❌ No concentration-dependent diffusivity
- ❌ No species exchange between phases

**Dependents:** P6 (multiphase coupling needs transport), P7 (chemical transformations need species transport), P8 (multiscale needs advection-diffusion)

**Dependency minimal satisfaction:** Point advection must be proven conserved (mass/momentum unchanged after advection step) before diffusion can be meaningfully added. Current advection is conserved by construction (each point moves once).

---

## P5: Structural Evolution

**Minimum satisfaction requirements:**
- P2: Continuum mechanics (stress, strain)
- P3: General interface mechanics (contact, at minimum rigid plane)
- Damage variable D ∈ [0,1] evolving with stress
- Crack propagation or separation criterion
- Irreversible bond breaking or surface failure

**What this unlocks:**
- Rock fragmentation upon impact
- Fault slip with stress drop
- Granular collapse and runout
- Brittle failure modes
- Damage-aware contact mechanics

**Current status:**
- ❌ No damage variable
- ❌ No crack propagation
- ❌ No separation criterion
- ❌ No irreversible bond breaking
- ❌ Material names alone cannot trigger fracture

**Dependents:** P8 (multiscale needs evolving porosity), all environmental phenomena requiring failure (landslides, earthquakes, impacts)

**Dependency minimal satisfaction:** Contact mechanics (P3) at minimal level (rigid plane) must exist before damage can interact with contact. A damage variable that disables stress in failed regions is the minimal implementation; phase-field fracture is the full implementation.

**Key gap:** This is the most significant missing capability for solid mechanics. Without fracture, no rock-ice interactions, no crater formation, no fault mechanics are possible.

---

## P6: Multiphase Coupling

**Minimum satisfaction requirements:**
- P1: Thermodynamic foundation (phase equilibrium)
- P4: Material transport (advection at minimum)
- Two-phase tracking per material point (solid/liquid/gas fractions)
- Interface between phases: traction or pressure jump
- Basic phase-change relaxation (already partially implemented)

**What this unlocks:**
- Lava-seawater interaction (vapor quench)
- Steam explosion (rapid phase change + fragmentation)
- Frost heave (ice lens + freezing front)
- Boiling mud pool (boiling criterion + vapor)
- Density-driven circulation (haline forcing)

**Current status:**
- ✅ Phase fractions (solid:liquid:gas) per point
- ✅ Latent heat relaxation model with external tau
- ✅ Ice/water factual data (melting point, latent heat, heat capacities)
- ❌ No moving-interface traction law
- ❌ No vaporization or boiling criterion
- ❌ No two-phase flow with relative velocities
- ❌ No capillary pressure or surface tension at interface

**Dependents:** P7 (chemical transformations across phases), P8 (multiscale needs volume-of-fluid), wide range of environmental phenomena

**Dependency minimal satisfaction:** Phase fractions must be trackable per point AND the relaxation model must be validated (fraction error < tolerance, heat residual < tolerance) before two-phase coupling can be meaningfully tested. Current relaxation test passes these checks.

**Key gap:** The relaxation model exists but no spatial interface between phases. This is the primary gap for lava-seawater, steam explosion, and similar phenomena.

---

## P7: Chemical Transformations

**Minimum satisfaction requirements:**
- P1: Thermodynamic foundation (T, P, phase equilibrium)
- P2: Continuum mechanics (stress can affect reaction rates)
- P6: Multiphase coupling (phase changes can trigger reactions)
- Reaction kinetics: Arrhenius form or rate law
- Conservation of chemical species
- Reaction-induced property changes (damage, phase change)

**What this unlocks:**
- Oxidation / corrosion
- Dissolution / precipitation
- Crystallization from melt
- Chemical weathering
- combustion / heat release

**Current status:**
- ❌ No reaction kinetics
- ❌ No dissolution/precipitation
- ❌ No chemical energy release
- ❌ No reaction-induced property changes

**Dependents:** P8 (multiscale needs chemistry coupling), environmental phenomena involving chemical change

**Dependency minimal satisfaction:** P1 (thermodynamics) and P6 (phase changes) should be minimally validated before P7. A simple oxidation test (material + oxygen → oxidized material + heat) is the minimal implementation.

**Key gap:** Chemical transformations are completely unimplemented but are essential for many environmental phenomena (peat fire, hydrothermal vent, limestone dissolution, etc.).

---

## P8: Multiscale Numerical Execution

**Minimum satisfaction requirements:**
- All P0–P7 mechanisms at minimal implementation level
- Sparse volumetric grid computation
- Adaptive resolution (variable cell size)
- GPU or multi-thread acceleration capability
- Conservation properties under mesh refinement

**What this unlocks:**
- Million-element simulations
- Adaptive mesh refinement (AMR)
- GPU acceleration for large-scale runs
- Scale bridging (lab to planetary)

**Current status:**
- ✅ Volumetric grid with cell-width h refinement control
- ✅ PIC transfer (point-grid-point)
- ✅ Single-CPU execution (no GPU offload)
- ❌ No adaptive resolution (fixed h per experiment)
- ❌ No million-element performance benchmark
- ❌ No sparse optimization beyond current PIC

**Dependents:** None (this is the top-level numerical realization of all below)

**Dependency minimal satisfaction:** All P0–P7 mechanisms should have at least minimal implementation (even if unsupported/placeholder) before P8 can be meaningfully tested. You cannot adaptive-resolve what isn't already resolved at some level.

**Key gap:** This is a performance/scaling concern, not a physics gap. But without it, the engine cannot scale to the element counts needed for many environmental phenomena at high resolution.

---

## Dependency Minimal Satisfaction Table

| Mechanism | Minimal Dependencies Satisfied | Can Be Tested Minimally? |
|---|---|---|
| P0: Material identity | None (foundational) | ✅ Already complete |
| P1: Thermodynamics | P0 | ✅ Partially (phase fractions, latent heat) |
| P2: Continuum mechanics | P1 + E/nu | ❌ No E/nu for most rocks |
| P3: Interface mechanics | P2 + rigid plane | ✅ Rigid plane works; general contact no |
| P4: Material transport | P1 + advection | ✅ Advection conserved; diffusion no |
| P5: Structural evolution | P2 + P3 (rigid plane) | ❌ No damage, no fracture |
| P6: Multiphase coupling | P1 + P4 (advection) | ✅ Relaxation model validated |
| P7: Chemical transformations | P1 + P6 (phase change) | ❌ Not started |
| P8: Multiscale execution | P0–P7 (all minimal) | ❌ Not tested at scale |

**Key insight:** P0 is fully satisfied. P1 is partially satisfied (phase fractions + latent heat relaxation work). P2 is the major bottleneck (no E/nu for most rock materials). P3 minimal (rigid plane) works but general contact is missing. P4 minimal (advection) works. P5 is the second major gap after P2. P6 relaxation model works but no phase interface. P7 not started. P8 is scaling, not physics.

---

## Implementation Priority Recommendation

**Based on dependency minimal satisfaction and phenomenon enablement, the recommended implementation order is:**

1. **P2 + key material properties** (add E/nu to `silicate.intact` and other rock materials)
   - *Enables:* All deformable solid behavior; stress-guided everything else
   - *Unlocks:* P3, P5, P7 (stress-dependent mechanisms)

2. **P3: General body contact** (generalize from rigid plane to body-to-body)
   - *Enables:* Stacked bodies, off-center collisions, rotation transfer
   - *Unlocks:* P5 (fracture needs contact), many environmental phenomena

3. **P5: Fracture and damage** (damage variable + crack propagation)
   - *Enables:* Fragmentation, fault slip, brittle failure
   - *Unlocks:* Rock-ice interactions, crater formation, landslide initiation

4. **P6: Two-phase phase interface** (moving interface traction + vaporization)
   - *Enables:* Lava-seawater, steam explosion, frost heave
   - *Unlocks:* Wide range of thermal-phenomena

5. **P7: Chemical transformation skeleton** (simple Arrhenius reaction + property change)
   - *Enables:* Oxidation, dissolution, crystallization
   - *Unlocks:* Hydrothermal phenomena, chemical weathering

6. **P4: Diffusion/advection enhancement** (Fickian diffusion + concentration tracking)
   - *Enables:* Species transport, sediment transport
   - *Unlocks:* Porous flow, environmental transport phenomena

7. **P8: Multiscale/sparse execution** (adaptive resolution + performance)
   - *Enables:* High-element-count simulations
   - *Unlocks:* Planetary-scale or fine-resolution lab simulations

**Do not implement in strict order.** P2 and P3 can proceed in parallel once P0-P1 minimal satisfaction is confirmed. P5 depends on both P2 and P3 minimal. P6 depends on P1 minimal. Etc.

---

## Minimal Satisfaction Criteria (Per Mechanism)

Each mechanism must satisfy these criteria before it is considered "minimally implementable":

| Criterion | Description | Threshold |
|---|---|---|
| **Existence** | Code must compile and run without panic | ✅ Must pass `cargo build --release` |
| **Conservation** | Mechanism must not violate mass/momentum/energy | ✅ Verified for advection, elastic stress |
| **Validity range** | Mechanism must declare its valid range | ⚠ Many declare none; this is a gap |
| **Acceptance test** | At least one quantitative test must pass | ⚠ Many mechanisms have no test |
| **Documentation** | Governing equations and provenance must be recorded | ❌ Many mechanisms undocumented |

**Mechanisms failing any criterion are "unsupported" per the CAPABILITIES.md classification, even if code exists.** The dependency framework tracks minimal satisfaction, but the capabilities document tracks the stricter criteria.

---

## Handoff and Next Actions

**Current checkpoint (2026-12-25, revision 98e1531):**

- **P0:** ✅ Fully complete (material identity, catalog registration)
- **P1:** ⚠ Partially complete (phase fractions + latent heat; temperature-dependent properties missing)
- **P2:** ❌ Blocked (no E/nu for `silicate.intact`/weathered/fractured/weak; single highest-priority fix)
- **P3:** ⚠ Minimal complete (rigid plane works); general contact unstarted
- **P4:** ✅ Minimal complete (advection conserved); diffusion unstarted
- **P5:** ❌ Not started (no damage, no fracture)
- **P6:** ⚠ Partially complete (relaxation model validated); no phase interface
- **P7:** ❌ Not started
- **P8:** ❌ Not tested at scale

**Single highest-impact fix:** Add `young_modulus` and `poisson_ratio` to `silicate.intact` and other rock material definitions. This unblocks P2, which is the dependency for P3, P5, and P7.

**Next implementation task (after material properties):** General body contact (P3 generalization from rigid plane). This is unblocked by P2 minimal satisfaction and enables the largest set of subsequent mechanisms.

**Do not stop at documentation.** Continue implementing, testing, diagnosing and correcting the highest-priority unblocked mechanisms. The objective is not to teach MatterBaby 155 phenomena — it is to teach MatterBaby how matter behaves so those phenomena can emerge without the engine knowing their names.

---
*This dependency framework should be kept in sync with CAPABILITIES.md (mechanism status) and LAND_EVENTS.md (environmental validation catalog). The P0–P8 priorities represent minimum satisfaction requirements, not strict sequential phases. Mechanisms at the same priority level may be developed in parallel once their dependencies are minimally satisfied.*
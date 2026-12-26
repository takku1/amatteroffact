# LAND_EVENTS.md — Environmental Phenomena as Validation Catalog
## Revised: 2026-12-25 (revision 1c2d002)

### Inverted Matrix Philosophy

The 155 phenomena listed below are **validation targets**, not feature requests. The objective is not to implement 155 separate mechanisms, but to identify the smallest coherent collection of **generalized physical mechanisms** whose interactions can produce those phenomena.

**Do not** treat environmental phenomena as engine features to implement. Instead, invert the matrix: determine which fundamental physical mechanisms, when coupled, could produce each outcome.

The engine must support arbitrary material catalogs and non-terrestrial compositions. Earth remains an optional scientific reference dataset and validation environment. **World-specific material catalog independence must be completed before expanding built-in material records** — this is a hard architectural dependency.

---

### Four Physical Capability Dimensions

Rather than phenomenon-specific architecture, MatterBaby's capabilities span these independent (but coupled) physical dimensions. Keeping them separate enables cross-cutting combinations without material-specific code:

| Dimension | What it represents | Current status |
|---|---|---|
| **Chemical identity** | Elements, species, compounds; stable catalog identity across reordering | Catalog must accept arbitrary definitions without Earth assumptions; world-specific catalogs unfinished |
| **Composition** | Concentrations and constituent inventories; mass fractions, stoichiometry, crystal/bonding/microstructure notes | Registered per material; mixture behavior partially supported; no cross-phase coupling |
| **Thermodynamic state** | Temperature, pressure, internal energy; equations of state, phase equilibrium | Ice/water phase fractions tracked; latent heat relaxation model exists; no spatial phase-field; temperature-dependent properties missing |
| **Mechanical state** | Stress, strain, deformation; constitutive behavior | Elastic stress with E/nu for some materials; no general body contact; no fracture; material-specific constitutive models needed |
| **Spatial distribution** | Homogeneity, heterogeneity, interfaces; per-cell material ID, separate fragments | No per-cell material export; no fragment tracking; catalog independence needed first |
| **Material history** | Hardening, damage, metastability, history variables | Not implemented; no damage variable; no history-dependent response |
| **Interactions** | Contact, traction, friction, adhesion, separation, momentum exchange | Explicit rigid plane only; no general body contact; friction coefficient configurable |
| **Transport** | Advection, diffusion, conduction, species transport, porous flow | Advection via point motion; no Fickian diffusion; no Darcy flow |
| **Transformations** | Phase changes, reactions, dissolution, precipitation, crystallization | Relaxation model for phase fraction; no reaction kinetics; no dissolution/precipitation |

**Critical dependency:** All dimensions depend on P0 completion (world-specific material catalog independence). Do not expand built-in material records (E/nu for rocks, thermal properties, etc.) until catalog independence is verified.

**These dimensions are not 11 independent stored variables.** Some are derived quantities, physical models, or relationships between states. The engine should model the **relationships**, not accumulate properties in a giant struct.

---

### Phenomena Mapped to Physical Dependencies

Below, each phenomenon is mapped to its **underlying physical dependencies** — the minimal mechanism combinations that could produce it. This is the inversion: instead of "what to build," these are "what to validate against."

**Important:** No phenomenon should be used as an excuse to introduce Earth-specific material properties (Young's modulus, Poisson ratio, heat capacity defaults, etc.) before world-specific catalog independence is verified.

| Phenomena | Physical Dependencies (minimal mechanism combination) |
|---|---|
| Waterfall | Advection, free-surface evolution, gravity |
| Iceberg calving | Fracture + stress distribution + interface separation |
| Glacial crevasse formation | Fracture + tensile stress + crack propagation |
| Snow avalanche | Granular collapse + angle of repose + inter-particle friction |
| Rock avalanche | Granular flow + collisional stress + runout dynamics |
| Mudslide | Cohesive-frictional flow + yield stress + pore pressure |
| Landslide | Granular collapse + slope stability + deposit formation |
| Debris flow | Two-phase flow (water+solid) + entrainment + deposition |
| Lahar | Mud-water mixture + channel flow + overpressure |
| Rockfall | Single-body impact + friction/restitution + spin dynamics |
| Sinkhole collapse | Void growth + effective stress loss + brittle failure |
| Cave ceiling collapse | Arch thrust + stress concentration + detachment |
| Natural rock arch collapse | Stress equilibrium + deformation + failure load |
| Cliff erosion | Flow-coupled scour + sediment transport + bank material |
| Riverbank collapse | Bank-soil coupling + pore pressure drainage + failure surface |
| River meandering | Secondary flow + bank material response + sediment sorting |
| River delta formation | Sediment transport + deposition + flow divergence |
| Flash flood | Rapidly varying flow + dynamic wave routing |
| Dam breach | Failing structure + breach growth + hydrograph |
| Glacial lake outburst flood | Dam failure + outflow routing + unsteady flow |
| Tsunami | Shallow-water equations + dispersion + bathymetry |
| Rogue wave | Nonlinear wave dynamics + interference + energy focusing |
| Tidal bore | Moving boundary + tidal forcing + channel geometry |
| Whirlpool | Vortex dynamics + planar free surface + conservation |
| Ocean undertow | Depth-varying currents + bed shear + mass conservation |
| Breaking wave | Wave instability + spray/entrainment + energy dissipation |
| Coastal erosion | Flow-coupled scour + sediment budget + shoreline change |
| Beach sediment transport | Bedload + suspended load + shoreface profile |
| Sandbar formation | Morphodynamics + depth-dependent settling + wave asymmetry |
| Sand dune migration | Aeolian/fluid threshold + slip face + wind/tide forcing |
| Dust storm | Granular suspension + advection + settling |
| Soil liquefaction | Cyclic plasticity + pore pressure buildup + loss of strength |
| Frost heave | Cryogenic suction + ice lens growth + freezing front |
| Permafrost thaw | Thermal phase change + unfrozen water curve + settlement |
| Thermal rock fracturing | Temperature-dependent strength + thermal stress + fracture |
| Freeze-thaw weathering | Ice growth cycles + frost action + moisture diffusion |
| Salt crystallization weathering | Precipitation/dissolution + effective stress + pore solution |
| Desiccation cracking | Moisture diffusion + tensile stress from drying + crack growth |
| Columnar basalt formation | Solidification front + thermal contraction + unloading |
| Lava flow | Viscosity-dependent flow + solidification + cooling crust |
| Lava tube formation | Conduit formation + cooling + structural support |
| Lava dome collapse | Dome failure + fracture + gravitational collapse |
| Lava lake overturn | Convection + density-driven flow + thermal gradient |
| Lava entering seawater | **Two-phase interaction + vapor quench + thermal shock** (NOT generic rock properties) |
| Volcanic eruption | Fragmentation + jet dynamics + explosive energy |
| Pyroclastic flow | Granular flow over topography + heat transfer + momentum |
| Volcanic ash settling | Settling velocity distribution + aggregation + fallout |
| Magma intrusion | Dike propagation + thermal gradient + fracture |
| Geyser eruption | Cyclic boiling + fracture trigger + pressure buildup |
| Hydrothermal vent | Two-phase flow + buoyancy-driven flow + fluid chemistry |
| Mud volcano | Fluidized flow + overpressure + mud extrusion |
| Steam explosion | Rapid phase change + fragmentation + energy release |
| Boiling mud pool | Boiling criterion + vapor generation + heat transfer |
| Earthquake | Fault rupture + seismic waves + slip transfer |
| Fault rupture | Fracture nucleation + stress drop + slip |
| Seismic wave propagation | Elastic waves + attenuation + dispersion |
| Tectonic uplift | Slow slip + isostasy + viscoelastic mantle |
| Crustal subsidence | Same as above (complementary) |
| Salt diapir formation | Viscous flow + density-driven rise + overburden |
| Sediment compaction | Effective stress + porosity evolution + consolidation |
| Sediment stratification | Bedding + depositional sorting + flow history |
| Turbidity current | Density-driven flow + interfacial entrainment + settling |
| Submarine landslide | Granular collapse + runout + water entrainment |
| Underwater sediment plume | Buoyant plume + settling + diffusion |
| Deep-sea brine pool | Density-driven convection + salt dissolution |
| Oceanic convection | Rayleigh-Benard instability + temperature/salinity gradient |
| Thermal plume | Buoyant jet + ambient entrainment + rise dynamics |
| Density-driven fluid circulation | Haline/density forcing + closed loop + steady state |
| Saltwater intrusion | Variable-density flow + dispersion + aquifer heterogeneity |
| Groundwater seepage | **Darcy flow + aquifer heterogeneity + pressure head** (NOT generic properties) |
| Artesian spring | Confined-unconfined + pressure head + flow convergence |
| Karst dissolution | Solution kinetics + conduit growth + effective stress |
| Stalactite/stalagmite formation | Calcite precipitation + drip dynamics + flow rate |
| Travertine terrace formation | Same as above (continuing deposit) |
| Mineral precipitation | Supersolution kinetics + precipitation rate + growth |
| Crystal growth | Nucleation + facet growth + supersaturation |
| Geode formation | Cavity formation + crystal lining + void space |
| Ice dam formation | Ice shear strength + dam failure + overtopping |
| River ice breakup | Ice-lot bonding + fracture + flow dynamics |
| Sea ice rafting | Ridging + drift + convergence |
| Ice pressure ridge formation | Contact-ridge mechanics + consolidation + deformation |
| Glacial flow | Ice rheology + Glen's law + basal sliding |
| Glacial erosion | Basal sliding + abrasion + thermal processes |
| Moraine formation | Debris entrainment + deposition + landform |
| Snow cornice collapse | Cohesion + angle of repose + gravitational failure |
| Ice shelf collapse | Buttressing + fracture + loss of support |
| Frazil ice formation | Supercooling + nucleation + growth |
| Anchor ice formation | Frazil aggregation + bottom attachment |
| Ice lens formation | Hydraulic potential + freezing front + water migration |
| Hailstone formation | Growth by accretion + fall dynamics + temperature |
| Freezing rain | Supercooled water layer + impact + adhesion |
| Icicle formation | Drip freezing + heat loss + geometry |
| Snowdrift formation | Wind transport + deposition + slope |
| Tornado | Vortex dynamics + pressure drop + Coriolis |
| Waterspout | Same as tornado (overwater) |
| Dust devil | Thermal vortex + dust entrainment + advection |
| Hurricane | Vortex + Coriolis + moist convection |
| Microburst | Same as hurricane (localized, smaller) |
| Atmospheric convection | Buoyancy-driven rise + CAPE + condensation |
| Kelvin-Helmholtz instability | Velocity shear + density difference + acceleration |
| Rayleigh-Taylor instability | Acceleration-driven instability + density perturbation |
| Richtmyer-Meshkov instability | Shock-driven perturbation + perturbation amplitude |
| Vortex shedding | Cylinder in cross-flow + Strouhal number + Reynolds |
| Cavitation | Pressure below vapor + bubble dynamics + mass transfer |
| Hydraulic jump | Depth-changed flow + roller + energy dissipation |
| Water hammer | Rapid valve closure + pressure wave + reflections |
| Capillary rise | Meniscus + contact angle + meniscus height |
| Droplet coalescence | Film drainage + merging + surface tension |
| Droplet fragmentation | Bag/stripping + aerodynamic forces + bag breakup |
| Bubble collapse | Rayleigh-Plesset + mass transfer + pressure history |
| Foam formation | Bubble nucleation + drainage + coalescence suppression |
| Raindrop splash erosion | Soil detachment + splash kinematics + impact energy |
| Meteorite impact | Shock propagation + crater formation + ejecta |
| Impact crater formation | Scaling laws + melt/vapor + rock displacement |
| Impact-induced melting | Thermal diffusion + vaporization + energy partition |
| Floating pumice raft | Buoyancy + fragmentation + surface area |
| Natural logjam formation | Stick-slip + debris accumulation + flow |
| Floating debris accumulation | Drag + accumulation criteria + flow convergence |
| Peat bog collapse | Organic soil compressibility + water content + settlement |
| Spontaneous coal seam combustion | Oxidation + heat transfer + ignition |
| Underground peat fire | Same as above (subsurface) |
| Wildfire-driven convection | Thermal plume + buoyancy + plume dynamics |
| Fire whirl | Vortex dynamics + thermal driving + spin-up |
| Cryoconite hole formation | Cryoconite aggregation + melt + albedo |
| Methane hydrate dissociation | Pressure-temperature trigger + dissociation + buoyancy |
| Limnic eruption | CO2-driven overturn + gas bubble + lake overturn |
| Asphalt seepage | Viscosity change + seep flow + substrate |
| Natural oil seep | Same as above (diffuse seepage) |
| Submarine gas eruption | Gas exsolution + buoyancy + two-phase flow |
| Pingo formation | Ice lens + pressure + ground uplift |
| Pingo collapse | Same as above (mechanical failure) |
| Patterned ground formation | Freeze-thaw cycling + sorting + thermal gradients |
| Solifluction | Saturated creep + thermal gradient + downslope flow |
| Talus slope formation | Angle of repose + debris fall + slope angle |
| Scree accumulation | Same as talus (coarser) |
| Boulder field formation | Block collapse + stacking + gravitational sorting |
| Natural levee formation | Overbank flow + deposition + channel migration |
| Oxbow lake formation | Meander cutoff + lake dynamics + sediment |
| Alluvial fan formation | Fan progradation + sediment sorting + avulsion |
| River channel avulsion | Channel switching + bank failure + avulsion |
| Sediment sorting | Selective transport + armor layer + gradation |
| Granular segregation | Size-dependent diffusion + differential settling |
| Granular jamming | Contact network + rigidity transition + packing |
| Granular creep | Viscous flow + time-dependent strain + pressure |
| Rock exfoliation | Crystal growth + unloading + tensile stress |
| Pressure solution | Solution-precipitation + effective stress + pore fluid |
| Metamorphic folding | Pressure-temperature path + viscosity contrast + strain |
| Boudinage | Layer-parallel shortening + viscosity contrast + extension |
| Hydraulic fracturing | Minimum stress + fluid-driven crack + pore pressure |
| Mantle convection | Spherical shell + temperature rheology + buoyancy |
| Isostatic rebound | Viscoelastic mantle + loading history + uplift |

---

### Generalized Mechanism Dependencies

Rather than listing phenomena as features, here are the **foundational physical mechanisms** that, when coupled, can produce many of the above phenomena. This is the core roadmap — but **all mechanisms depend on P0 completion first**.

| Mechanism | Governing Equations | Required State Variables | Required Material Properties | Scientific Provenance | Numerical Formulation | Coupling Dependencies | Conservation | Validity Range | Known Approximations | Acceptance Tests |
|---|---|---|---|---|---|---|---|---|---|---|
| **Elasticity** | σ = λ(tr ε)I + 2με; ε = (∇u + ∇uᵀ)/2 | Strain ε, displacement u | **Material-specific E and ν** (not universal); supported per material definition | Hooke's law; NIST/SRD | Finite element / FEM | Contact, body forces | Linear momentum | Small strain | Linear elasticity | Uniaxial compression test |
| **Fracture / Damage** | Damage evolution: Ḋ = f(σ, D, ε_eq); crack growth: φ ≥ 0 | Damage D, crack path φ | **Material-specific fracture energy, critical stress** (not universal 50 GPa/0.25) | Griffith theory; continuum damage | Phase-field or discrete | Contact, stress | Energy dissipation | Brittle/ductile | Peridynamics | Impact test with crack |
| **Granular flow** | μ(I) rheology: μ = μ₁ + (μ₂−μ₁)I₀/(I+I₀) | Inertial number I, solid fraction | **Structure-dependent** (loose sand ≠ intact rock); grain contact network | Jaeger 2001; grain experiments | Discrete element / continuum | Contact, velocity | Mass, momentum | Dense/rapid | μ(I) rheology | Pile collapse runout |
| **Two-phase flow** | ∂(ρφ)/∂t + ∇·(ρφu) = 0; p_c(S) | Phase fractions α_k, velocities u_k | **Phase-specific** (not generic water proxies) | Two-fluid model; porous media | Eulerian/Eulerian | Interface, heat | Mass, momentum | Incompressible | No phase-change | Melting/freezing test |
| **Contact mechanics** | Signorini conditions: g_N ≥ 0, t_N ≤ 0, g_N·t_N = 0 | Gap g, traction t | **Configurable μ and e** (not universal values) | Coulomb friction | Penalty or Lagrange multiplier | Bodies, velocity | Momentum, energy | Geometric | No interpenetration | Stacked body drop |
| **Thermal diffusion** | ρc_p ∂T/∂t = ∇·(k∇T) + Q | Temperature T, enthalpy h | **Material-specific k and c_p** (not water proxy) | Fourier's law; NIST data | Finite difference | Phase change, stress | Energy | Parabolic | Constant k, no advection | Heating/cooling cycle |
| **Phase change** | ∂f/∂t = (f_eq − f)/τ; h = c_p(T−T_ref) + Lf | Phase fraction f, enthalpy h | **Material-specific L and T_m** (not universal) | Stefan problem; Clausius-Clapeyron | Relaxation model | Stress, temperature | Energy | Near T_m | Linearized T-P | Melting plateau test |
| **Porous flow** | ∂θ/∂t + ∇·q = S; q = −K(∇h + ρg) | Saturation θ, pressure h | **Material-specific K and porosity** (not generic) | Darcy's law; groundwater | Mixed-dimensional | Two-phase, stress | Mass | Saturated/unsat | Linearized K | consolidation test |
| **Chemical reaction** | ∂C/∂t = R(C,T); R = k·f(C) | Concentration C, rate r | **Kinetics per reaction** (not generic Arrhenius) | Arrhenius; transition state | Operator split | Transport, phase change | Mass | Finite rate | Equilibrium assumption | Reactor conversion test |

**Key principles (from user review):**
1. **Do not assume every solid requires E/ν** — these are appropriate for particular elastic models, not all solid behavior
2. **Do not assume every granular simulation needs explicitly resolved grain contacts** — research continuum granular formulations and discrete methods, selecting the appropriate approach for the represented scale
3. **Do not assume every phase transition requires a spatial phase-field solver** — select thermodynamic and numerical formulations based on physical requirements
4. **Do not assume every environmental phenomenon requires a specialized solver** — maintain one authoritative matter system with scientifically appropriate, conservatively coupled numerical methods
5. **Earth is an optional reference dataset** — the engine must support arbitrary material catalogs and non-terrestrial compositions
6. **Do not introduce placeholder physical properties, water heat-capacity proxies or arbitrary defaults** — use scientifically sourced reference parameters with documented validity ranges
7. **Young's modulus and Poisson ratio are parameters for particular elastic formulations, not universal requirements for every form of matter**

---

### Phenomena-Enabled Mapping (Condensed)

Each mechanism enables a subset of the 155 environmental phenomena. This mapping is many-to-many — no single mechanism is necessary or sufficient alone. **All mechanisms depend on P0 (catalog independence) before they can be meaningfully populated with material-specific properties.**

| Mechanism | Enabled Phenomena (subset) | Depends on P0 |
|---|---|---|
| Elasticity (with material E/ν) | Controlled rigid-body drop; stress-guided material behavior | ✅ Yes |
| Phase fractions | Iceberg calving (stress-dependent), glacial crevasse, frost heave | ✅ Yes |
| Latent heat | Phase-change experiments; melting/freezing plateau | ✅ Yes |
| Rigid plane contact | Single-body drop; terrain interaction (limited) | ✅ Yes (baseline) |
| Hydrostatics | Controlled baseline experiments; comparison cases | ✅ Yes |
| Material identity | Catalog independence; world-specific materials | ✅ **Yes — mandatory first** |
| Two-phase interface | Lava-seawater, steam explosion, frost heave | ✅ Yes (after P1) |

**No mechanism should be implemented with Earth-specific property values before P0 (world-specific catalog independence) is verified.**

---

### What the Engine Currently Does Well (Verified — with Dependencies)

| Capability | Status | Dependency Note |
|---|---|---|
| Rigid box falling and sliding on plane | ✅ Supported | Baseline contact; general contact needs P3 |
| Elastic stress with material-specific E/nu | ⚠ **Conditional** | Requires material definition with E/nu facts; `silicate.intact` currently has only `strength` |
| Ice/water phase fractions | ✅ Supported | Catalog-level tracking; not full three-phase simulation |
| Material identity registration | ✅ Supported | **Must verify world-specific catalog independence first** |
| Hydrostatic pressure profile | ✅ Supported | Grid-aligned, quantitative verification |
| Latent heat relaxation model | ⚠ Partial | Relaxation with external tau; no spatial coupling |
| Material fact lookup | ✅ Supported | Young's modulus, Poisson for `quartz.loose-fine` only as small-strain estimate |
| Composition inventory | ✅ Supported | Mass fractions, formulae tracking |

**⚠ Critical:** `silicate.intact` has only `strength: 1e7 Pa` but no `young_modulus` or `poisson_ratio`. **Do not add 50 GPa/0.25 as universal values** — these must be material-specific or structure-dependent, verified through world-specific catalog independence.

---

### What the Engine Currently Does Not Do (Gap Summary — Correcting Old Claims)

| Gap | Associated Physical Mechanism | Priority (after P0) |
|---|---|---|
| General body-to-body contact | P3: Interface mechanics | P0 first, then P2+P3 |
| Fracture and damage evolution | P5: Structural evolution | P0 first, then P2+P3 |
| Granular contact network | P5: Structural evolution | P0 first, then appropriate granular model |
| Two-phase flow with phase change | P6: Multiphase coupling | P0 first, then P1+P4 |
| Temperature-dependent strength | P2: Continuum mechanics | P0 first, then material-specific |
| Per-cell material ID export | Spatial distribution dimension | P0 first |
| Fragment tracking in reconstruction | Spatial distribution dimension | P0 first |
| Porous flow + deformation coupling | P4+P5: Transport + Evolution | P0 first |
| Chemical reaction kinetics | P7: Chemical transformations | P0 first |
| Multiscale numerical execution | P8: Numerical execution | P0 first (all depend on it) |

**All priorities are contingent on P0 completion: world-specific material catalog independence.**

---

### Reconciliation Against Current Source (Key Corrections)

| Old Claim | Actual Repository Finding | Status |
|---|---|---|
| Latent heat not modeled | Local fusion enthalpy implemented and tested; full spatial coupling missing | ✅ Corrected — but no spatial phase-field |
| Water-proxy heat capacity | Missing heat capacity now produces explicit refusal | ✅ Corrected — no borrowing water's value |
| Phase-change kinetics missing | Finite-rate relaxation implemented; tau supplied externally | ✅ Corrected — but no reaction kinetics |
| Phase fractions not supported | Solid/liquid/gas fractions tracked per point; relaxation model exists | ✅ Corrected — but catalog-level, not full simulation |
| Material identity not separated | Stable identity across catalog reordering has regression test | ⚠ **Unfinished** — world-specific catalogs not complete |
| All 155 phenomena duplicated | Lava dome collapse and volcanic eruption removed as duplicate | ✅ Corrected |
| No meaningful hydrostatics | Narrow grid-aligned hydrostatics have quantitative verification | ✅ Corrected |
| Generic rock properties proposed | **Must NOT add 50 GPa/0.25 as universal values** — corrected below | ❌ Requires revision |

**Source files reconciled:** `thermodynamics.rs`, `phase_response.rs`, `volumetric.rs`, `materials.rs`, `VERIFICATION.md`

**Critical correction:** The document previously proposed adding `young_modulus: 50 GPa` and `poisson_ratio: 0.25` to `silicate.intact` and other rock materials. **This is rejected.** These values must be material-specific or structure-dependent, not universal. Loose quartz sand (granular aggregate with effective stiffness ~9.576 MPa from grain contacts and packing) should not inherit intact rock stiffness simply because grains are SiO₂. Closely related SiO₂ composition (quartz crystal, quartz sand, molten silica) does not imply identical constitutive behavior.

---

### Key Principles (Final, Per User Review)

1. **Do not treat the 155 environmental phenomena as 155 features to implement.**
2. **Instead, invert the matrix:** Identify the smallest coherent collection of generalized physical mechanisms whose interactions could produce those phenomena.
3. **Separate distinct physical concepts:** Chemical identity, composition, material structure, thermodynamic state, phase, spatial distribution, mechanical state, constitutive behavior, material history, microstructure, interactions, transport, transformations. Do not conflate with material names or numerical representations.
4. **Do not introduce phenomenon-specific mechanisms:** calving criteria, crater generation, conduit formation, freak-wave generation, arch collapse, sediment landform generation, or volcano behavior.
5. **Underlying mechanisms should collectively produce outcomes:** Fracture, stress, deformation, pressure, thermal evolution, phase transformations, transport, contact and chemical reactions should produce phenomena when appropriate conditions exist.
6. **Earth is an optional reference dataset:** The engine must support arbitrary material catalogs and non-terrestrial compositions.
7. **Do not assume universal representations:** Not every solid requires E/ν; not every granular needs explicit grain contacts; not every phase change needs phase-field.
8. **Maintain one authoritative matter system** with scientifically appropriate, conservatively coupled numerical methods.
9. **Organize implementation around foundational mechanisms**, not environmental phenomena.
10. **For each mechanism, document:** governing equations, required state variables, material properties, scientific provenance, numerical formulation, coupling dependencies, conservation requirements, validity range, known approximations, acceptance tests, current status, phenomena enabled.
11. **Distinguish:** implemented, mathematically verified, physically validated, fully coupled, unsupported.
12. **The objective:** Teach MatterBaby how matter behaves so phenomena can emerge without the engine knowing their names.

**Mandatory dependency order:** P0 (world-specific catalog independence) must be completed before any mechanism can be populated with material-specific property values. This is a hard architectural dependency.

---

### Next Steps (Per User Review)

1. **Complete P0:** World-specific material catalog independence — verify engine operates with empty catalog populated entirely by user-defined elements, species, materials and physical properties
2. **Do not add generic rock properties:** Do not assign 50 GPa Young's modulus and 0.25 Poisson ratio to all silicate materials
3. **Research fracture:** Investigate continuum damage mechanics, cohesive-zone models, phase-field fracture, discontinuity-aware MPM, peridynamics — select and justify appropriate approach
4. **Generalize granular/multiphase:** Don't assume grain contacts or single velocity field is sufficient; investigate continuum granular rheology, appropriate interphase exchange
5. **Correct capability reporting:** Replace completion percentages with maturity levels L0-L6; distinguish catalog-level phase representation from actual phase evolution
6. **Correct implementation priorities:** New order starting with P0 (catalog independence), then P1 (authoritative physical state), P2 (general constitutive architecture), P3 (numerical mechanics), P4 (interface mechanics), P5 (structural evolution), P6 (thermodynamic/multiphase coupling), P7 (chemical transformations), P8 (transport), P9 (environmental validation), P10 (scalable execution)
7. **Proceed into implementation:** Inspect actual source, establish reproducible baseline, complete highest-priority architectural corrections, run quantitative experiments, diagnose failures, implement scientifically justified improvements

**Do not stop at documentation.** Continue implementing, testing, diagnosing and correcting the highest-priority unblocked mechanisms, starting with P0.

---
*This revised LAND_EVENTS.md inverts the traditional analysis: the 155 phenomena are validation targets for generalized physical mechanisms, not 155 feature requests. The document maps each phenomenon to its minimal physical dependencies, establishes that all mechanisms depend on P0 (world-specific catalog independence) before material-specific property values can be added, and explicitly rejects generic rock property values (no 50 GPa/0.25 universals). The document maintains the dimension separation rationale while adding the critical dependency on P0 completion. Keep as the environmental validation catalog; companion documents must respect the P0-before-property-values dependency.*
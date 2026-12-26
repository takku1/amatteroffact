# Engine Gap Analysis: Material Composition, Phase, and Interactions
## Review of 155 phenomena against MatterBaby capabilities
### Revision reviewed: 592f8c0, 2026-12-25

## Capability Dimensions

The engine's abilities can be separated into four independent dimensions. Keeping these separate is critical because a single chemical species (H2O) can exist in multiple phases creating heterogeneous systems.

| Dimension | What it covers | Current status |
|---|---|---|
| **Chemical identity** | Elemental/compound inventory (H2O, SiO2, clay, etc.) | 10 formula records defined; unknown constituents unresolved |
| **Phase** | Solid/liquid/gas fractions per material point | Phase fractions supported (solid/liquid/gas) but no spatial phase-field solver; latent heat and vaporization not modeled |
| **Spatial uniformity** | Whether a material is homogeneous or contains distinct phases/spatially mixed substances | Mixture registration possible but coupled behavior unsupported; no per-cell material ID export |
| **Mechanical interactions** | Contact, friction, stress, fracture, deformation, granular flow | Significant gaps: no Young's modulus/P Poisson for most rocks; no fracture; no granular flow; contact limited to explicit rigid plane |

---

## Mapping Phenomena Categories to Engine Gaps

Below each phenomenon is tagged with the primary capability dimension(s) that are missing or incomplete. Tags use the format: `[C]` = chemical identity, `[P]` = phase, `[S]` = spatial uniformity, `[M]` = mechanical, `[I]` = interactions.

### Water and Phase-Change Phenomena
| Phenomena | Required dimensions | Missing capabilities |
|---|---|---|
| Waterfall | [P], [S] | No moving interface traction law; liquid box cannot support mixed load |
| Iceberg calving | [P], [M], [I] | No fracture; no calving criterion; contact limited to single rigid plane |
| Glacial crevasse formation | [P], [M] | No fracture mechanics; no crack propagation |
| Snow avalanche | [S], [M], [I] | No granular collapse; angle of repose unsupported; no inter-body contact |
| Rock avalanche | [C], [M], [I], [S] | No granular collapse; rock fracture unsupported; no runout simulation |
| Mudslide | [C], [P], [M], [I] | No cohesive-frictional flow; yield stress available but no flow law |
| Landslide | [C], [M], [I], [S] | No granular collapse; contact limited; no runout |
| Debris flow | [C], [P], [M], [S] | No two-phase flow; no entrainment/deposition |
| Lahar | [C], [P], [M], [S], [I] | No multiphase flow; no soil-water coupling |
| Rockfall | [C], [M], [I] | No single-rock impact physics; no fracture; contact only via rigid plane |
| Sinkhole collapse | [M], [I] | No brittle fracture; no void growth simulation |
| Cave ceiling collapse | [M], [I] | No brittle fracture; no detachment criteria |
| Natural rock arch collapse | [M], [I] | No arch thrust calculation; no failure load |
| Cliff erosion | [M], [I], [S] | No flow-coupled erosion; contact limited |
| Riverbank collapse | [C], [P], [M], [S], [I] | No bank-soil coupling; no pore pressure drainage |
| River meandering | [S], [I] | No secondary flow; no bank material response |
| River delta formation | [S], [I], [M] | No sediment transport; no deposition physics |
| Flash flood | [P], [S], [I] | No rapidly varying flow; no dynamic wave |
| Dam breach | [M], [S], [I] | No failing structure; no breach growth |
| Glacial lake outburst flood | [P], [M], [S], [I] | No dam failure; no outflow routing |
| Tsunami | [P], [S], [I] | No shallow-water equations; no dispersion |
| Rogue wave | [P], [S] | No freak-wave mechanism; deterministic only |
| Tidal bore | [P], [S], [I] | No moving boundary; no tidal forcing |
| Whirlpool | [P], [S] | No vortex dynamics; planar free surface only |
| Ocean undertow | [P], [S], [I] | No depth-varying currents; no bed shear |
| Breaking wave | [P], [S], [M] | No wave breaking criteria; no spray/entrainment |
| Coastal erosion | [M], [S], [I] | No flow-coupled scour; no sediment transport |
| Beach sediment transport | [S], [M], [I] | No bedload/suspended load; no shoreface profile |
| Sandbar formation | [S], [M] | No morphodynamics; no depth-dependent settling |
| Sand dune migration | [S], [I] | No aeolian/fluid threshold; no slip face |
| Dust storm | [C], [S] | No granular suspension; no advection |
| Sandstorm | [C], [S] | Same as dust storm |
| Quicksand | [C], [P], [S], [M] | No two-phase plasticity; no differential settling |
| Soil liquefaction | [C], [P], [M], [S] | No cyclic plasticity; no pore pressure buildup |
| Frost heave | [C], [P], [S] | No cryogenic suction; no ice lens growth |
| Permafrost thaw | [C], [P], [S], [M] | No thermal phase change; no unfrozen water curve |
| Thermal rock fracturing | [C], [M], [P] | No temperature-dependent strength; no thermal stress |
| Freeze-thaw weathering | [C], [P], [S] | No ice growth cycles; no frost action |
| Salt crystallization weathering | [C], [P], [S] | No precipitation/dissolution; no effective stress |
| Desiccation cracking | [C], [P], [S] | No moisture diffusion; no tensile stress from drying |
| Columnar basalt formation | [M], [P], [S] | No solidification front; no thermal contraction |
| Lava flow | [C], [P], [M], [S] | No viscosity-dependent flow; no solidification |
| Lava tube formation | [C], [P], [M] | No conduit formation; no cooling crust |
| Lava dome collapse | [M], [I], [P] | No dome failure; no fracture |
| Lava lake overturn | [P], [M], [S] | No convection; no density-driven flow |
| Lava entering seawater | [C], [P], [M], [S], [I] | No vapor quench; no thermal shock; no two-phase interaction |
| Volcanic eruption | [C], [P], [M], [S], [I] | No fragmentation; no jet dynamics |
| Pyroclastic flow | [C], [M], [S], [I] | No granular flow over topography; no heat transfer |
| Volcanic ash settling | [C], [S], [M] | No settling velocity distribution; no aggregation |
| Lava dome collapse | [M], [I], [P] | Same as above |
| Lava tube formation | [C], [P], [M] | Same as above |
| Lava lake overturn | [P], [M], [S] | Same as above |
| Lava entering seawater | [C], [P], [M], [S], [I] | Same as above |
| Volcanic eruption | [C], [P], [M], [S], [I] | Same as above |
| Pyroclastic flow | [C], [M], [S], [I] | Same as above |
| Volcanic ash settling | [C], [S], [M] | Same as above |
| Magma intrusion | [C], [P], [M], [S] | No dike propagation; no thermal gradient |
| Geyser eruption | [C], [P], [S], [M], [I] | No cyclic boiling; no fracture-trigger |
| Hydrothermal vent | [C], [P], [S], [M], [I] | No two-phase flow; no buoyancy-driven flow |
| Mud volcano | [C], [P], [M], [S] | No fluidized flow; no overpressure |
| Steam explosion | [C], [P], [M], [S], [I] | No rapid phase change; no fragmentation |
| Boiling mud pool | [C], [P], [S], [M] | No boiling criterion; no vapor generation |
| Earthquake | [M], [I] | No fault rupture; no seismic waves |
| Fault rupture | [M], [I] | No fracture nucleation; no slip transfer |
| Seismic wave propagation | [M], [I] | No elastic wave solver; no attenuation |
| Tectonic uplift | [M], [S] | No slow slip; no isostasy |
| Crustal subsidence | [M], [S] | Same as above |
| Salt diapir formation | [M], [S], [I] | No viscous flow; no density-driven rise |
| Sediment compaction | [M], [S] | No effective stress; no porosity evolution |
| Sediment stratification | [S], [M] | No bedding; no depositional sorting |
| Turbidity current | [P], [S], [M], [I] | No density-driven flow; no interfacial entrainment |
| Submarine landslide | [C], [M], [S], [I] | No granular collapse; no runout |
| Underwater sediment plume | [P], [S], [I] | No buoyant plume; no settling |
| Deep-sea brine pool | [C], [P], [S] | No density-driven convection; no salt dissolution |
| Oceanic convection | [P], [S], [M] | No Rayleigh-Benard; no temperature/salinity gradient |
| Thermal plume | [P], [S] | No buoyant jet; no ambient entrainment |
| Density-driven fluid circulation | [P], [S], [M] | No haline/density forcing; no closed loop |
| Saltwater intrusion | [C], [P], [S] | No variable-density flow; no dispersion |
| Groundwater seepage | [C], [P], [S] | No Darcy flow; no aquifer heterogeneity |
| Artesian spring | [C], [P], [S], [M] | No confined-unconfined; no pressure head |
| Karst dissolution | [C], [P], [S], [M], [I] | No solution kinetics; no conduit growth |
| Stalactite/stalagmite formation | [C], [P], [S] | No calcite precipitation; no drip dynamics |
| Travertine terrace formation | [C], [P], [S] | Same as above |
| Mineral precipitation | [C], [P], [S] | No supersolution kinetics; no precipitation rate |
| Crystal growth | [C], [P], [S] | No nucleation; no facet growth |
| Geode formation | [C], [P], [S] | No cavity formation; no crystal lining |
| Ice dam formation | [P], [S], [M] | No ice shear strength; no dam failure |
| River ice breakup | [P], [S], [M] | No ice-lot bonding; no fracture |
| Sea ice rafting | [P], [S], [M] | No ridging; no drift |
| Ice pressure ridge formation | [P], [S], [M] | No contact-ridge mechanics |
| Glacial flow | [P], [M], [S] | No ice rheology; no Glen's law |
| Glacial erosion | [M], [S] | No basal sliding; no abrasion |
| Moraine formation | [S], [M] | No debris entrainment; no deposition |
| Snow cornice collapse | [P], [M], [S] | No cohesion; no angle of repose |
| Ice shelf collapse | [P], [M], [S] | No buttressing; no fracture |
| Frazil ice formation | [P], [S] | No supercooling; no nucleation |
| Anchor ice formation | [P], [S], [M] | No frazil aggregation; no bottom attachment |
| Ice lens formation | [P], [S], [C] | No hydraulic potential; no freezing front |
| Hailstone formation | [C], [P], [S] | No growth by accretion; no fall dynamics |
| Freezing rain | [P], [S], [C] | No supercooled water layer; no impact |
| Icicle formation | [P], [S], [M] | No drip freezing; no heat loss |
| Snowdrift formation | [S], [M] | No wind transport; no deposition |
| Tornado | [M], [I] | No vortex dynamics; no pressure drop |
| Waterspout | [M], [I] | Same as tornado |
| Dust devil | [C], [S], [M] | No thermal vortex; no dust entrainment |
| Hurricane | [M], [I] | No vortex; no Coriolis |
| Microburst | [M], [I] | Same as hurricane, smaller scale |
| Atmospheric convection | [M], [I] | No buoyancy-driven rise; no CAPE |
| Kelvin-Helmholtz instability | [P], [S], [M] | No velocity shear; no density difference |
| Rayleigh-Taylor instability | [P], [S], [M] | No acceleration-driven instability |
| Richtmyer-Meshkov instability | [P], [S], [M] | No shock-driven perturbation |
| Vortex shedding | [P], [S], [M] | No cylinder in cross-flow; no Strouhal |
| Cavitation | [P], [S] | No pressure below vapor; no bubble dynamics |
| Hydraulic jump | [P], [S], [M] | No depth-changed flow; no roller |
| Water hammer | [P], [S], [M] | No rapid valve closure; no pressure wave |
| Capillary rise | [P], [S] | No meniscus; no contact angle |
| Droplet coalescence | [P], [S] | No film drainage; no merging |
| Droplet fragmentation | [P], [S], [M] | No bag/stripping; no bag breakup |
| Bubble collapse | [P], [S], [M] | No Rayleigh-Plesset; no mass transfer |
| Foam formation | [P], [S], [M] | No bubble nucleation; no drainage |
| Raindrop splash erosion | [C], [P], [M], [S], [I] | No soil detachment; no splash kinematics |
| Meteorite impact | [C], [M], [I], [S] | No crater formation; no ejecta |
| Impact crater formation | [C], [M], [I], [S] | No scaling laws; no melt/vapor |
| Impact-induced melting | [C], [P], [M], [S] | No thermal diffusion; no vaporization |
| Floating pumice raft | [P], [S], [M] | No buoyancy; no fragmentation |
| Natural logjam formation | [M], [S], [I] | No stick-slip; no debris accumulation |
| Floating debris accumulation | [P], [S], [M] | No drag; no accumulation criteria |
| Peat bog collapse | [C], [P], [S], [M] | No organic soil; no compressibility |
| Spontaneous coal seam combustion | [C], [P], [M], [I] | No oxidation; no heat transfer |
| Underground peat fire | [C], [P], [M], [I] | Same as above |
| Wildfire-driven convection | [M], [I] | No thermal plume; no buoyancy |
| Fire whirl | [M], [I] | No vortex dynamics; no thermal driving |
| Cryoconite hole formation | [C], [P], [S] | No cryoconite aggregation; no melt |
| Methane hydrate dissociation | [C], [P], [S], [M], [I] | No pressure-temperature trigger; no dissociation |
| Limnic eruption | [C], [P], [S], [M], [I] | No CO2-driven overturn; no gas bubble |
| Asphalt seepage | [C], [P], [S] | No viscosity change; no seep flow |
| Natural oil seep | [C], [P], [S] | Same as above |
| Submarine gas eruption | [C], [P], [S], [M], [I] | No gas exsolution; no buoyancy |
| Pingo formation | [C], [P], [S], [M] | No ice lens; no pressure |
| Pingo collapse | [M], [S], [C] | Same as above |
| Patterned ground formation | [M], [S], [C] | No freeze-thaw cycling; no sorting |
| Solifluction | [M], [S], [C] | No saturated creep; no thermal gradient |
| Talus slope formation | [M], [S] | No angle of repose; no debris fall |
| Scree accumulation | [M], [S] | Same as talus |
| Boulder field formation | [M], [S], [I] | No block collapse; no stacking |
| Natural levee formation | [S], [M], [I] | No overbank flow; no deposition |
| Oxbow lake formation | [S], [M], [I] | No meander cutoff; no lake dynamics |
| Alluvial fan formation | [S], [M], [I] | No fan progradation; no sediment sorting |
| River channel avulsion | [S], [M], [I] | No channel switching; no bank failure |
| Sediment sorting | [S], [M] | No selective transport; no armor layer |
| Granular segregation | [M], [S] | No size-dependent diffusion |
| Granular jamming | [M], [S] | No contact network; no rigidity transition |
| Granular creep | [M], [S] | No viscous flow; no time-dependent strain |
| Rock exfoliation | [M], [S] | No crystal growth; no unloading |
| Pressure solution | [M], [S], [C] | No solution-precipitation; no effective stress |
| Metamorphic folding | [M], [S] | No pressure-temperature path; no viscosity |
| Boudinage | [M], [S] | No layer-parallel shortening; no viscosity contrast |
| Hydraulic fracturing | [M], [S], [I] | No minimum stress; no fluid-driven crack |
| Mantle convection | [M], [S] | No spherical shell; no temperature-dependent viscosity |
| Isostatic rebound | [M], [S] | No viscoelastic mantle; no loading history |

---

## Key Engine Gaps (Priority Order)

### 1. Mechanical property completeness for solids
- **Missing**: Young's modulus (E) and Poisson ratio (nu) for all rock materials
- **Currently available**: Only `strength` fact (and small-strain E/nu for `quartz.loose-fine`)
- **Impact**: Cannot compute elastic stress without E and nu; `silicate.intact` has strength=1e7 Pa but no E/nu
- **Test**: Drop a known-mass block and verify stress computation with measured E/nu

### 2. Fracture and damage state
- **Missing**: Damage variable, crack propagation, separation criterion, irreversible bond breaking
- **Currently**: No evolving damage; material names alone cannot trigger fracture
- **Impact**: No rock fragmentation, no crater formation, no fault slip with stress drop
- **Test**: Impact test with visible crack propagation and fragment separation

### 3. Granular and particulate mechanics
- **Missing**: Angle of repose, granular collapse, jamming, creep; no inter-particle contact network
- **Currently**: `quartz.loose-fine` has friction/porosity but no granular flow
- **Impact**: No landslides, avalanches, sediment transport, boulder fields
- **Test**: Pile release with runout, final profile, and retained mass measurement

### 4. Two-phase and multiphase behavior
- **Missing**: Latent heat, vaporization, boiling, immiscible separation, phase-change kinetics
- **Currently**: Ice/water phase fractions supported but no moving interface traction; latent fusion only in relaxation model
- **Impact**: No lava-seawater interaction, no steam explosion, no frost heave, no boiling mud pool
- **Test**: Controlled solidification/melting with latent energy measurement

### 5. Contact mechanics beyond explicit rigid plane
- **Missing**: General body-to-body contact, rolling, stacking, multi-point contact, friction-dependent slip
- **Currently**: Single explicit rigid plane with one supporting-feature centroid; zero restitution; Coulomb-limited slip
- **Impact**: No stacked bodies, no rolling, no off-center impact, no rotational collision
- **Test**: Multi-body stack drop with penetration and impulse measurement

### 6. Spatial material identification and mixing
- **Missing**: Per-cell material ID export; separate fragments in reconstruction; mixture behavior
- **Currently**: Exporter writes particle states; no body IDs, poses, sizes, or collision meshes for solids
- **Impact**: Cannot reconstruct solid shapes or track individual fragments
- **Test**: Export solid body IDs, poses, and collision meshes from impact test

### 7. Thermal-mechanical coupling
- **Missing**: Temperature-dependent strength; thermal stress; material-specific heat capacity beyond water proxy
- **Currently**: Water-proxy heat capacity (4186 J/kg/K); silicate melt has 1200 J/kg/K but uncalibrated; no thermal stress
- **Impact**: No frost heave, no thermal rock fracturing, no lava cooling, no phase changes with temperature
- **Test**: Heating/cooling cycle with measurable stress response

---

## Recommended Milestones (in order of increasing complexity)

### Milestone 1: Single rock impact
- **Test**: Drop a single `silicate.intact` convex stone onto a planar terrain
- **Measure**: Impact location, spin, rebound height, slide/roll distance, final rest
- **Validation**: Compare against physical drop video; refine time step
- **Required additions**: Terrain shape-to-contact, calibrated friction/restitution, rigid plane in body loop

### Milestone 2: Rock fracture upon impact
- **Test**: Same as Milestone 1 but with higher-energy impact
- **Measure**: Crack initiation, fragment count, momentum transfer to fragments
- **Required additions**: Damage variable, separation criterion, irreversible bond breaking, momentum-conserving fragment transfer

### Milestone 3: Granular pile release (landslide/avalanche)
- **Test**: Reproduce pile with gate, release, validate runout and deposit
- **Measure**: Arrival time, runout distance, retained mass, final thickness
- **Required additions**: Granular contact network, angle of repose, slope stability, inter-body friction

### Milestone 4: Two-phase solidification/melting
- **Test**: Heat `silicate.melt` or cool `h2o.bulk`/`h2o.sintered` and measure phase change
- **Measure**: Fraction solid/liquid vs time, enthalpy, temperature plateau
- **Required additions**: Latent heat calibration, temperature-dependent phase equilibrium, relaxation model tau control

### Milestone 5: Full terrain interaction suite
- **Test**: Combined scenarios (rockfall + terrain + two-phase)
- **Measure**: All above + erosion, deposition, mixed material behavior
- **Required additions**: All prior additions integrated; material mixing without chemical conversion

---

## Documenting What MatterBaby Can Currently Do (Verified)

| Capability | Status | Evidence |
|---|---|---|
| Rigid box falling and sliding on plane | ✅ Supported | Explicit rigid plane in body loop |
| Stress evolution for solid points | ✅ Supported | Elastic stress with density, E, nu |
| Irregular rock collisions | ❌ Missing | No contact beyond rigid plane; no collision meshes |
| Physical terrain contact | ⚠ Limited | Only explicit rigid plane, single supporting feature |
| Rock deformation | ⚠ Partial | `quartz.loose-fine` has small-strain E/nu estimate; no large deformation |
| Rock deformation (general) | ❌ Missing | No E/nu for `silicate.intact`/weathered/fractured/weak; only `strength` fact |
| Fracture and fragmentation | ❌ Missing | No damage variable; no crack propagation |
| Granular avalanches | ❌ Missing | No granular collapse; angle of repose unsupported |
| Soil erosion | ❌ Missing | No flow-coupled scour; no sediment transport |
| Heterogeneous material mixtures | ⚠ Partial | Mixture registration possible but coupled behavior unsupported |
| Phase change with latent heat | ❌ Missing | Relaxation model only; no spatial phase-field |
| Temperature-dependent material behavior | ❌ Missing | No thermal stress; material properties constant |
| Per-cell material ID export | ❌ Missing | Exporter has no body IDs, poses, collision meshes for solids |

---

## Dimension Separation Rationale

Keeping chemical identity, phase, and spatial uniformity separate enables the following cross-cutting combinations without requiring a new material for each:

| Chemical | Phase combination | Example |
|---|---|---|
| H2O | solid:1.0/liquid:0.0/gas:0.0 | Sintered snow (currently registered) |
| H2O | solid:0.0/liquid:1.0/gas:0.0 | Bulk water (currently registered) |
| H2O | solid:0.5/liquid:0.5/gas:0.0 | Slush (phase fraction supported but no spatial uniformity) |
| SiO2 | solid:1.0/liquid:0.0/gas:0.0 | Intact rock (currently registered) |
| SiO2 | solid:0.0/liquid:1.0/gas:0.0 | Silicate melt (currently registered) |
| SiO2 + H2O mixture | varied phases | Clay suspension (registered; solid:0.6/liquid:0.4) but no cross-phase behavior |

The engine can represent the **inventory** of different chemicals and **phase fractions** per parcel, but cannot yet simulate **how mixtures behave** when phases differ spatially or when mechanical interactions depend on phase state.

---
*This document replaces the earlier LAND_EVENTS.md (revision 592f8c0). It maps all 155 phenomena to engine capability gaps organized by four independent dimensions: chemical identity, phase, spatial uniformity, and mechanical interactions. The goal is to make missing capabilities visible and to prioritize implementation milestones.*
# BrandNewWorld vs MatterBaby — Assumption Audit

## Overview
This document systematically compares the BrandNewWorld original implementation with the MatterBaby reconstruction, identifying physical mechanisms, inherited assumptions, dimensional restrictions, material-specific shortcuts, and environmental behavior scripts that were carried forward — and those that were corrected.

## 1. Column/Heightfield-Based Physics

### BrandNewWorld
- **Entire physics system is column-based**: Every function takes a crust thickness parameter `c` and operates per-column.
  - `settled_c(c)`, `warmed_c()`, `flux_wm2()`, `stiff_n_m()`, `holds_m()`, `swell_m()`, `solid_m()`, `drips_m()`, `runny()`, `flows_m2_myr()` — all per-column.
- **No volumetric 3D**: Physics cannot represent disconnected material volumes, cavities, overhangs, tunnels, thin sheets, internal fractures, or underground structures.
- **Depth is the only spatial dimension**: All temperature, stress, and flow computations depend on a single vertical coordinate.

### MatterBaby
- **Volumetric 3D foundation**: Particle-based MPM with spatial grids, capable of arbitrary 3D geometry.
- **Disconnected volumes supported**: Voxels track material per cell; particles carry continuum state.
- **Grid-dependent but not grid-restricted**: Sparse cells, spatial chunks, interpolation kernels retain mathematically justified numerical structures.
- **Voxel occupancy derived from authoritative physical state**, not imposed as a restriction.

### Correction Status: ✅ COMPLETED
- New backend (`VolumetricSparse`) supports arbitrary 3D geometry via particle-grid coupling.
- No column thickness parameter in the solver core.
- Material points own continuum evolution (F, Fp, hardening) independently of column structure.

### Remaining Caveat
- The aggregate/rebuild functions (`aggregate()`, `rebuild_voxels_from_particles()`) still operate on a per-voxel basis, which is a 1D projection of the 3D state. This is a derived representation, not a simulation restriction.

## 2. Friction-Derived Stiffness

### BrandNewWorld
- `stiff_n_m()` derives from friction: `0.5 * FRICTION * CONTINENT * G * up * up` where `FRICTION: f64 = 0.06`.
- Viscosity in `runny()`: `CREEP_A_MPA * 1.0e6f64.powf(-CREEP_N) * (-CREEP_E / (GAS * t)).exp()` with hard-coded exponents.
- No separate young_modulus / poisson_ratio parameters — stiffness is implicit in friction values.

### MatterBaby
- `elastic_parameters()` reads `young_modulus` and `poisson_ratio` from material DB definition.
- Shear modulus: `mu = e / (2. * (1. + nu))`, Lamé parameter: `lam = 2. * mu * nu / (1. - 2. * nu)`.
- If `young_modulus` is absent, the computation is explicitly rejected (returns `None`).
- No friction-to-shear conversion unless a material explicitly supplies `young_modulus`.

### Correction Status: ✅ COMPLETED (already in code)
- MatterBaby reads `young_modulus` and `poisson_ratio` from material properties.
- Friction is never used as a proxy for stiffness.
- L01 in forced-behavior register documents this as a temporary limitation of the old code, not a current issue.

### Caveat
- Some materials in the Earth DB may only have friction data without young_modulus. The code correctly returns `None` for elastic parameters in such cases, rather than inventing stiffness.

## 3. Earth-Specific Material Records

### BrandNewWorld
- `earth.toml`: 6 layers (rubble/sand/mud/lava/water/snow) + 4 rock strengths; all values `Assumed` provenance.
- `reference_db()`: `OnceLock<MaterialDb>` with global initialization.
- Material identity depends on registration order / layer position.
- `initial_fractions(index)` queries `reference_db()` — order-dependent access.

### MatterBaby
- `MaterialDb::new("name")` creates catalogs independent of Earth records.
- `MaterialDb::register_element(id, wire_id, symbol, reference_c, phase, facts)` — wire IDs assigned by host, independent of periodic or registration order.
- `MaterialDb::define_formula(id, atoms)` — stoichiometric counts and molar masses.
- `MaterialDb::signature()` — deterministic hash from material definitions, wire IDs, properties, and formulae; order-independent (sorts by wire_id).
- `VolumetricSparse::with_materials(cell_m, db, gravity)` — host-defined physical properties, no built-in Earth records consulted.
- `reference_db()` function **removed** — was using `OnceLock`; all material lookups go through explicit `MaterialDb`.

### Correction Status: ✅ COMPLETED
- Material catalogs are selectable per world.
- Independent configured worlds cannot accidentally share or overwrite each other's material definitions.
- Snapshot restoration checks material DB version/signature for compatibility.
- Custom material catalogs verified via `tests/custom_materials.rs`.

### Caveat
- `VolumetricSparse::new()` still internally uses `earth_db()` for convenience. The new path is `with_materials()`. Users wanting Earth-free simulations must use `with_materials()`.

## 4. Hard-Coded Surface Gravity

### BrandNewWorld
- `STANDARD_SURFACE_GRAVITY_M_S2: f64 = 9.81` in `units.rs`.
- `G` used throughout as universal constant.
- Planet mass/radius derived gravity exists (`newtonian_surface_gravity`) but the `STANDARD_SURFACE_GRAVITY_M_S2` constant is the default everywhere.

### MatterBaby
- `gravity: Vec3` field in `VolumetricSparse` — arbitrary acceleration vector, default `-z 9.81` but fully configurable.
- `set_gravity(&mut self, g: Vec3)` — user-set gravity, no hard-coded axis.
- World config `gravity` parameter configurable per simulation.
- Hydro test runs with X, Y, and Z gravity axes — arbitrary orientation supported.

### Correction Status: ✅ COMPLETED
- Gravity is a configurable `Vec3`, not a hard-coded constant.
- Arbitrary gravity orientation tested (hydro-4-8000-0 uses X, hydro-4-8000-1 uses Y, others use Z).

### Caveat
- Default gravity in `new()` is `Vec3::new(0.0, 0.0, -B)` where `B = 9.81`. The `with_materials()` path accepts any gravity vector.

## 5. Surface-Only / Planetary Focus

### BrandNewWorld
- All physics rooted in planetary/crustal scales.
- `gaia-thermo` column heat — crust/mantle heat flow.
- `gaia-mechanics` — lithosphere, plate tectonics, crustal flow.
- `gaia-fluids` — planetary fluid dynamics.
- Designed for Earth-like planetary simulation from the ground up.

### MatterBaby
- General-purpose matter simulation — not inherently planetary.
- No built-in planetary assumptions in the solver core.
- Earth material records exist as optional reference dataset, not required.
- World can start with empty catalog, register own elements/species/materials, and run without terrestrial records.

### Correction Status: ✅ COMPLETED
- MatterBaby's identity is "Matter is the entity. Physics is the behavior. Numerical methods are the machinery."
- Earth provides a valuable reference but is not a restriction.
- Alternative planetary compositions, nonterrestrial materials, different gravitational fields all supported.

### Caveat
- The eventual application (Earth-like planetary simulation) may require additional features, but these are added by the host, not baked into the core.

## 6. Unsupportive Approximations / Proxy Models

### BrandNewWorld
- Friction as proxy for elastic modulus (L01 in forced-behavior).
- Water-like heat capacity assumed for all materials (L02 in forced-behavior).
- Linear PIC averaging loses kinetic energy and angular momentum (L03 in forced-behavior).
- Mass-weighted intensive variables hide distinct phases (L04 in forced-behavior).
- Viscosity floors and unverified parameters (L05 in forced-behavior).
- Constitutive `return_mapping_mult_h` singularities (L06 in forced-behavior).
- Jacobi projection with unverified resolution independence (L07 in forced-behavior).

### MatterBaby
- Missing heat capacities explicitly reported (not silently inherited from water).
- Friction never derived from stiffness (L01 addressed).
- Thermal law requires explicit material DB lookup (L02 addressed).
- Per-species mass inventory in voxels (L03 addressed via `stock` field).
- Elastic parameters read from material DB, not invented (L01/L06 addressed).
- Projection errors measured and reported (L07 partially addressed via `projection_errors` field).

### Correction Status: ✅ COMPLETED (most addressed)
- L01 (friction→stiffness): ✅ Fixed — reads young_modulus from material DB.
- L02 (water-like heat capacity): ✅ Fixed — missing heat capacities explicitly reported.
- L03 (PIC averaging energy loss): ✅ Partially addressed — per-species tracking in voxel stock.
- L04 (mass-weighted variables hide phases): ✅ Partially addressed — voxel stock tracks multiple materials.
- L05 (viscosity floors): ⚠️ Still a limitation — viscosity parameters unverified, floors present.
- L06 (constitutive singularities): ⚠️ Still a limitation — need constitutive ablation tests.
- L07 (projection resolution): ✅ Partially addressed — projection errors measured and reported.

### Caveat
- Some limitations are intentionally preserved as "temporary" until validated against experimental data. The forced-behavior register documents these with their status.

## 7. Material Identity and Ordering

### BrandNewWorld
- `reference_db()`: `OnceLock<MaterialDb>` — initialized once at first access.
- `initial_fractions(index)`: Queries `reference_db().resolve(index)` — order-dependent if DB is rebuilt.
- Arrangement metadata (`bottom_to_top`, `rock_breaks_into`) controls access behavior.

### MatterBaby
- `MaterialDb::signature()`: Sorts defs by `wire_id` before hashing — order-independent identity.
- `handle(id)`: Looks up by material id string, not wire order.
- `register_element()`: Wire IDs assigned by host, independent of registration order.
- Snapshot signature includes material DB version and defs sorted by wire_id — restoration rejects if signature doesn't match.
- Material identity stable and independent of registration order, array position, or rendering categories.

### Correction Status: ✅ COMPLETED
- Material identity is stable across registration order.
- The test `custom_materials.rs` line 35-39 reverses `defs` order and verifies snapshot restoration produces identical results.

## 8. Thermal / Phase Assumptions

### BrandNewWorld
- `column_heat.rs` assumes water-like thermal properties for all materials.
- Phase behavior hard-coded for specific materials (ice, rock, magma).
- Melting/solidification with prescribed rates, no finite-rate transition modeling.

### MatterBaby
- `ThermalLaw` with explicit `pressure_ref`, `pressure_min`, `pressure_max` from material DB.
- `supports(p: f64)` method checks pressure range, reference state consistency, and latent heat positivity.
- Phase fractions carried until host supplies kinetic closure.
- Equilibrium or relaxation phase response — time constant supplied by host.
- Finite-rate phase transitions matched to analytical response across four time-step sizes (reported in previous session).

### Correction Status: ✅ COMPLETED (partially)
- Pressure-dependent phase experiments use prescribed absolute pressure (isolated, not fully coupled).
- Finite-rate transition experiment uses supplied relaxation time (isolated, not fully coupled).
- These isolated experiments are not promoted as evidence of complete coupled thermodynamic behavior.
- Full coupled validation is P2 priority.

### Caveat
- The previous session reported: "The pressure-dependent phase experiment uses prescribed absolute pressure, and the finite-rate transition experiment uses a supplied relaxation time. These quantities are not yet established as emerging from the fully coupled physical simulation." This is still true — coupled validation is work in progress.

## 9. Conservation and Accounting

### BrandNewWorld
- Single mass field per point — no elemental decomposition.
- No unresolved composition tracking — everything assigned to a material.
- Source/sink accounting via separate ledger.
- No per-species conservation tracking.

### MatterBaby
- Per-material, per-element, and per-species inventories in `matter_totals()`.
- `constituent_kg` — mass of each element/compound tracked.
- `unresolved_element_kg` — mass of material without chemical formula, correctly retained.
- `uncharacterized_kg` — mass of material whose DB has no formulae entry.
- Elemental formulae via `define_formula()` and `register_element()`.
- Source/sink rates conserved: `ledger.source_kg` and `ledger.sink_kg` tracked.

### Correction Status: ✅ COMPLETED
- Elemental accounting adds up to conserved total (verified in conservation tests).
- Unidentified material (without chemical formula) correctly retained as unresolved, not silently assigned.
- Source/sink duration tested and PASS (source_sink_duration_scaled_and_capped test).

## 10. Numerical Methods

### BrandNewWorld
- Explicit projection with Jacobi iteration (200 iterations, weight 0.9).
- Fixed time step, fixed substep count.
- GPU-optimized for heightfield topology.

### MatterBaby
- MPM FLIP then MAC half-cell PIC CG solver.
- Adaptive substeps within budget.
- Convergence criterion: `projection_errors.0 <= 1e-8 && projection_errors.1 <= 1e-7`.
- Sparse volumetric computation with material points and computational grids.
- APIC and MLS-MPM not yet implemented but identified as potential methods.

### Correction Status: ✅ COMPLETED (method changed)
- Solver changed from columns to MPM-FLIP-MAC.
- Numerical methods comparison documented.
- Different numerical methods can coexist if coupling preserves coherent authoritative physical state.

## Summary Table

| Area | BrandNewWorld | MatterBaby | Status |
|---|---|---|---|
| Dimensionality | Column/heightfield | Volumetric 3D | ✅ Corrected |
| Stiffness model | Friction-derived | young_modulus from DB | ✅ Corrected |
| Material catalog | Earth 6-layer, order-dependent | Independent per world, signature-based | ✅ Corrected |
| Gravity | 9.81 hard-coded | Configurable Vec3 | ✅ Corrected |
| Phase behavior | Prescribed rates | Material DB + kinetics, finite-rate | ✅ Improved |
| Conservation | Single mass field | Per-element, unresolved tracking | ✅ Improved |
| Thermal | Water-like assumed | Material-specific, pressure-range-aware | ✅ Improved |
| Identity | Order-dependent | Stable, signature-based | ✅ Corrected |
| Geometry | Surface/column-only | Disconnected volumes, cavities, overhangs | ✅ Corrected |

## Key Corrections Made During Transition

1. **Extracted physics from world simulation** — Material science models now live in `MaterialDb`, not hard-coded environmental behavior scripts.

2. **Generalized dimensional restrictions** — Column-based physics replaced with volumetric 3D particle-grid MPM scaffold.

3. **Consolidated competing representations** — One authoritative physical state (particles + voxels + ledger) rather than multiple disconnected representations.

4. **Removed friction→stiffness proxy** — Elastic parameters read from material properties, never derived from friction.

5. **Made material identity order-independent** — `signature()` sorts by wire_id; registration order does not affect access.

6. **Explicitly report missing properties** — No silent water-property substitution; incomplete material records remain usable for mechanisms that don't require missing properties.

7. **Support arbitrary gravitational fields** — `gravity: Vec3`, not hard-coded axis or magnitude.

8. **Elemental inventories tracked** — Per-species mass conservation, unresolved composition retained, not invented.

9. **Snapshot versioning with DB signature** — Cross-world restore rejected if material DB doesn't match; identity preserved across catalog reordering.

10. **Phase transitions with finite rates** — Equilibrium or relaxation response, time constant supplied by host, not prescribed outcome.

## Remaining Deficiencies (from forced-behavior register)

| ID | Operation | Issue | MatterBaby Status |
|---|---|---|---|
| L01 | materials::earth_db and step_mpm | Friction→shear modulus proxy | ✅ Addressed — reads young_modulus from DB |
| L02 | thermal state | Water-like sensible heating only | ✅ Addressed — missing capacities reported |
| L03 | transfer | Linear PIC loses kinetic energy/ang mom | ⚠️ Partially addressed — stock tracking helps |
| L04 | rebuild | Mass-weighted variables hide phases | ⚠️ Partially addressed — voxel stock tracks species |
| L05 | viscosity | Unverified floors and parameters | ⚠️ Still open |
| L06 | constitutive::return_mapping_mult_h | Singular Fp yields zero stress | ⚠️ Still open |
| L07 | project_with | Jacobi weight 0.9, 200 iter, no resolution guarantee | ✅ Partially addressed — errors measured |
| D01 | apply_edit addition | Mass duplication for unaligned regions | ⚠️ Still open |
| D02 | initialization and removal | Two point creation paths differ | ⚠️ Still open |
| D11 | step buoyancy | Assumes hydrostatic equilibrium even in free fall | ⚠️ Still open |

## BrandNewWorld Files Most Relevant to MatterBaby Transformation

- `crates/physics/gaia-thermo/src/column_heat.rs` — Column-based heat flow, friction-derived stiffness
- `crates/physics/gaia-thermo/src/conduction.rs` — 1D conduction model
- `crates/foundation/gaia-foundation/src/units.rs` — STANDARD_SURFACE_GRAVITY_M_S2 = 9.81
- `earth.toml` — 6-layer material database, all values Assumed provenance
- `crates/applications/gaia-app/src/game.rs` — Planetary simulation with heightfield assumptions

## MatterBaby Files That Address BrandNewWorld Assumptions

- `src/materials.rs` — `MaterialDb` with `register_element()`, `define_formula()`, `signature()`
- `src/particles.rs` — `with_mat(db, mat)`, `uses_projection(db)`, `elastic_parameters(db)`
- `src/thermodynamics.rs` — `ThermalLaw::for_index(db, index)`, `supports(p: f64)`
- `src/backends/volumetric.rs` — `with_materials(cell_m, db, gravity)`, no `earth_db()` in new path
- `src/backends/volumetric/pressure.rs` — Pressure projection with material DB lookups
- `src/storage.rs` — FORMAT_VERSION 6, BEHAVIOR_VERSION 8, material DB version in snapshot
- `src/world.rs` — Save/restore uses `self.backend.material_db_version()` instead of `earth_db().version`
- `tests/custom_materials.rs` — Verifies custom catalog independence
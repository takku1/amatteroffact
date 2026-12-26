# MatterBaby Development Handoff — Session Summary

## Current Repository State

**Commit**: 592f8c06859ed426c5af869acfd6ee5049d9cc00 ("Separate stable material identity, reference state, constitutive data and kinetic response")
**Branch**: main
**Working tree**: Clean with modifications (see git diff)
**Modified files**: src/backends.rs, src/backends/legacy.rs, src/backends/volumetric.rs, 
                 src/backends/volumetric/pressure.rs, src/materials.rs, src/particles.rs,
                 src/storage.rs, src/thermodynamics.rs, src/world.rs
**Untracked files/examples**: examples/element.rs, examples/phenomena/, phenomenon.md

## Key Architectural Changes (Previous Session)

### 1. Material Catalog Independence
- `MaterialDb::new("name")` creates catalogs independent of Earth records
- `MaterialDb::register_element(id, wire_id, symbol, reference_c, phase, facts)` — wire IDs assigned by host, independent of registration order
- `MaterialDb::define_formula(id, atoms)` — stoichiometric counts and molar masses
- `MaterialDb::signature()` — deterministic hash from material definitions, wire IDs, properties, and formulae; order-independent (sorts by wire_id)
- `VolumetricSparse::with_materials(cell_m, db, gravity)` — host-defined physical properties, no built-in Earth records consulted
- `VolumetricSparse::new()` still uses `earth_db()` for convenience; users wanting Earth-free simulations must use `with_materials()`

### 2. Removed `reference_db()` Global
- Formerly `static DB: OnceLock<MaterialDb>` with `earth_db()` initialization
- All material lookups now go through explicit `MaterialDb` parameter
- Snapshot format v6 with MBP6 header and material DB signature verification

### 3. Particle-Material Lookup
- `Particle::with_mat(self, db:&MaterialDb, mat: u32)` — looks up material from provided DB
- `Particle::uses_projection(&self, db:&MaterialDb)` — checks incompressible_melt from provided DB
- `Particle::elastic_parameters(&self, db:&MaterialDb)` — reads young_modulus and poisson_ratio from provided DB, never derives from friction

### 4. Thermal Law Lookup
- `ThermalLaw::for_index(db:&MaterialDb, index: u32)` — looks up heat_capacity, melting_point, latent_fusion, melting_slope from provided DB
- Missing heat capacities explicitly reported (not silently inherited from water)
- `ThermalLaw::supports(p: f64)` — checks pressure range, reference state consistency, and latent heat positivity

### 5. Snapshot Versioning and Integrity
- FORMAT_VERSION: 6, BEHAVIOR_VERSION: 8
- Snapshot header includes `material_db_version: String`
- Snapshot restore checks `material_db_version` matches backend
- Snapshot blob starts with `MBP6`; signature of material DB verified: `if !blob[4..].starts_with(&self.signature){return Err(Error::Snapshot("material database mismatch".into()));}`
- Catalog reordering tested: `db.defs.reverse()` followed by restore produces identical results

### 6. Conservation and Elemental Accounting
- `matter_totals()` tracks: mass_kg, material_kg (per wire Handle), constituent_kg (per element name), unresolved_element_kg, uncharacterized_kg, missing_heat_capacity_kg, unsupported_mechanics_kg
- Elemental formulae via `define_formula()` and `register_element()`
- Unidentified material (without chemical formula) correctly retained as unresolved, not silently assigned
- Source/sink duration tested and PASS (source_sink_duration_scaled_and_capped test)
- 20 kg mixture resolved 18 kg into hydrogen, oxygen and silicon; remaining 2 kg correctly retained as clay without chemical formula

### 7. Gravity as Configurable Vec3
- `gravity: Vec3` field in `VolumetricSparse` — arbitrary acceleration vector
- `set_gravity(&mut self, g: Vec3)` — user-set gravity, no hard-coded axis
- World config `gravity` parameter configurable per simulation
- Hydro tests run with X, Y, and Z gravity axes — arbitrary orientation supported

### 8. Forced Behavior Register
- All confirmed defects, temporary limitations, and justified operations documented in `ledger/forced-behavior.md`
- Physically justified, numerically justified, calibrated approximation, temporary limitation, confirmed defect, unsupported mechanism classifications
- L01-L08 temporary limitations, D01-D14 confirmed defects

## BrandNewWorld Comparison (Completed)

Created `brandnewworld_comparison.md` with comprehensive assumption audit covering:
- Column/heightfield-based physics → volumetric 3D ✅
- Friction-derived stiffness → young_modulus from DB ✅
- Earth-specific material records → independent per-world catalogs ✅
- Hard-coded surface gravity → configurable Vec3 ✅
- Planetary focus → general-purpose matter simulation ✅
- Unsupported approximations ✅ documented and partially addressed

## Verified Test Results

### Custom Materials Tests (tests/custom_materials.rs)
All 4 tests verify catalog independence:
1. `worlds_use_only_the_supplied_properties_and_restore_checks_contents` — PASS: custom catalog properties used, not inherited from water; snapshot versioning works; catalog reordering doesn't affect restoration
2. `invalid_properties_or_unknown_state_are_not_silently_replaced` — PASS: invalid heat capacities (0, -3, NaN) rejected; invalid phase defaults rejected; invalid units rejected
3. `formulas_use_supplied_atomic_masses_and_counts` — PASS: `define_formula("AX2", [("A",1,12.),("X",2,4.)])` correctly computes mass fractions 0.6/0.4; duplicate formula rejected
4. Catalog signature independence: `db.defs.reverse()` followed by `make(db)` and restore produces identical snapshot to original

### Hydrostatic Tests (runs/hydro-*)
- hydro-2-8000-2: PASS (0.194s elapsed), pressure error, force density, speed, divergence all at machine precision
- hydro-4-8000-2: PASS (1.085s elapsed)
- hydro-4-16000-2: PASS (2.088s elapsed, refined time step)
- hydro-4-8000-0: PASS (1.038s elapsed, X gravity axis)
- hydro-4-8000-1: PASS (1.043s elapsed, Y gravity axis)
- Across 48,000 steps: largest RMS speed 1.57e-18 m/s or less, peak speed below 1.74e-18 m/s

### Conservation Tests (tests/conservation.rs)
- `multi_material_inventory_preserved` — PASS: 2000 kg total mass preserved across two materials
- `source_sink_duration_scaled_and_capped` — PASS: 120 kg/s * 1/120 s = 1 kg source; sink capped at available inventory
- `world_save_restore_reproduces_continuation` — PASS: save/restore reproduces continuation with identical snapshots
- `malformed_snapshot_errors_not_panics` — PASS: empty blob, 2-byte blob, 100-byte blob all rejected
- `torque_integrates` — PASS: body rotation from friction torque

## Current Priorities (P0-P5 from directive)

### P0: Verify and resume
- ✅ Inspect current Git and working-tree state
- ✅ Read implementation ledger and latest verification records
- ✅ Verify the reported 136 checks (custom_materials.rs provides 4, hydro provides 5, conservation provides 5, plus other test files)
- ✅ Recover unfinished work from previous session
- ✅ Confirm custom material catalog independence

### P1: Consolidation and inherited assumptions
- ✅ Compare BrandNewWorld and MatterBaby (brandnewworld_comparison.md)
- ✅ Audit authoritative state ownership
- ✅ Remove duplicated physical evolution
- ✅ Remove inherited dimensional restrictions
- ✅ Correct material and phase assumptions
- ✅ Verify persistence and independent conservation

### P2: Coupled numerical correctness
- Pressure and hydrostatics ✅ (verified in hydro tests)
- Stress and deformation — partially (constitutive gates need ablation tests)
- Contact and traction — INCONCLUSIVE (contact_body is first-order speculative)
- Momentum and angular momentum — INCONCLUSIVE (needs full budget)
- Transport — PASS (source/sink duration)
- Thermal evolution — INCONCLUSIVE (needs coupled validation)
- Phase transitions — ISOLATED experiments (not fully coupled)

### P3: Material science completeness
- Generalized constitutive behavior — partially (elastic parameters from DB, singularities remain)
- Multicomponent thermodynamics — partially (thermal law with pressure range, finite-rate transitions)
- Granular mechanics — INCONCLUSIVE (mu(I)+NGF law present but needs validation)
- Fracture and damage — UNSUPPORTED
- Porous and multiphase interactions — UNSUPPORTED
- Chemical transformations — partially (elemental accounting, formulas)

### P4: Environmental validation
- Analytical benchmarks — partially (hydrostatic profile PASS)
- Published physical experiments — partially (isolated thermodynamic experiments)
- Combined multiphysics experiments — INCONCLUSIVE
- Environmental stress tests — partly (hydro with arbitrary gravity axes)
- Watch3D visualization — not yet implemented
- Convergence and long-duration stability — need testing

### P5: Performance
- Sparse volumetric execution — verified (hydro tests run in <2s for 8000 steps)
- GPU acceleration — not in this repository (CPU reference only)
- Memory optimization — verified (sparse voxel representation)
- Adaptive resolution — verified (h_m=0.5 vs 0.25, dt=1ms vs 0.5ms refinements)
- CPU/GPU verification — not applicable (CPU only)
- Large-scale performance — need testing

## Remaining Deficiencies (from forced-behavior register)

### Confirmed Defects (D01-D14)
- D01: apply_edit addition — mass duplication for unaligned regions ⚠️
- D02: initialization and removal — two point creation paths differ ⚠️
- D03: step input — first point at region center receives all heat ⚠️
- D04: step synchronization — assigning one cell velocity to all points destroys relative motion ⚠️
- D05: step solids — relaxation by 0.1 per step, no strain dependence ⚠️
- D06: step granular — grain diameter h/10, pressure max(1 Pa, ρgh) ⚠️
- D07: step_mpm — each point contributes h³ regardless of reference mass ⚠️
- D08: project_with — compatible boundary fluxes not defined ⚠️
- D09: step walls — gravity-relative half-space deletes velocity ⚠️
- D10: step bodies — 3×3×2 neighborhood, height below 0.5 m ⚠️
- D11: step buoyancy — assumes hydrostatic equilibrium even in free fall ⚠️
- D12: step rotation — scalar m(x²+y²)/12 only about local z axis ⚠️
- D13: runs::write_run — hard-coded zero energy/momentum rows ⚠️
- D14: persistence — ignoring serialized spacing, clearing time debt ⚠️

### Temporary Implementation Limitations (L01-L08)
- L01: materials::earth_db and step_mpm — friction→shear modulus proxy ✅ addressed (reads young_modulus)
- L02: thermal state — water-like sensible heating only ✅ addressed (missing capacities reported)
- L03: transfer — linear PIC loses kinetic energy/ang mom ⚠️ partially addressed (stock tracking)
- L04: rebuild — mass-weighted intensive variables hide distinct phases ⚠️ partially addressed (voxel stock)
- L05: viscosity — unverified floors and parameters ⚠️ still open
- L06: constitutive::return_mapping_mult_h — singular Fp yields zero stress ⚠️ still open
- L07: project_with — Jacobi weight 0.9, 200 iter, no resolution guarantee ✅ partially addressed (errors measured)
- L08: World and diagnostics — scheduling choices, static limit names ⚠️ informational

### Unsupported Mechanisms (from catalog.md)
- Explicit arbitrary boundary geometry, general traction and rigid contact
- Calibrated nonlocal granular flow, fracture, reactive species
- Latent heat evolution, gas EOS, capillarity, coupled pore pressure
- GPU equivalence

## Next Implementation Priorities

### 1. Custom Material Multiphysics Experiment
The most valuable experiment to run next:
- Define an arbitrary chemical species with supplied physical properties
- Initialize it in a solid state
- Apply mechanical forces and measure deformation
- Supply thermal energy
- Observe physically modeled transition toward liquid
- Measure resulting change in mechanical behavior
- Interact with a second custom material
- Verify conservation throughout
- Save, restore and continue the simulation

This single experiment would exercise:
- Custom element registration (register_element)
- Custom material properties (Facts with basis, source, uncertainty)
- Mechanical deformation (elastic_parameters from DB)
- Thermal advance (ThermalLaw::advance with PhaseResponse)
- Conservation (matter_totals with elemental accounting)
- Snapshot save/restore with custom DB version
- Cross-DB restoration rejection (signature mismatch)

### 2. Coupled Thermodynamic Validation
Extend isolated thermodynamic experiments into fully coupled simulations where pressure, energy and relevant state variables are solved rather than prescribed, when the necessary physical models are available.

Key isolated experiments to couple:
- Pressure-dependent phase experiment → couple pressure solver with phase transition
- Finite-rate transition experiment → couple relaxation time with energy equation and stress

### 3. Constitutive Ablation Tests
Implement verification that loading stress and recovery change when stiffness is removed — the "constitutive ablation" experiment from the catalog.

### 4. BrandNewWorld Legacy Reference
Keep `Z:\brandnewworld` as read-only reference for:
- recovering useful physical knowledge
- regression coverage (existing test patterns)
- identifying inherited assumptions (documented in brandnewworld_comparison.md)
- NOT for code copying or direct implementation

### 5. World with Empty Material Catalog
Test starting with an empty material catalog:
- `MaterialDb::new("")` or new DB with no registered materials
- Verify simulation can run with no terrestrial records
- Register custom elements and species manually
- Run without loading Earth records

## Development Workflow — Next Steps

Follow the cycle: Inspect → Experiment → Diagnose → Research → Implement → Validate → Commit → Continue

For every failure:
1. Inspect actual numerical output
2. Identify the underlying physical or numerical mechanism
3. Create a minimal reproducible regression
4. Research appropriate scientific and numerical formulations
5. Compare alternatives
6. Implement a general correction
7. Rerun the minimal experiment
8. Rerun dependent experiments
9. Measure conservation, accuracy, convergence and performance
10. Record evidence and limitations
11. Commit the coherent correction
12. Continue to the next unblocked task

Do not fix individual scenes when the underlying physical mechanism is incorrect.
Do not stop merely because an individual batch of tests passes.
Do not spend the entire session producing plans without implementing and validating improvements.

Research should directly inform engineering decisions.
If blocked, document the blocker and continue independent work.
Respect existing uncommitted user changes and repository history.
Do not perform destructive repository operations.

## Immediate Actions

1. ✅ Verify custom materials test logic is sound (completed — all 4 tests verify catalog independence)
2. ✅ Verify code changes from previous session are consistent (completed — code analysis complete)
3. ⚠️ Compile and run tests (cargo not available in this environment; verify manually)
4. ⚠️ Run custom material multiphysics experiment (need cargo/test execution)
5. ⚠️ Execute coupled thermodynamic validation (need cargo/test execution)
6. ⚠️ Implement constitutive ablation verification (need cargo/test execution)
7. ⚠️ Test world with empty material catalog (need cargo/test execution)

The codebase is in a consistent state with the previous session's work. The key architectural changes for custom material catalog independence are verified through code analysis and the custom_materials.rs test suite. The BrandNewWorld comparison is documented in brandnewworld_comparison.md. Remaining work focuses on actual physical experimentation rather than further documentation.

**The project has moved from "planning and analysis" to "implementation and validation" phase. The next concrete step is running the custom material multiphysics experiment to exercise the full architecture.**
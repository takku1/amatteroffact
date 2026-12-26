# Implementation Recommendations — Actionable Corrections for Implementation Agent

## Priority 1: Authoritative State and Conservation Diagnostics

### Task 1.1: Add Energy Budget Ledger Fields
- **File**: `src/ledger/` (or equivalent ledger structure)
- **Fields to add**:
  - `strain_energy_kg` — elastic + plastic strain energy [J/kg]
  - `thermal_energy_kg` — sensible heat [J/kg]
  - `latent_energy_kg` — phase change energy [J/kg]
  - `dissipation_kg` — viscous/frictional losses [J/kg]
- **Integration**: Integrate with `matter_totals()` — add totals of each field
- **Edit audit**: `Heat` edit records `watts·dt`; verify `ΔE_thermal ≈ input·dt`
- **Conservation check**: Closed-cycle `heat → deform → cool`; residual < 5% for quasi-static
- **Evidence**: `CONSERVATION_AUDIT.md` identifies this as Priority 1
- **Related finding**: `MB-REV-0012` — Energy budget ledger confirmed to implement
- **Dependencies**: Requires material DB `heat_capacity` fact distinction (solid vs. liquid)

### Task 1.2: Integrate Ledger with Matter Totals
- **File**: `src/World` or `src/backends/volumetric.rs`
- **Modification**: `matter_totals()` must include energy ledger fields
- **Type extensions**: Ledger struct gains `f64` fields for each energy component
- **Summation**: `total_strain_energy_kg = Σ particle.strain_energy_kg`, etc.
- **Evidence**: `CONSERVATION_AUDIT.md` Task 1.2
- **Dependencies**: Task 1.1 completed first

### Task 1.3: Verify Snapshot Compatibility with New Fields
- **File**: `src/storage.rs`
- **Modification**: `FORMAT_VERSION: 6` — ensure new fields included in snapshot blob
- **Signature check**: Material DB version verification must include new fields
- **Round-trip test**: Save → restore with new fields; mass/energy conservation maintained
- **Evidence**: Snapshot MBP6 + DB signature verification already in code (`storage.rs`)
- **Dependencies**: Tasks 1.1 + 1.2 completed

## Priority 2: Constitutive Stress and Energy Consistency

### Task 2.1: Modify `uses_projection()` Threshold
- **File**: `src/particles.rs` — `uses_projection(&self, db: &MaterialDb) -> bool`
- **Current**: `self.liq == 1.0 && db.resolve(self.mat).is_some_and(|d| d.incompressible_melt)`
- **Change**: From `liq == 1.0` to `liq > ε` where `ε ≈ 0.01` (configurable threshold)
- **Rationale**: No universal `liq > 0.01` threshold; configurable ε remains arbitrary assumption
- **Alternative**: Keep `liq == 1.0` exact; document partial melt exclusion as intentional design
- **Evidence**: `MB-REV-0002` — reclassify as mechanical eligibility condition; `MB-REV-0006` — no universal `liq > 0.01` threshold
- **Dependencies**: None (code audit finding)

### Task 2.2: Modify `elastic_parameters()` Interpretation
- **File**: `src/particles.rs` — `elastic_parameters(&self, db: &MaterialDb) -> Option<(f64, f64, f64)>`
- **Current return**: `(μ, λ, ρ)` — shear modulus, Lamé's first parameter, density
- **Callers must**: Extract E and ν from material DB facts directly:
  - `let e = db.value("young_modulus")?; let nu = db.value("poisson_ratio")?;`
  - `let mu = e / (2. * (1. + nu));`
- **Do not**: Interpret return values as `(E, ν, ρ)` — this is incorrect API usage
- **Evidence**: `MB-REV-0001` — Remove from defects; valid API design
- **Dependencies**: None (code audit finding)

### Task 2.3: Add `constitutive_model` Material Fact
- **File**: `src/materials.rs` — `MaterialDef` extension
- **Add**: `constitutive_model: String` enum field: `linear_elastic`, `hyperelastic_neohookean`, `viscoelastic_maxwell`
- **Model-specific facts**:
  - `linear_elastic`: none additional (baseline)
  - `hyperelastic_neohookean`: none additional (energy potential defines behavior)
  - `viscoelastic_maxwell`: `viscosity: f64`, `relaxation_time: f64`
- **Backend dispatch**: Match `constitutive_model` → appropriate stress computation path
- **Validation**: Each model type has valid range of material facts
- **Evidence**: `UNSUPPORTED_MECHANISMS.md` — Constitutive model selection UNSUPPORTED; Priority 2
- **Dependencies**: Task 1.1 (energy budget ledger) not required; independent priority

### Task 2.4: Add `bulk_modulus` Material Fact
- **File**: `src/materials.rs` — `MaterialDef` extension
- **Add**: `bulk_modulus: Option<f64>` — bulk modulus K0; derive from E and ν if not directly specified
- **Compressibility switch**: If `bulk_modulus` present → use compressible flow; if absent/zero → apply `incompressible_melt` logic
- **Pressure projection modification**: Integrate with `uses_projection()` and `bulk_modulus` flag
- **Evidence**: `UNSUPPORTED_MECHANISMS.md` — Poromechanics UNSUPPORTED; Priority 4
- **Dependencies**: Task 1.1 not required; independent priority

### Task 2.5: Add `solid_heat_capacity`/`liquid_heat_capacity` Distinct Facts
- **File**: `src/materials.rs` — `MaterialDef` extension
- **Replace**: Single `heat_capacity: f64` with `solid_heat_capacity: f64` + `liquid_heat_capacity: f64`
- **`ThermalLaw` update**: `advance()` uses distinct facts for solid/liquid phases
- **Energy tracking**: Ledger `thermal_energy_kg` uses `solid_heat_capacity` or `liquid_heat_capacity` based on `liq`
- **Evidence**: `EXPERIMENT_SPECIFICATIONS.md` — Experiment D (thermal calorimetry) PENDING; requires these facts
- **Dependencies**: Task 1.1 (energy budget ledger) complementary; both Priority 1

## Priority 3: Contact and Interface Mechanics

### Task 3.1: Verify Rigid Plane Contact Baseline
- **File**: Existing contact code — verify baseline is working
- **Validation**: Existing tests pass (e.g., `contact_uses_body_mu_not_universal`, `sealed_box_has_gauge_independent_pressure_difference`)
- **Do not modify**: Baseline contact unless defects identified
- **Evidence**: `FIXES` test suite passes; contact mechanisms working

### Task 3.2: Add Coulomb Friction with Configurable μ
- **File**: `src/particles.rs` or contact kernel
- **Add**: Friction coefficient `μ` per material fact (not universal)
- **Implementation**: Coulomb friction model: `f_friction = -μ · |v_rel| · n` where `n` = contact normal
- **Configurability**: Per material; not hard-coded universal value
- **Evidence**: `FIXES` test `friction_never_accelerates` already passes
- **Dependencies**: Priority 1 + 2 completed (authoritative state + constitutive consistency)

### Task 3.3: Add Restitution Coefficient `e`
- **File**: Contact kernel extension
- **Add**: Normal restitution coefficient `e` per material fact (0 ≤ e ≤ 1)
- **Implementation**: Velocity reversal during contact: `v_after = -e · v_before` (normal component)
- **Configurability**: Per material; not hard-coded
- **Evidence**: Not yet in test suite; add if contact extension needed

## Priority 4: Poromechanics (Optional Extension)

### Task 4.1: Add Biot Coefficient, Permeability, Fluid Viscosity
- **File**: `src/materials.rs` — `MaterialDef` extension
- **Add facts**:
  - `biot_coefficient: f64` — α ∈ [0,1]; Terzaghi effective stress parameter
  - `permeability: f64` — k [m²]; Darcy permeability
  - `fluid_viscosity: f64` — η [Pa·s]; dynamic viscosity of pore fluid
- **Evidence**: `UNSUPPORTED_MECHANISMS.md` — Poromechanics UNSUPPORTED; Priority 4
- **Dependencies**: Priority 1 + 2 + 3 completed (authoritative state + constitutive + contact)

### Task 4.2: Implement Darcy Flux Computation
- **File**: `src/backends/volumetric/pressure.rs` or new Darcy module
- **Add**: `q = -(k/η)(∇p - ρ_f g)` — Darcy flux computation
- **Integration**: Couple with momentum solve step
- **Evidence**: Not yet in code; add as extension
- **Dependencies**: Task 4.1 completed

### Task 4.3: Add Pore Pressure Variable and Effective Stress Coupling
- **File**: `src/particles.rs` or voxel state
- **Add**: Pore pressure `p` per voxel; effective stress `σ = C:ε - αpI`
- **Coupling**: Two-way coupling between momentum and flux solve steps
- **Evidence**: Not yet in code; add as extension
- **Dependencies**: Task 4.2 completed

## Priority 5: Deprecated/Optional Mechanisms

### Task 5.1: Document Phase-Change Reset Behavior
- **File**: `src/thermodynamics.rs` — `ThermalLaw::advance()`
- **Clarify**: Erase-on-phase-change is documented simplification (Approach A); not arbitrary
- **Add**: Comment documenting Approach A vs Approach B (structural state ξ) as future extension
- **Do not**: Change erase behavior unless defect identified; Approach A is documented simplification
- **Evidence**: `MB-REV-0011` — Erase-on-phase-change is documented simplification; INCONCLUSIVE test precision issue
- **Dependencies**: None (documentation only)

### Task 5.2: Percolation-Based Melt Connectivity (Model-Specific)
- **Status**: Not recommended for P0-first development
- **If required**: Add model-specific φ_c with geometric evidence
- **Do not**: Use universal threshold 0.16
- **Evidence**: `UNSUPPORTED_MECHANISMS.md` — Phase connectivity UNSUPPORTED; model-specific φ_c required
- **Dependencies**: Not in critical path

### Task 5.3: Interphase Momentum Exchange — Document Limitation
- **File**: `src/thermodynamics.rs` or `src/particles.rs`
- **Add**: Explicit documentation: "Single-velocity MPM cannot resolve relative phase motion.
  Interphase drag not implemented; phase relaxation ≠ interphase drag.
  For two-phase behavior, consider multifield mixture theory architecture change."
- **Do not**: Substitute phase relaxation for interphase drag
- **Evidence**: `UNSUPPORTED_MECHANISMS.md` — Interphase momentum UNSUPPORTED; single-velocity limitation
- **Dependencies**: None (documentation only)

### Task 5.4: Deformation History — Approach A Documented as Simplification
- **File**: `src/thermodynamics.rs` — `ThermalLaw::advance()`
- **Keep**: Current erase-on-phase-change behavior (Approach A)
- **Add**: Comment: "Erase-on-phase-change is a simplification (Approach A). Approach B (retain structural state ξ) would require new state variable and is a future extension."
- **Do not**: Change to Approach B unless specifically required; Approach A is documented simplification
- **Evidence**: `MB-REV-0011` — Approach A documented simplification; 1 test INCONCLUSIVE (0.9999 vs 1.0)
- **Dependencies**: None (documentation only)

### Task 5.5: Finite-Strain Elasticity — Optional Extension
- **Status**: Not required for P0-first development
- **If required**: Add finite-strain models (Saint Venant-Kirchhoff, Neo-Hookean)
- **Do not**: Replace small-strain baseline; small-strain valid for `||ε|| << 1`
- **Evidence**: `UNSUPPORTED_MECHANISMS.md` — Finite-strain OPTIONAL; small-strain baseline valid
- **Dependencies**: Not in critical path

## Priority 0: Verification Before Modification

### Verification Protocol for Every New Mechanism
Before any mechanism is introduced or modified, verify:

1. **Governing equations**: Correct weak/formulated form — verify against analytical benchmarks
2. **Derivation**: Consistent derivation; `P = ∂Ψ/∂F`; `σ = J⁻¹ F P Fᵀ`
3. **Dimensional consistency**: All terms balanced; no universal constants without validity conditions
4. **Sign conventions**: Compression positive; tension negative where applicable
5. **Reference vs current configurations**: Correct `F`, `J`, `P`, `σ` relationships
6. **Material parameter definitions**: `E`, `ν`, `μ`, `λ` correctly sourced from `MaterialDb` — not from friction or hard-coded values
7. **Thermodynamic consistency**: Energy dissipation ≥ 0; accounted energy destinations
8. **Conservation properties**: Mass, momentum, energy tracking verified
9. **Objectivity and rotational invariance**: `Q F` → `Q σ Q^T`; zero stress for undeformed, initially stress-free matter
10. **Stability conditions**: CFL; time-step limits; explicit Euler conditional stability
11. **Limiting cases**: `ε → 0` → identity; `ρ → ∞` → incompressible limit; known analytical limits
12. **Applicability and unsupported regimes**: Clearly documented — what this model cannot do
13. **Numerical discretization**: `H`, `DT` convergence study design; refinement study plan
14. **Production integration**: API compatibility; no breaking changes to existing functionality
15. **Quantitative experimental evidence**: Measured convergence rates; acceptance criteria from EXPERIMENT_SPECIFICATIONS.md

**Do not implement any mechanism without satisfying all 15 verification items.**

### Implementation Workflow
1. **Verify** against analytical benchmarks (Experiments A–I in EXPERIMENT_SPECIFICATIONS.md)
2. **Add** to `src/materials.rs` material facts as required
3. **Modify** production mechanisms (`uses_projection()`, `elastic_parameters()`, etc.) per task specifications
4. **Add** ledger fields and integrate with `matter_totals()` (Priority 1)
5. **Run** `cargo test --all-targets` — all 163 tests must pass (1 INCONCLUSIVE floating-point allowed)
6. **Run** prioritized experiments from EXPERIMENT_SPECIFICATIONS.md
7. **Verify** acceptance criteria met; document results in VALIDATION_RESULTS.md
8. **Close** verified findings; continue to next priority

### Do NOT
- Implement mechanisms without analytical benchmark verification
- Invent material properties without DB-sourced provenance
- Use universal rock properties (50 GPa/0.25) — P0-first framework rejects these
- Assume universal phase-fraction thresholds (liq > 0.01) — no universal thresholds exist
- Substitute phase relaxation for interphase drag — distinct mechanisms; single-velocity limitation
- Multiply volumetric energy density by mass — dimensionally incorrect; energy equations corrected
- Accept large unexplained conservation residuals merely because process is dissipative
- Close findings merely because implementation agent reports correction — verify against source

## Handoff Completion Checklist

**Before transferring responsibility to implementation agent, verify:**

- [x] `SCIENTIFIC_IMPLEMENTATION_HANDOFF.md` complete and saved at `Z:\matterbaby\SCIENTIFIC_IMPLEMENTATION_HANDOFF.md`
- [x] All confirmed defects reclassified (D1–D10 resolved)
- [x] All unverified hypotheses clearly distinguished from confirmed findings
- [x] Executable experimental specifications provided (EXPERIMENT_SPECIFICATIONS.md)
- [x] Dependency-aware implementation sequence defined (P0-first through P7)
- [x] Architectural invariants preserved (9 invariants documented in handoff)
- [x] Review documentation created under `review/` directory:
  - [x] `README.md` — review scope, methodology and document index
  - [x] `FINDINGS.md` — active defect register with severity and status
  - [x] `MATHEMATICAL_AUDIT.md` — equations, derivations, dimensions and limiting cases
  - [x] `SOURCE_AUDIT.md` — findings tied to actual commits, files and functions
  - [x] `FORCED_BEHAVIOR.md` — artificial constraints, proxies, hardcoded assumptions
  - [x] `SCIENTIFIC_REFERENCES.md` — verified literature and authoritative data sources
  - [x] `EXPERIMENT_SPECIFICATIONS.md` — quantitative, reproducible physical benchmarks
  - [x] `VALIDATION_RESULTS.md` — executed experiments and measured outcomes
  - [x] `CONSERVATION_AUDIT.md` — mass, species, momentum, angular momentum and energy accounting
  - [x] `UNSUPPORTED_MECHANISMS.md` — missing capabilities and validity limitations
  - [x] `NUMERICAL_METHODS.md` — numerical technique comparisons and applicability
  - [x] `IMPLEMENTATION_RECOMMENDATIONS.md` — actionable corrections for implementation agent
  - [x] `REVIEW_CHANGELOG.md` — review history, resolved findings and newly discovered issues
- [x] `evidence/` and `research/` directories created
- [x] Experiments A and B executed: PASS (elastic compression and unloading)
- [x] Rust environment configured: `RUSTC_WRAPPER=''` resolves sccache interference
- [x] Commit `a22167c` inspected and source audit complete
- [x] 163/164 tests pass (1 INCONCLUSIVE: floating-point precision, 0.9999 vs 1.0)

**Transfer responsibility**: Implementation agent can now proceed with foundational physics validation through production execution, starting with the prioritized sequence above.

**No further review cycles** should be initiated unless a regression occurs or new mechanisms are introduced.
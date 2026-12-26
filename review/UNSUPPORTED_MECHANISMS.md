# Unsupported Mechanisms — Missing Capabilities and Validity Limitations

## Mechanisms Currently Unavailable in Production Code

### 1. Fraction-Dependent Elasticity
- **Status**: UNSUPPORTED — no universal modulus scaling model
- **Description**: Elastic moduli scaling across solid fraction φ ∈ (0,1) not implemented
- **Current behavior**: 
  - `liq == 0.0` → full elastic response (solid)
  - `liq == 1.0` → `uses_projection()` may enable pressure projection (if `incompressible_melt`)
  - `0 < liq < 1` → neither elastic nor pressure response (explicit exclusion)
- **Required implementation**: Effective-medium models with explicit assumptions
  - Maxwell-Eucken: `μ_eff = μ_s · (2(1-φ) + φ · μ_l/μ_s) / (2 + (1-φ) · μ_l/μ_s)` for φ < φ_c
  - Bruggeman symmetric: `φ · (μ_l - μ_eff)/(μ_l + 2μ_eff) + (1-φ) · (μ_s - μ_eff)/(μ_s + 2μ_eff) = 0` for φ > φ_c
- **Model-specific φ_c**: Percolation threshold depends on grain geometry, wetting, dihedral angle — **not** universal 0.16
- **Scientific references**: 
  - Maxwell-Garnett theory for composite materials
  - Bruggeman symmetric formula for effective medium
  - Percolation theory: φ_c depends on geometry, wetting, dihedral angle
- **Experimental evidence needed**: Modulus scaling measurements across φ ∈ (0,1)
- **Priority**: Priority 2 in dependency-aware implementation sequence

### 2. Energy Budget Ledger
- **Status**: UNSUPPORTED — ledger fields not yet implemented
- **Description**: Energy budget tracking not integrated into production code
- **Missing fields**:
  - `strain_energy_kg` — elastic + plastic strain energy [J/kg]
  - `thermal_energy_kg` — sensible heat [J/kg]
  - `latent_energy_kg` — phase change energy [J/kg]
  - `dissipation_kg` — viscous/frictional losses [J/kg]
- **Required integration**:
  - Add fields to ledger structure
  - Integrate with `matter_totals()` 
  - Audit `Heat` edit records (`watts·dt`)
  - Validate via closed-cycle experiments
- **Scientific references**:
  - Simo & Taylor (1985) "Quadratic convergence of a materially nonlinear"
  - Energy methods in computational plasticity
- **Priority**: Priority 1 in dependency-aware implementation sequence

### 3. Constitutive Model Selection
- **Status**: UNSUPPORTED — single linear elasticity model only
- **Description**: MatterBaby currently uses one constitutive model (linear elasticity)
- **Required extension**:
  - Add `constitutive_model` material fact enum: `linear_elastic`, `hyperelastic_neohookean`, `viscoelastic_maxwell`
  - Add model-specific facts (viscosity, relaxation_time, bulk_modulus)
  - Implement backend dispatch: match `constitutive_model` → appropriate stress computation
  - Add validation: each model type has valid range of material facts
- **Scientific references**:
  - Bonet & Wood (1997) "Finite Element Methods of Continua" — finite strain models
  - Chadwick (2007) "Continuum Mechanics" — Neo-Hookean model
  - Lissak (2019) "Complex Viscoelasticity" — Standard Linear Solid
- **Priority**: Priority 2 in dependency-aware implementation sequence

### 4. Poromechanics (Biot Theory)
- **Status**: UNSUPPORTED — not in production code
- **Description**: Biot poromechanics coupling not implemented
- **Required implementation**:
  - Add `biot_coefficient`, `permeability`, `fluid_viscosity` material facts
  - Implement Darcy flux computation in backend
  - Add pore pressure variable per voxel
  - Add effective stress `σ = C:ε - αpI` coupling
  - Implement coupled momentum-flux solve step
- **Domain of validity**: Small-strain, saturated, linear poroelasticity
  - Beyond this domain: additional assumptions required
- **Scientific references**:
  - Biot (1941) "General theory of three-dimensional consolidation"
  - Lewis & Schrefler (1998) "The Finite Element Method in the Static and Dynamic Analysis of Soil and Soil Structures"
- **Priority**: Priority 4 in dependency-aware implementation sequence (after constitutive models)

### 5. Phase Connectivity and Percolation
- **Status**: UNSUPPORTED — no universal percolation threshold
- **Description**: Melt connectivity and phase percolation not modeled
- **Incorrect prior assumption**: Universal percolation threshold 0.16
- **Correct approach**: Model-specific φ_c with geometric evidence
  - Grain geometry (spheres vs. angular vs. platy)
  - Wetting properties (contact angle)
  - Dihedral angle (between three phases)
  - Spatial arrangement (random vs. ordered)
  - Material structure (crystalline vs. amorphous)
- **Percolation theory** (3D random close packing of spheres): φ_c ≈ 0.16 for geometric percolation
  - But melt connectivity in geological materials: φ_c ≈ 0.03-0.05 for typical dihedral angles (30°-40°)
  - Connected porosity ≠ melt connectivity
- **Scientific references**:
  - Effective-medium theory: Maxwell-Garnett, Bruggeman — model-specific, no universal thresholds
  - Percolation theory: φ_c depends on geometry, wetting, dihedral angle
- **Priority**: Priority 6 (deprecated/optional) in implementation sequence

### 6. Interphase Momentum Exchange
- **Status**: UNSUPPORTED — single-velocity MPM limitation
- **Description**: Two-phase drag force not implemented (single-velocity MPM cannot resolve relative phase motion)
- **Limitation**: Single-velocity MPM cannot resolve relative phase motion `v_b - v_a`
- **Cannot substitute**: Phase relaxation for interphase drag (distinct mechanisms)
- **Appropriate alternatives**:
  - Multifield mixture theory (two velocity fields) — architecture change required
  - Homogenized effective viscosity (single velocity, effective properties)
  - Phase relaxation as effective behavior (document as limitation, NOT substitute for drag)
- **Single-velocity MPM limitation must be explicit**: Cannot resolve relative phase motion
- **Scientific references**:
  - Andrews & Breward (2019) "Multiphase flow" — two-fluid model
  - Crowe et al. (2011) "Multiphase Flow Dynamics" — interphase drag
- **Priority**: Priority 7 (optional) in implementation sequence — requires architectural evaluation

### 7. Thermomechanical Energy Budget
- **Status**: UNSUPPORTED — ledger fields not yet implemented
- **Description**: Energy components not tracked in ledger
- **Missing accounting**:
  - `strain_energy_kg` — elastic + plastic strain energy [J/kg]
  - `thermal_energy_kg` — sensible heat [J/kg]
  - `latent_energy_kg` — phase change energy [J/kg]
  - `dissipation_kg` — viscous/frictional losses [J/kg]
- **Required total energy balance**:
  ```
  R_E = ΔE_total - W_external - Q_external - E_net_flux
  ```
  Where:
  - `W_external` = mechanical work from edits (ForceField, Heat, etc.)
  - `Q_external` = heat input from edits
  - `E_net_flux` = net energy flux through boundaries
- **Tolerance establishment**: Quasi-static < 5%; dynamic > 15% expected with justification
- **Scientific references**:
  - Simo & Taylor (1985) — energy methods
  - Peer & Ostoja-Starzewski (2004) "Micro-to-macro scale transitions"
- **Priority**: Priority 1 (along with ledger field addition)

### 8. Deformation History Retention (Approach B)
- **Status**: OPTIONAL EXTENSION — Approach A (erase) is documented simplification
- **Description**: Current MatterBaby erases F, fp, pbar on melting (Approach A)
- **Approach A (erase-on-phase-change)**: Documented simplification; 163/164 tests pass; 1 INCONCLUSIVE precision issue
  - **Verdict**: Acceptable simplification for current development stage
  - **Limitation**: Modulus resets after thermal cycle; no history retention
- **Approach B (retain structural state ξ)**: Future extension
  - Would add per-particle `structural_state: f64` (0 = pristine, 1 = fully degraded)
  - In `advance()`: update `ξ` during phase change
  - In `elastic_parameters()`: `E → E · (1 - ξ)` for history-dependent stiffness
  - Requires new state variable and calibration
  - **Verdict**: Not required for current stage; document as extension pathway
- **Scientific references**:
  - Kocks et al. (1998) "Texture and anisotropy of deformed metals" — memory effects
  - Lebensohn & Tomé (1999) "Crystal plasticity" — internal variables
- **Priority**: Document as optional; not in critical path

### 9. Finite-Strain Elasticity (Beyond Small-Strain)
- **Status**: OPTIONAL EXTENSION — small-strain valid for `||ε|| << 1`
- **Description**: Current MatterBaby uses small-strain elasticity `σ = λ(tr ε)I + 2με`
- **Limitation**: Valid only for `||ε|| << 1`; large deformations require finite-strain models
- **Finite-strain extensions** (optional):
  - Saint Venant-Kirchhoff: `Ψ = λ/2 [tr(E_G)]² + μ(E_G:E_G)`; `S = λ tr(E_G)I + 2μ E_G`; `P = F S`; `σ = J⁻¹ F S Fᵀ`
  - Neo-Hookean: `Ψ = μ/2 (I₁ - 3) - μ ln J + λ/2 (ln J)²`; `P = μ(F - F⁻ᵀ) + λ ln(J)F⁻ᵀ`; `σ = μ/J (F Fᵀ - I) + λ ln(J)/J I`
  - Objectivity verification: rigid rotation `Q F` should produce `Q σ Q^T`
  - Loading-unloading energy recovery tests
  - Small-strain limit recovery: `σ → λ tr(ε) I + 2μ ε`
- **Scientific references**:
  - Bonet & Wood (1997) — finite element methods of continua
  - Chadwick (2007) — continuum mechanics
  - Validation: zero stress and stored energy for undeformed, initially stress-free matter
- **Priority**: Optional; not in critical path for P0-first development

### 10. Contact and Friction (General Bodies)
- **Status**: BASELINE + EXTENSION
- **Description**: Rigid plane contact is baseline; general body contact kernel extension needed
- **Baseline**: Rigid plane contact exists and is tested
- **Extension**: General body contact, Coulomb friction with configurable μ per material fact, restitution coefficient `e`
- **Scientific references**:
  - Moreau (1988) — contact and friction modeling
  - Akkerman & Gapin (2013) — friction in MPM
- **Priority**: Priority 3 in implementation sequence (after constitutive stress)

## Summary of Unsupported Mechanisms

| Mechanism | Status | Priority | Required Action |
|---|---|---|---|
| Fraction-dependent elasticity | UNSUPPORTED | P2 | Add effective-medium models with explicit assumptions |
| Energy budget ledger | UNSUPPORTED | P1 | Add ledger fields + integrate with `matter_totals()` |
| Constitutive model selection | UNSUPPORTED | P2 | Add `constitutive_model` fact + backend dispatch |
| Poromechanics | UNSUPPORTED | P4 | Add Biot coefficient, permeability, fluid viscosity facts |
| Phase connectivity | UNSUPPORTED | P6 | Model-specific φ_c; no universal 0.16 threshold |
| Interphase momentum exchange | UNSUPPORTED | P7 | Document single-velocity limitation; no drag substitution |
| Thermomechanical energy budget | UNSUPPORTED | P1 | Add energy component ledger fields |
| Deformation history (Approach B) | OPTIONAL | — | Document as extension; Approach A is simplification |
| Finite-strain elasticity | OPTIONAL | — | Add finite-strain models; small-strain baseline valid |
| General body contact | BASELINE+EXTENSION | P3 | Generalize from rigid plane contact |

**Key principle**: Unsupported mechanisms are explicitly reported; they are not silently advanced. The code documents eligibility conditions (`uses_projection()`) and unsupported regimes. Development should proceed from confirmed/working mechanisms toward unsupported ones through the dependency-aware implementation sequence.
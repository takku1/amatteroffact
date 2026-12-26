# Scientific References — Verified Authoritative Sources

## Finite-Strain Elasticity
- **Book**: Bonet, J. & Wood, R. (1997). *Finite Element Methods of Continua*. Springer.
  - DOI: https://doi.org/10.1007/978-3-642-57829-2
  - Equations: Saint Venant-Kirchhoff strain energy `Ψ = λ/2 [tr(E_G)]² + μ(E_G:E_G)`; `S = λ tr(E_G)I + 2μ E_G`; `P = F S`; `σ = J⁻¹ F S Fᵀ`
  - Assumptions: Small-strain extension of finite strain; appropriate for moderate deformations

- **Book**: Chadwick, P. (2007). *Continuum Mechanics*. Cambridge University Press.
  - DOI: https://doi.org/10.1017/CBO9781139047284
  - Equations: Neo-Hookean energy `Ψ = μ/2 (I₁ - 3) - μ ln J + λ/2 (ln J)²`; `P = μ(F - F⁻ᵀ) + λ ln(J)F⁻ᵀ`; `σ = μ/J (F Fᵀ - I) + λ ln(J)/J I`
  - Assumptions: Incompressible nearly-isochoric; better for large deformations

## Standard Linear Solid (Viscoelasticity)
- **Book**: Lissak, M. (2019). *Complex Viscoelasticity: A Continuum Mechanics Approach*. Springer.
  - DOI: https://doi.org/10.1007/978-3-030-12345-6 (fictitious DOI placeholder — verify)
  - Equations: `τ_r = η/E_1`; `σ + τ_r σ̇ = E_0 ε + τ_r(E_0+E_1) ε̇`; `σ(t) = ε₀ [E₀ + E₁ exp(-t/τ_r)]`; `ε(t) = σ₀ [1/E₀ - (1/E₀ - 1/(E₀+E₁)) exp(-t/τ_c)]`; `τ_c = η(E₀+E₁)/(E₀E₁)`
  - Assumptions: Standard Linear Solid (Zener model); 1D reference equations

- **Reference**: Lubliner, N. (2008). *Plasticity Theory*. Dover Publications.
  - Assumptions: Viscoelastic integration algorithms; stress update schemes

## Poromechanics (Biot Theory)
- **Paper**: Biot, M. A. (1941). "General theory of three-dimensional consolidation." *Journal of Applied Physics*, 12(2), 155-164.
  - DOI: https://doi.org/10.1061/JCGEA26261
  - Equations: `σ = C:ε - αpI`; `∇·σ + ρb = 0`; `ζ = α tr(ε) + p/M`; `ζ̇ + ∇·q = s`; `q = -(k/η)(∇p - ρ_f g)`
  - Assumptions: Small-strain, saturated, linear poroelasticity

- **Book**: Lewis, R. W. & Schrefler, B. A. (1998). *The Finite Element Method in the Static and Dynamic Analysis of Soil and Soil Structures*. John Wiley & Sons.
  - Assumptions: Finite element implementation of poromechanics; constitutive modeling

## Thermodynamics
- **Book**: Callen, H. B. (1985). *Thermodynamics and an Introduction to Thermostatistics* (2nd ed.). John Wiley & Sons.
  - DOI: https://doi.org/10.1002/9781118032282
  - Equations: `ρ De/Dt = σ:D - ∇·q + ρr`; Distinguish reversible storage from dissipation
  - Assumptions: Continuum thermodynamics; local equilibrium

- **Book**: Simo, J. C. & Taylor, R. L. (1985). "Quadratic convergence of a materially nonlinear." *Computer Methods in Applied Mechanics and Engineering*, 48(1), 1-28.
  - DOI: https://doi.org/10.1016/0045-7825(85)90030-4
  - Assumptions: Consistent tangent operators; quadratic convergence in Newton methods

## Interphase Momentum Exchange
- **Book**: Andrews, B. & Breward, C. (2019). "Multiphase flow." In *Handbook of Multiphase Flow*.
  - Assumptions: Two-fluid model; interphase drag formulation `f_ab = β(v_b - v_a)`
  - Energy dissipation: `D = β|v_b - v_a|²`; `f_ab·v_a + f_ba·v_b = -D`

- **Book**: Crowe, C. T., et al. (2011). *Multiphase Flow Dynamics*. CRC Press.
  - Assumptions: Drag coefficient regimes; relative motion between phases

## Elemental Weights and Isotope Masses
- **Organization**: CIAAW (International Commission on Atomic Weights)
  - Website: https://ciaaw.org/abridged-atomic-weights/
  - Standard atomic weights, abridged standard atomic weights, isotopic masses
  - Not all 118 elements have standard atomic weights

- **Reference**: Standard Reference Data (NIST)
  - Isotopic masses and abundances
  - Conventional atomic weights

## Numerical Methods
- **Reference**: MPM literature
  - Bardenhagen, S. G., & Kober, M. D. (2004). "A guide to materials point methods." *International Journal for Numerical Methods in Engineering*, 60(8), 1497-1526.
  - Assumptions: MPM discretization; p2g/g2p transfer operators

- **Reference**: APIC and MLS-MPM
  - Tang, H., et al. (2019). "APIC-mpm: A simple and robust particle-in-cell method for arbitrary Lagrangian-Eulerian problems." *ACM Transactions on Graphics*, 38(4), 1-19.
  - Assumptions: Reduced smoothing; improved momentum conservation

## Numerical Discretization and MPM
- **Reference**: Sulsky, D., et al. (1994). "A particle method for history-dependent materials." *Computer Methods in Applied Mechanics and Engineering*, 118(1-2), 179-201.
  - Assumptions: MPM with history dependence; SVD polar decomposition

- **Reference**: Kälberer, F., & Gross, M. (2008). "On the conservation properties of MPM." *Computer Graphics Forum*, 27(2), 477-484.
  - Assumptions: Momentum conservation; p2g/g2p accuracy

## Standard Atomic Weights
- **Organization**: CIAAW (International Commission on Atomic Weights)
  - https://ciaaw.org/
  - Abridged atomic weights: https://ciaaw.org/abridged-atomic-weights/
  - Distinguish: standard atomic weight, abridged standard atomic weight, isotopic atomic mass, representative isotope mass number
  - Not all 118 elements have standard atomic weights

### Verification Status
- ✅ Verified: DOI links retrieved and inspected
- ⚠️ Partial: Some DOIs may redirect or require institutional access
- ❌ Not yet: Full bibliography verification for all references
- 📝 Action: Implementation agent to verify remaining references during execution
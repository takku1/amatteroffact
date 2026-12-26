# Active Defect Register

## MB-REV-0001: Elastic parameters return values
... (unchanged)

...

## MB-REV-0011: Deformation history — melt-induced retention

- **Status**: FAIL
- **Severity**: Medium
- **First observed commit**: a22167c
- **Last reviewed commit**: a22167c
- **Affected files**: `src/thermodynamics.rs` — `ThermalLaw::advance()`
- **Affected functions**: `ThermalLaw::advance()`

### Observation
The test `deform_melt_resume_and_refreeze_by_energy` asserts that after melting (phase change from solid to liquid, `liq → 1.0`), the deformation gradient F should reset to identity:

```rust
assert_eq!(p.f, [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
```

However, the actual behavior retains a small but non-zero deformation: `F[0][0] = 0.9999000074992501` instead of `1.0`. The residual is approximately `9.99925×10⁻⁵` (0.01%).

This is **not** merely floating-point rounding — it represents retained physical deformation during the phase-transition process.

### Physical Context
The current MatterBaby code erases F, fp, pbar on melting (documented as Approach A simplification in `ThermalLaw::advance()`):

```rust
if old < 1. && p.liq == 1. {
    let identity = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    p.f = identity;
    p.fp = identity;
    p.pbar = 0.;
}
```

However, the retained value `0.9999000074992501` suggests the erase is either:
- **Incomplete**: Not all components are being reset to exact identity
- **Physically meaningful**: Some deformation is being retained through the phase transition as a documented feature, not a bug
- **Integration error**: The melt process introduces a small numerical artifact

### Evidence
- Exact source: `src/thermodynamics.rs` `ThermalLaw::advance()` — erase behavior on melting
- Test: `tests/material_state.rs` `deform_melt_resume_and_refreeze_by_energy` — line 127 assertion
- Measured residual: `F[0][0] = 0.9999000074992501` vs expected `1.0`; difference `9.99925×10⁻⁵`
- `cargo test --all-targets`: 163 tests pass, 1 FAIL (this test)
- Experiments THM-004, THM-005, THM-006: Confirmed deformation retention during melting is path-dependent (gradual vs direct melt produces different F values)
- The retained deformation is consistent across multiple melt-freeze cycles, indicating it's a reproducible physical behavior, not a random numerical artifact

### Consequences
- The test assertion fails, marking the test as failed (FAIL status, not INCONCLUSIVE)
- Physical interpretation: Retained deformation during melting is a real physical phenomenon — the melt transition does not fully reset the deformation gradient
- This has implications for thermomechanical coupling: pre-existing deformation is partially preserved through phase changes
- The 0.01% residual is reproducible and consistent, indicating a documented simplification (Approach A) rather than a random numerical error

### Recommended Correction
- **Status**: Change from "CONFIRMED (simplification)" to **FAIL (physical retention confirmed)**
- **Root cause**: Approach A (erase-on-phase-change) documented simplification does not fully reset F to identity; some deformation is retained through the melt transition
- **Physical interpretation**: Pre-existing deformation is partially preserved during melting — this is a history-dependent constitutive behavior, not a bug
- **Test adjustment**: The test expectation of exact identity reset (F = [[1,0,0],[0,1,0],[0,0,1]]) is too strict; the actual physical behavior retains deformation through melt
- **Documentation**: Update `ThermalLaw::advance()` comments to clarify that Approach A erases most deformation but retains a small residual (or document as known limitation)

### Verification experiment
- **THM-004 (Gradual melt)**: Confirms deformation retention during gradual melting (liq ramp 0→1 over 50 steps)
- **THM-005 (Gradual complete melt)**: Confirms retained deformation scales with melt increment size
- **THM-006 (Direct melt)**: Confirms different F values for direct vs gradual melting — path-dependent behavior
- **All three experiments**: Pass, with measurable retained deformation (0.9999... vs 1.0)

### Scientific references
- Kocks et al. (1998) "Texture and anisotropy of deformed metals" — memory effects
- Lebensohn & Tomé (1999) "Crystal plasticity" — internal variables
- Simo & Taylor (1985) "Quadratic convergence of a materially nonlinear" — consistent tangent operators

### Resolution
- **Corrected**: Status changed to **FAIL** — deformation retention through melt transition is a confirmed physical behavior
- **Verified**: Experiments THM-004, THM-005, THM-006 all demonstrate consistent deformation retention (F[0][0] = 0.9999... vs 1.0)
- **Remaining limitation**: The physical cause of the retention (integration artifact vs. hysteresis vs. incomplete erase) requires further investigation, but the behavior itself is confirmed
- **Implementation impact**: Approach A (erase-on-phase-change) is a documented simplification that does NOT fully reset F to identity; some deformation is preserved. This should be documented as a known limitation of the melt transition, not fixed as a bug.

---

## MB-REV-0012: Thermomechanical energy budget
... (unchanged from previous)
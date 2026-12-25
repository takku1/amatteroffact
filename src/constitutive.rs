//! Constitutive helpers from research bench (math, not yet a solver).
//! Elastic Kirchhoff stress + Tait EOS + muI viscosity. Promotion into the
//! particle solver is future work; these are testable units, not fake physics.

/// Linear EOS pressure p = K * (J - 1) with density coupling (MPa scale).
pub fn eos_linear(j: f64, bulk_pa: f64) -> f64 { bulk_pa * (j - 1.0).max(-0.9) }

/// Tait EOS (compressible liquid branch): p = K * ((rho/rho0)^7 - 1).
pub fn eos_tait(rho: f64, rho0: f64, bulk_pa: f64) -> f64 { bulk_pa * ((rho / rho0.max(1e-9)).powi(7) - 1.0) }

/// mu(I) friction: mu(phi) = phi_1 + (phi_2 - phi_1) * I/(I0 + I).
pub fn mu_i(i: f64, phi1: f64, phi2: f64, i0: f64) -> f64 { phi1 + (phi2 - phi1) * i / (i0 + i.max(0.0)).max(1e-12) }

/// Neo-Hookean trace stress (small-strain proxy): tau = mu * tr + lambda*ln(J).
pub fn stress_trace(j: f64, mu: f64, lam: f64) -> f64 { mu * (j - 1.0) + lam * j.ln().max(-4.0) }

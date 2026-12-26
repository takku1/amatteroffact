//! Conservation accounting, limits, determinism.

use crate::foundation::Result;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ledger {
    pub added_kg: f64,
    pub taken_kg: f64,
    pub source_kg: f64,
    pub sink_kg: f64,      // explicit, never hidden
    pub steam_kg: f64,
    pub heat_in_j: f64,
    pub heat_out_j: f64,
    pub melted_j: f64,
    pub frozen_j: f64,
    pub refused: u64,
}
impl Ledger {
    /// Open-system close: M_final = M_init + M_in - M_out per scene.
    pub fn net(&self) -> f64 { self.added_kg + self.source_kg - self.taken_kg - self.sink_kg - self.steam_kg }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Why {
    Stability,
    Method,
    Guess,
}
#[derive(Debug, Clone)]
pub struct Limit {
    pub name: String,
    pub why: Why,
    pub times: u64,
    pub amount: f64,
    pub unit: String,
}

#[derive(Debug, Clone)]
pub struct Conservation {
    pub mass_residual_kg: f64,     // must be 0 exactly for accounting
    pub energy_residual_j: f64,
    pub momentum_residual: f64,
    pub measured: bool,            // false until measured; never asserted
}

/// Better-technique summary: what replaced naive schemes (doc 28 integration).
/// - Pressure: Chorin/SIMPLE + compatible div/grad adjoint Poisson; Tait EOS
///   only where compressible; 2024 mixed u-p MPM for locking.
/// - Contact: Signorini-Coulomb friction cone + torque via F=∫σn, T=∫r×σn,
///   shared matrix with pressure (variational coupling). StiffGIPC/IEC ref.
/// - Granular: μ(I) + NGF fluidity ḡ=Ad²∇²g-(g-g_loc)/t0, cooperativity ξ.
/// - Constitutive: objective F=FeFp return-mapping, J-indexed library.
/// - Thermo: enthalpy h(T,f)+latent, implicit diffusion, Stefan front.
/// - Porous: Biot σ'=σ-αpI + Darcy q=-(k/μ)(∇p-ρg), FV-MPM two-velocity.
/// - Interfaces: balanced-force VOF/PLIC, Laplace 72 Pa gate.
/// - Fracture: phase-field G≥Gc Griffith pilot; no scalar-threshold shatter.
pub struct Diagnostics;

impl Diagnostics {
    pub fn limits_legacy() -> Vec<Limit> {
        // Preserved names from original LIMITS (rates/stability/method/guess).
        vec![
            Limit { name: "speed cut to half a cell per step".into(), why: Why::Stability, times: 0, amount: 0.0, unit: "m of depth not moved".into() },
            Limit { name: "ground water flow rate".into(), why: Why::Stability, times: 0, amount: 0.0, unit: "m of water not moved".into() },
            Limit { name: "ground water, a fifth of what is free".into(), why: Why::Stability, times: 0, amount: 0.0, unit: "m of water not moved".into() },
            Limit { name: "contact spring sags over a tenth of a cell".into(), why: Why::Stability, times: 0, amount: 0.0, unit: "m of sag".into() },
            Limit { name: "push of soft ground on a thing".into(), why: Why::Stability, times: 0, amount: 0.0, unit: "N s".into() },
            Limit { name: "loose step under a thing too steep to be a slope".into(), why: Why::Method, times: 0, amount: 0.0, unit: "m left out".into() },
            Limit { name: "contact rounds ran out".into(), why: Why::Method, times: 0, amount: 0.0, unit: "".into() },
            Limit { name: "rock sheds at most 2 m/s".into(), why: Why::Method, times: 0, amount: 0.0, unit: "m of rock kept back".into() },
            Limit { name: "water carries at most 30% silt".into(), why: Why::Guess, times: 0, amount: 0.0, unit: "m of sand left lying".into() },
        ]
    }
    pub fn check_finite(x: f64, label: &str) -> Result<()> {
        if x.is_finite() { Ok(()) } else { Err(crate::foundation::Error::NonFinite(label.into())) }
    }
}

/// Point quadrature about the world origin. Excludes rigid bodies, sub-point
/// spin and elastic energy. Material handles identify inventories, not elements.
#[derive(Debug, Clone)]
pub struct MatterTotals {
    pub mass_kg: f64,
    pub material_kg: std::collections::HashMap<crate::foundation::Handle,f64>,
    pub momentum: crate::foundation::Vec3,
    pub angular_momentum: crate::foundation::Vec3,
    pub kinetic_j: f64,
    pub gravitational_j: f64,
    pub sensible_j: f64,
}

//! Local, fixed-pressure two-phase calorimetry. Fractions are carried until
//! a host explicitly supplies a kinetic closure for a supported material.
use crate::materials::reference_db;
use crate::particles::Particle;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PhaseResponse {
    /// Instantaneous equilibrium is an explicit limiting experiment.
    Equilibrium,
    /// First-order conversion towards the energy-constrained equilibrium
    /// fraction. The time constant must be supplied in seconds.
    Relaxation { seconds: f64 },
}

#[derive(Clone, Copy)]
pub(crate) struct ThermalLaw {
    reference: f64,
    pub latent: f64,
    slope: f64,
    solid_cp: f64,
    liquid_cp: f64,
}

impl ThermalLaw {
    pub(crate) fn for_index(index: u32) -> Option<Self> {
        let d = reference_db().resolve(index)?;
        let cp = d.value("heat_capacity")?;
        let latent = d.value("latent_fusion").unwrap_or(0.);
        Some(Self {
            reference: if latent > 0. {
                d.value("melting_point")?
            } else {
                0.
            },
            latent,
            slope: if latent > 0. {
                d.value("melting_slope")?
            } else {
                0.
            },
            solid_cp: if latent > 0. {
                d.value("solid_heat_capacity")?
            } else {
                cp
            },
            liquid_cp: cp,
        })
    }

    fn cp(self, f: f64) -> f64 {
        self.solid_cp * (1. - f) + self.liquid_cp * f
    }

    pub(crate) fn energy(self, p: &Particle) -> (f64, f64) {
        (
            p.mass * self.cp(p.liq) * (p.temp_c - self.reference),
            p.mass * self.latent * p.liq,
        )
    }

    pub(crate) fn advance(
        self,
        p: &mut Particle,
        q_j_kg: f64,
        dt: f64,
        model: Option<(PhaseResponse, f64)>,
    ) {
        if model.is_none() && q_j_kg == 0. {
            return;
        }
        let old = p.liq;
        let h = self.cp(old) * (p.temp_c - self.reference) + self.latent * old + q_j_kg;
        if let Some((response, pressure_pa)) = model {
            // Linearized coexistence curve for an externally prescribed
            // absolute reservoir pressure. Dynamic gauge pressure is separate.
            let shift = self.slope * (pressure_pa - 100000.);
            let hs = self.solid_cp * shift;
            let hl = self.latent + self.liquid_cp * shift;
            let target = if h <= hs {
                0.
            } else if h >= hl {
                1.
            } else {
                (h - hs) / (hl - hs)
            };
            p.liq = match response {
                PhaseResponse::Equilibrium => target,
                PhaseResponse::Relaxation { seconds } => {
                    old + (target - old) * (-(-dt / seconds).exp_m1())
                }
            };
        }
        p.temp_c = self.reference + (h - self.latent * p.liq) / self.cp(p.liq);
        if old < 1. && p.liq == 1. {
            let identity = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
            p.f = identity;
            p.fp = identity;
            p.pbar = 0.;
        }
    }
}

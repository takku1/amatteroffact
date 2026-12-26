//! Local, fixed-pressure two-phase calorimetry. Fractions are carried until
//! a host explicitly supplies a kinetic closure for a supported material.
use crate::materials::MaterialDb;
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
    pressure_ref:f64,
    pressure_min:f64,
    pressure_max:f64,
    solid_cp: f64,
    liquid_cp: f64,
}

impl ThermalLaw {
    pub(crate) fn for_index(db:&MaterialDb,index: u32) -> Option<Self> {
        let d = db.resolve(index)?;
        let cp = d.value("heat_capacity")?;
        let latent = d.value("latent_fusion").unwrap_or(0.);
        Some(Self {
            reference: if latent > 0. {
                d.value("melting_point")?
            } else {
                0.
            },
            latent,
            pressure_ref:d.value("reference_pressure").unwrap_or(0.),
            pressure_min:d.value("pressure_min").unwrap_or(f64::INFINITY),
            pressure_max:d.value("pressure_max").unwrap_or(f64::NEG_INFINITY),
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

    pub(crate) fn supports(self,p:f64)->bool{
        let shift=self.slope*(p-self.pressure_ref);
        self.latent>0. && (self.pressure_min..=self.pressure_max).contains(&p)
            && self.reference+shift> -273.15 && self.latent+(self.liquid_cp-self.solid_cp)*shift>0.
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
        elastic: Option<(f64, f64, f64)>,
    ) {
        if model.is_none() && q_j_kg == 0. {
            return;
        }
        let old_liq = p.liq;
        let h = self.cp(old_liq) * (p.temp_c - self.reference) + self.latent * old_liq + q_j_kg;
        if let Some((response, pressure_pa)) = model {
            // Linearized coexistence curve for an externally prescribed
            // absolute reservoir pressure. Dynamic gauge pressure is separate.
            let shift = self.slope * (pressure_pa - self.pressure_ref);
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
                    old_liq + (target - old_liq) * (-(-dt / seconds).exp_m1())
                }
            };
        }
        p.temp_c = self.reference + (h - self.latent * p.liq) / self.cp(p.liq);
        // Reset constitutive state only when phase transition completes:
        // full solid→liquid (liq crosses from <1 to >=1) or full liquid→solid
        // (liq crosses from >0 to <=0). Partial melt retains solid skeleton
        // history; the mechanism is unsupported for gradual transitions and the
        // deformation history is preserved.
        let full_solid_to_liquid = old_liq < 1.0 && p.liq >= 1.0;
        let full_liquid_to_solid = old_liq > 0.0 && p.liq <= 0.0;
        if full_solid_to_liquid || full_liquid_to_solid {
            // Stored elastic energy is not deleted with the
            // deformation history: at a completed transition it
            // thermalizes into sensible heat, so the energy totals
            // (elastic_j -> sensible_j) close. The new phase starts
            // stress-free; the plastic history (Fp, pbar) is erased
            // as a modeling choice — a newly formed phase carries no
            // inherited plastic strain — and that choice is recorded
            // here rather than hidden.
            if let Some((mu, lam, rho)) = elastic {
                if let Some(fe) = crate::constitutive::elastic_part(p.f, p.fp) {
                    let psi = crate::constitutive::elastic_energy_density(fe, mu, lam);
                    if psi > 0. {
                        let e_j_kg = psi / rho;
                        p.temp_c += e_j_kg / self.cp(p.liq);
                    }
                }
            }
            let identity = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
            p.f = identity;
            p.fp = identity;
            p.pbar = 0.;
        }
    }
}

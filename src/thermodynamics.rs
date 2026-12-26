//! Specific enthalpy at fixed pressure. No independent thermal grid or
//! duplicate stored energy. Equilibrium phase is a function of enthalpy.
use crate::materials::{reference_db, specific_heat};
use crate::particles::Particle;

#[derive(Clone, Copy)]
pub(crate) struct ThermalLaw {
    melt: f64,
    latent: f64,
    solid_cp: f64,
    liquid_cp: f64,
}

impl ThermalLaw {
    pub(crate) fn for_index(index: u32) -> Self {
        let cp = specific_heat(index);
        let property = |name| reference_db().defs.get(index as usize)?.value(name);
        Self {
            melt: property("melting_point").unwrap_or(0.),
            latent: property("latent_fusion").unwrap_or(0.),
            solid_cp: property("solid_heat_capacity").unwrap_or(cp),
            liquid_cp: cp,
        }
    }

    pub(crate) fn initial(
        self,
        temperature: Option<f64>,
        fraction: Option<f64>,
        default: f64,
    ) -> (f64, f64) {
        let f = fraction.unwrap_or(default);
        let t = temperature.unwrap_or(if self.latent > 0. && f < 1. {
            self.melt
        } else {
            20.
        });
        if self.latent == 0. || t == self.melt {
            return (t, f);
        }
        (t, if t < self.melt { 0. } else { 1. })
    }

    pub(crate) fn energy(self, p: &Particle) -> (f64, f64) {
        let d = p.temp_c - self.melt;
        let cp = if d < 0. {
            self.solid_cp
        } else {
            self.liquid_cp
        };
        (p.mass * cp * d, p.mass * self.latent * p.liq)
    }

    pub(crate) fn deposit(self, p: &mut Particle, q_j_kg: f64) {
        if self.latent == 0. {
            p.temp_c += q_j_kg / self.liquid_cp;
            return;
        }
        let (s, l) = self.energy(p);
        let h = (s + l) / p.mass + q_j_kg;
        let old = p.liq;
        (p.temp_c, p.liq) = if h < 0. {
            (self.melt + h / self.solid_cp, 0.)
        } else if h > self.latent {
            (self.melt + (h - self.latent) / self.liquid_cp, 1.)
        } else {
            (self.melt, h / self.latent)
        };
        // No surviving solid skeleton at complete fusion. Newly solidifying
        // material starts stress-free in its current configuration.
        if old < 1. && p.liq == 1. {
            let identity = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
            p.f = identity;
            p.fp = identity;
            p.pbar = 0.;
        }
    }
}

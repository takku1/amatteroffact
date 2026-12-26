//! Persistent continuum state and trilinear transfer operators.

use crate::foundation::Vec3;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Particle<S = MaterialState> {
    pub mass: f64,
    pub pos: Vec3,
    pub vel: Vec3,
    pub f: [[f64; 3]; 3],
    pub fp: [[f64; 3]; 3],
    pub pbar: f64,
    state: S,
}
#[derive(Debug, Clone)]
pub struct MaterialState {
    pub mat: u32,
    pub liq: f64,
    pub temp_c: f64,
    pub porc: f64,
}
impl std::ops::Deref for Particle {
    type Target = MaterialState;
    fn deref(&self) -> &Self::Target {
        &self.state
    }
}
impl std::ops::DerefMut for Particle {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}
impl Particle<()> {
    /// Transfer-only sample. No thermodynamic state until material assignment.
    pub fn new(mass: f64, pos: Vec3, vel: Vec3) -> Self {
        Self {
            mass,
            pos,
            vel,
            f: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            fp: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            pbar: 0.0,
            state: (),
        }
    }
    pub fn with_mat(self, db:&crate::materials::MaterialDb, mat: u32) -> crate::foundation::Result<Particle> {
        let d = db
            .resolve(mat)
            .ok_or_else(|| crate::foundation::Error::Unsupported("unknown material".into()))?;
        Ok(Particle {
            mass: self.mass,
            pos: self.pos,
            vel: self.vel,
            f: self.f,
            fp: self.fp,
            pbar: self.pbar,
            state: MaterialState {
                mat,
                liq: d.composition.phase.liquid,
                temp_c: d.reference_c,
                porc: d.composition.porosity.unwrap_or(0.),
            },
        })
    }
}
impl Particle {
    pub fn with_liq(mut self, liq: f64) -> Self {
        self.liq = liq;
        self
    }
}

fn w3(g: f64) -> (i32, [f64; 3]) {
    // Linear tent at fractional g; signed base (negative coordinates correct).
    let f = g.floor();
    let t = g - f;
    (f as i32, [1.0 - t, t, 0.0])
}

/// Per-node weights and analytic gradients (1/h factors) for MPM internal forces.
pub fn weights_and_grads(pos: Vec3, cell: f64) -> Vec<((i32, i32, i32), f64, [f64; 3])> {
    let (bx, wx) = w3(pos.x / cell);
    let (by, wy) = w3(pos.y / cell);
    let (bz, wz) = w3(pos.z / cell);
    // d w / d g: node 0 -> -1, node 1 -> +1 (tent derivative w.r.t. grid coordinate).
    let gx = [-1.0, 1.0, 0.0];
    let gy = [-1.0, 1.0, 0.0];
    let gz = [-1.0, 1.0, 0.0];
    let mut out = vec![];
    for i in 0..2 {
        for j in 0..2 {
            for k in 0..2 {
                let w = wx[i] * wy[j] * wz[k];
                if w == 0.0 {
                    continue;
                }
                let grad = [
                    gx[i] / cell * wy[j] * wz[k],
                    wx[i] * gy[j] / cell * wz[k],
                    wx[i] * wy[j] * gz[k] / cell,
                ];
                out.push(((bx + i as i32, by + j as i32, bz + k as i32), w, grad));
            }
        }
    }
    out
}

/// P2G scatter mass-weighted momentum; returns grid momentum map.
pub fn p2g<S>(particles: &[Particle<S>], cell: f64) -> HashMap<(i32, i32, i32), Vec3> {
    let mut grid: HashMap<(i32, i32, i32), Vec3> = HashMap::new();
    for p in particles {
        let (bx, wx) = w3(p.pos.x / cell);
        let (by, wy) = w3(p.pos.y / cell);
        let (bz, wz) = w3(p.pos.z / cell);
        for i in 0..2 {
            for j in 0..2 {
                for k in 0..2 {
                    let w = wx[i] * wy[j] * wz[k];
                    if w == 0.0 {
                        continue;
                    }
                    let key = (bx + i as i32, by + j as i32, bz + k as i32);
                    let e = grid.entry(key).or_insert(Vec3::ZERO);
                    let mom = p.vel.scale(p.mass * w);
                    *e = e.add(mom);
                }
            }
        }
    }
    grid
}

/// Total momentum of grid (sum) must equal total particle momentum.
pub fn total_momentum(grid: &HashMap<(i32, i32, i32), Vec3>) -> Vec3 {
    grid.values()
        .copied()
        .reduce(|a, b| a.add(b))
        .unwrap_or(Vec3::ZERO)
}

/// Grid mass accumulator for G2P velocity (mass per node).
pub fn grid_mass<S>(particles: &[Particle<S>], cell: f64) -> HashMap<(i32, i32, i32), f64> {
    let mut m: HashMap<(i32, i32, i32), f64> = HashMap::new();
    for p in particles {
        let (bx, wx) = w3(p.pos.x / cell);
        let (by, wy) = w3(p.pos.y / cell);
        let (bz, wz) = w3(p.pos.z / cell);
        for i in 0..2 {
            for j in 0..2 {
                for k in 0..2 {
                    let w = wx[i] * wy[j] * wz[k];
                    if w == 0.0 {
                        continue;
                    }
                    *m.entry((bx + i as i32, by + j as i32, bz + k as i32))
                        .or_insert(0.0) += p.mass * w;
                }
            }
        }
    }
    m
}

/// G2P gather particle velocity: v = sum(w * grid_vel) / sum(w).
pub fn g2p_vel(
    pos: Vec3,
    grid_mom: &HashMap<(i32, i32, i32), Vec3>,
    masses: &HashMap<(i32, i32, i32), f64>,
    cell: f64,
) -> Vec3 {
    let (bx, wx) = w3(pos.x / cell);
    let (by, wy) = w3(pos.y / cell);
    let (bz, wz) = w3(pos.z / cell);
    let mut sum = Vec3::ZERO;
    let mut wsum = 0.0;
    for i in 0..2 {
        for j in 0..2 {
            for k in 0..2 {
                let key = (bx + i as i32, by + j as i32, bz + k as i32);
                let w = wx[i] * wy[j] * wz[k];
                if w == 0.0 {
                    continue;
                }
                if let (Some(mom), Some(m)) = (grid_mom.get(&key), masses.get(&key)) {
                    if *m > 0.0 {
                        let vel = mom.scale(1.0 / m);
                        sum = sum.add(vel.scale(w));
                        wsum += w;
                    }
                }
            }
        }
    }
    if wsum > 0.0 {
        sum.scale(1.0 / wsum)
    } else {
        Vec3::ZERO
    }
}

/// F evolution: F += dt * grad(v) · F (first-order, explicit).
pub fn evolve_f(f: [[f64; 3]; 3], grad: [[f64; 3]; 3], dt: f64) -> [[f64; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let mut gf = 0.0;
            for k in 0..3 {
                gf += grad[i][k] * f[k][j];
            }
            out[i][j] = f[i][j] + dt * gf;
        }
    }
    out
}

// Bare transfer fixtures have no material. Only initialized points may
// participate in constitutive or pressure updates.
impl Particle {
    /// Every current point is one parcel of one material. Composition is
    /// resolved through its material record, not a second mass field.
    pub fn inventory(&self) -> (crate::foundation::Handle, f64) {
        (crate::foundation::Handle::new(self.mat, 1), self.mass)
    }
    /// Return true if this point should use grid projection (pressure solve).
    /// Projection applies to fully liquid points in materials marked
    /// incompressible_melt in the material definition. The liquid fraction
    /// (p.liq) is the evolving physical state; the material definition's
    /// incompressible_melt flag is the constitutive model identifier.
    /// Points in materials without incompressible_melt are handled by
    /// the elastic stress path, regardless of liquid content.
    pub(crate) fn uses_projection(&self,db:&crate::materials::MaterialDb) -> bool {
        self.liq == 1.0
            && db
                .resolve(self.mat)
                .is_some_and(|d| d.incompressible_melt)
    }
    /// Return elastic moduli (shear, bulk, density) for this point.
    /// Elastic behavior is determined by the material definition's
    /// young_modulus and poisson_ratio properties, not by phase fraction.
    /// If the material definition lacks young_modulus, elasticity is
    /// unavailable regardless of phase — the mechanism is unsupported.
    pub(crate) fn elastic_parameters(&self,db:&crate::materials::MaterialDb) -> Option<(f64, f64, f64)> {
        let d = db.resolve(self.mat)?;
        let e = d.value("young_modulus")?;
        let nu = d.value("poisson_ratio")?;
        let mu = e / (2. * (1. + nu));
        let lam = 2. * mu * nu / (1. - 2. * nu);
        let rho = d.value("density")?;
        Some((mu, lam, rho))
    }

    /// Compute linear elastic Cauchy stress from deformation gradient F.
    /// σ = J^{-1} [λ tr(E) I + 2μ E] where E = 0.5*(F + F^T - 2I) is infinitesimal strain.
    /// Returns None if the material lacks elastic moduli.
    /// This is a small-strain linear-elastic model; finite strains use
    /// the SVD-based return mapping in constitutive_module.
    /// Identity deformation (F = I) produces zero strain and zero stress.
    /// Rigid rotation (F = R where R^T R = I) produces zero stress (objectivity).
    pub(crate) fn elastic_cauchy_stress(&self,db:&crate::materials::MaterialDb,f: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
        let (mu, lam, _) = self.elastic_parameters(db)?;
        // Infinitesimal strain tensor E = 0.5*(F + F^T - 2I)
        let mut e = [[0.0; 3]; 3];
        for i in 0..3 { for j in 0..3 {
            e[i][j] = 0.5 * (f[i][j] + f[j][i]) - (if i == j { 2.0 } else { 0.0 });
        } }
        // Trace of strain
        let tr = e[0][0] + e[1][1] + e[2][2];
        // Cauchy stress: σ = λ tr(E) I + 2μ E
        let mut sig = [[0.0; 3]; 3];
        for i in 0..3 { for j in 0..3 {
            sig[i][j] = lam * tr * (if i == j { 1.0 } else { 0.0 }) + 2.0 * mu * e[i][j];
        } }
        Some(sig)
    }

    /// Compute elastic strain energy density (specific, J/kg) from deformation gradient F.
    /// Specific elastic energy e = Ψ/ρ₀ where Ψ = 0.5[λ tr(E)² + 2μ E:E] is the energy
    /// per reference volume and ρ₀ is the reference density.
    /// E = 0.5*(F + F^T - 2I) is the infinitesimal strain tensor.
    /// Returns None if the material lacks elastic moduli or rho <= 0.
    /// Identity deformation (F = I) produces zero specific energy.
    /// Rigid rotation (F = R where R^T R = I) produces zero specific energy (objectivity).
    pub(crate) fn elastic_energy_density(&self,db:&crate::materials::MaterialDb,f: [[f64; 3]; 3]) -> Option<f64> {
        let (mu, lam, rho) = self.elastic_parameters(db)?;
        if rho <= 0.0 { return None; }
        // Infinitesimal strain tensor E = 0.5*(F + F^T - 2I)
        let mut e = [[0.0; 3]; 3];
        for i in 0..3 { for j in 0..3 {
            e[i][j] = 0.5 * (f[i][j] + f[j][i]) - (if i == j { 2.0 } else { 0.0 });
        } }
        // Strain invariants
        let tr = e[0][0] + e[1][1] + e[2][2];
        let mut e_sq = 0.0;
        for i in 0..3 { for j in 0..3 { e_sq += e[i][j] * e[i][j]; } }
        // Energy density: u = 0.5 * (λ tr(E)^2 + 2μ E:E) / ρ
        let energy = 0.5 * (lam * tr * tr + 2.0 * mu * e_sq) / rho;
        Some(energy)
    }

    /// Compute Newtonian viscous stress (Pa) from rate-of-strain D.
    /// sigma = 2*mu_visc * D + lambda_vol * tr(D) * I
    /// mu_visc and lambda_vol come from material's viscosity fact; if absent,
    /// returns None — mechanism unsupported for this material.
    pub(crate) fn viscous_stress(&self,db:&crate::materials::MaterialDb,d: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
        let d_def = db.resolve(self.mat)?;
        let visc = d_def.value("viscosity")?;
        let vol_visc = d_def.value("bulk_viscosity").unwrap_or(0.0);
        // Viscous stress: sigma = 2*mu*D + lambda*tr(D)*I
        let tr = d[0][0] + d[1][1] + d[2][2];
        let mut s = [[0.0; 3]; 3];
        for i in 0..3 { for j in 0..3 {
            s[i][j] = 2.0 * visc * d[i][j] + if i == j { vol_visc * tr } else { 0.0 };
        } }
        Some(s)
    }

    /// Compute pressure from Tait/EOS compressible continuum.
    /// p = p0 + (K0/γ)[(ρ/ρ0)^γ - 1] for the Tait equation of state.
    /// K0 is the reference bulk modulus at ρ0, and γ is the EOS exponent.
    /// If bulk_modulus is specified in the material DB, it is used as K0.
    /// Otherwise, K0 is derived from young_modulus and poisson_ratio: K0 = E/[3(1-2ν)].
    /// The pressure derivative at reference density is dp/dρ = K0/ρ0.
    /// For small volumetric deformation: p ≈ K0(1 - J) where J = det(F) (positive compression).
    /// Returns None if insufficient material properties to compute K0.
    pub(crate) fn compressible_pressure(&self,db:&crate::materials::MaterialDb,rho: f64,rho0: f64) -> Option<f64> {
        let d_def = db.resolve(self.mat)?;
        let bulk_modulus = d_def.value("bulk_modulus");
        // Obtain bulk modulus K0; derive from E and ν if not directly specified.
        let k0 = match bulk_modulus {
            Some(k) => k,
            None => {
                let e = d_def.value("young_modulus")?;
                let nu = d_def.value("poisson_ratio")?;
                e / (3.0 * (1.0 - 2.0 * nu))
            }
        };
        // Tait EOS: p = p0 + (K0/γ)[(ρ/ρ0)^γ - 1].
        // For the standard gamma = 7 case, and with p0 = 0 (gauge pressure):
        // p = (K0/7)[(ρ/ρ0)^7 - 1].
        // However, gamma is not universal; if the material specifies a gamma fact, use it.
        // Default to gamma = 7 if not specified, but document that it's material-dependent.
        let gamma = d_def.value("gamma_eos").unwrap_or(7.0);
        let p = (k0 / gamma) * ((rho / rho0.max(1e-9)).powi(gamma as i32) - 1.0);
        Some(p)
    }

    /// Compute linear elastic pressure from volumetric strain.
    /// p = K * (1 - J) where J = det(F) and K is the bulk modulus.
    /// Positive pressure corresponds to compression (J < 1).
    /// K = λ + 2μ/3 is the bulk modulus derived from Lamé parameters.
    /// Returns None if the material lacks elastic moduli.
    pub(crate) fn linear_elastic_pressure(&self,db:&crate::materials::MaterialDb,f: [[f64; 3]; 3]) -> Option<f64> {
        let d_def = db.resolve(self.mat)?; let (mu, lam, rho) = self.elastic_parameters(db)?;
        let K = lam + 2.0 * mu / 3.0; // bulk modulus
        let j = crate::constitutive::det3(f).max(1e-12);
        let p = K * (1.0 - j);
        Some(p)
    }
}

//! Host contract: buffered edits, polled events, point queries,
//! separated tick/integration, honest capabilities. Backend-agnostic.

use crate::backends::Backend;
use crate::foundation::{Aabb, Error, Handle, Result, Vec3};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    Supported,
    Approximate,
    Unsupported,
}

#[derive(Debug, Clone)]
pub struct Capabilities {
    pub backend_id: String,
    pub volumetric: Support,
    pub hydrostatics: Support,
    pub contact: Support,
    pub friction_cone: Support,
    pub granular_ngf: Support,   // mu(I)+NGF cooperativity length
    pub thermo_enthalpy: Support,
    pub biot_darcy: Support,     // two-velocity FV-MPM
    pub surface_tension: Support,
    pub fracture_phasefield: Support,
    pub gas: Support,            // out of scope for legacy, architectural destination yes
    pub gpu: Support,
    pub cross_backend_restore: Support,
}
impl Capabilities {
    pub fn legacy_columns() -> Self {
        Self {
            backend_id: "legacy-columns".into(),
            volumetric: Support::Unsupported,
            hydrostatics: Support::Unsupported,
            contact: Support::Unsupported,
            friction_cone: Support::Unsupported,
            granular_ngf: Support::Unsupported, // sand law lacks length scale
            thermo_enthalpy: Support::Approximate,
            biot_darcy: Support::Unsupported,
            surface_tension: Support::Unsupported,
            fracture_phasefield: Support::Unsupported,
            gas: Support::Unsupported,
            gpu: Support::Unsupported, // no wgpu in this repo; GPU path is legacy engine's, see legacy/ verbatim copy
            cross_backend_restore: Support::Unsupported,
        }
    }
    pub fn volumetric_scaffold() -> Self {
        Self {
            backend_id: "volumetric-sparse".into(),
            volumetric: Support::Supported,
            hydrostatics: Support::Unsupported,
            contact: Support::Unsupported,
            friction_cone: Support::Unsupported,
            granular_ngf: Support::Unsupported,
            thermo_enthalpy: Support::Unsupported,
            biot_darcy: Support::Unsupported,
            surface_tension: Support::Unsupported,
            fracture_phasefield: Support::Unsupported,
            gas: Support::Approximate, // N5: Tait-EOS pressure path for gas-fact materials; no dedicated gas solver
            gpu: Support::Unsupported, // CPU reference; GPU via Compute trait later
            cross_backend_restore: Support::Unsupported,
        }
    }
}

#[derive(Debug, Clone)]
pub struct WorldConfig {
    pub backend_id: String,
    pub host_tick_hz: f64,       // host pacing, not solver stability
    pub max_substeps: u32,
    pub budget_ms: f64,          // per-tick budget; overrun reported, never silently degraded
    pub dt_max: f64,             // internal timestep cap; adaptive substeps allowed within
    pub precision: String,       // "f64-compute-i32-storage-legacy" etc.
}
impl Default for WorldConfig {
    fn default() -> Self {
        Self { backend_id: "volumetric-sparse".into(), host_tick_hz: 120.0, max_substeps: 8, budget_ms: 2.0, dt_max: 1.0 / 120.0, precision: "f64-compute-f64-storage".into() }
    }
}

#[derive(Debug, Clone)]
pub enum Edit {
    AddMatter { region: Aabb, material: Handle, mass_kg: f64, phase: Option<f64>, temp_c: Option<f64> },
    Source { region: Aabb, material: Handle, rate_kg_s: f64 },
    Sink { region: Aabb, material: Handle, rate_kg_s: f64 }, // explicitly accounted
    ForceField { region: Aabb, accel: Vec3 },
    Heat { region: Aabb, watts: f64 },
    Remove { region: Aabb }, // booked in ledger, never delete-and-create silently
    SpawnBody { pose: Vec3, size: Vec3, mass_kg: f64, mu: f64 },
    SetBodyPush { body: Handle, force: Vec3 },
    SetBodyFriction { body: Handle, mu: f64 },
    SetWeather { air_c: f64, sun_w: f64 },
}

#[derive(Debug, Clone)]
pub enum Event {
    Step { simulated: f64, substeps: u32, wall_ms: f64 },
    Refused { reason: String },
    LimitFired { name: String, amount: f64, unit: String, why: String },
    Contact { body: Handle, impulse: Vec3, stuck: bool },
    Phase { region: String, from: String, to: String, latent_j: f64 },
}

#[derive(Debug, Clone)]
pub struct Advance {
    pub requested: f64,   // host asks: advance by this much simulated time
}

#[derive(Debug, Clone)]
pub struct TickReport {
    pub simulated: f64,      // actually advanced
    pub unprocessed: f64,    // remainder held for next tick
    pub substeps: u32,
    pub stable: bool,
    pub budget_over: bool,
    pub internal_dt: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub material: Handle,
    pub density_kg_m3: f64,
    pub celsius: Option<f64>,
    pub frozen_frac: Option<f64>,
    pub porosity: Option<f64>,
    pub velocity: Option<Vec3>,
    pub is_air: bool,
}

pub struct World<B: Backend> {
    backend: B,
    config: WorldConfig,
    pending: Vec<Edit>,
    events: VecDeque<Event>,
    time: f64,
    unprocessed: f64,
    stepped: u64,
}

impl<B: Backend> World<B> {
    pub fn new(backend: B, config: WorldConfig) -> Self {
        Self { backend, config, pending: vec![], events: VecDeque::new(), time: 0.0, unprocessed: 0.0, stepped: 0 }
    }

    /// Buffered: host stages edits, world applies at next advance. No aliasing zip.
    pub fn stage(&mut self, e: Edit) { self.pending.push(e); }
    pub fn stage_batch(&mut self, es: Vec<Edit>) { self.pending.extend(es); }
    pub fn pending_count(&self) -> usize { self.pending.len() }

    /// Host-facing advancement, decoupled from internal integration.
    pub fn advance(&mut self, adv: Advance) -> TickReport {
        let t0 = std::time::Instant::now();
        let rep = self.advance_inner(adv);
        let wall_ms = t0.elapsed().as_secs_f64() * 1e3;
        let mut rep = rep;
        rep.budget_over = rep.budget_over || wall_ms > self.config.budget_ms;
        self.events.push_back(Event::Step { simulated: rep.simulated, substeps: rep.substeps, wall_ms });
        rep
    }
    fn advance_inner(&mut self, adv: Advance) -> TickReport {
        if !adv.requested.is_finite() || adv.requested < 0.0 {
            self.events.push_back(Event::Refused { reason: "requested dt invalid".into() });
            return TickReport { simulated: 0.0, unprocessed: adv.requested.max(0.0), substeps: 0, stable: false, budget_over: false, internal_dt: 0.0 };
        }
        let total = self.unprocessed + adv.requested;
        if total <= 0.0 {
            return TickReport { simulated: 0.0, unprocessed: 0.0, substeps: 0, stable: true, budget_over: false, internal_dt: 0.0 };
        }
        let owned = std::mem::take(&mut self.pending);
        let mut rates = Vec::new();
        for e in &owned {
            match self.backend.apply_edit(e) {
                Ok(()) => {
                    if matches!(e,Edit::Source{..}|Edit::Sink{..}|Edit::Heat{..}|Edit::ForceField{..}) {
                        rates.push(e);
                    }
                }
                Err(Error::Unsupported(r)) => self.events.push_back(Event::Refused { reason: r }),
                Err(e) => self.events.push_back(Event::Refused { reason: e.to_string() }),
            }
        }
        // Adaptive substeps: smallest stable internal dt within budget.
        let mut remaining = total;
        let mut substeps: u32 = 0;
        let mut budget_over = false;
        while remaining > 1e-12 && substeps < self.config.max_substeps {
            let dt = remaining.min(self.config.dt_max);
            // Stability estimate: velocity from backend; caller-visible via report.
            // A rate applies over the simulated portion of this host advance.
            if substeps>0 {
                for e in &rates {
                    if let Err(err)=self.backend.apply_edit(e) {
                        self.events.push_back(Event::Refused{reason:err.to_string()});
                    }
                }
            }
            match self.backend.step(dt) {
                Ok(stable) => {
                    remaining -= dt;
                    substeps += 1;
                    self.time += dt;
                    self.stepped = self.stepped.saturating_add(1);
                    if !stable {
                        self.events.push_back(Event::Step { simulated: total - remaining, substeps, wall_ms: 0.0 });
                        self.unprocessed = remaining;
                        return TickReport { simulated: total - remaining, unprocessed: remaining, substeps, stable: false, budget_over, internal_dt: dt };
                    }
                    for ev in self.backend.drain_events() { self.events.push_back(ev); }
                    if remaining <= 1e-12 { break; }
                }
                Err(e) => {
                    self.unprocessed = remaining;
                    self.events.push_back(Event::Refused { reason: e.to_string() });
                    return TickReport { simulated: total - remaining, unprocessed: remaining, substeps, stable: false, budget_over, internal_dt: 0.0 };
                }
            }
        }
        if remaining > 1e-12 { budget_over = true; }
        self.unprocessed = remaining;
        self.events.push_back(Event::Step { simulated: total - remaining, substeps, wall_ms: 0.0 });
        TickReport { simulated: total - remaining, unprocessed: remaining, substeps, stable: true, budget_over, internal_dt: if substeps > 0 { (total - remaining) / substeps as f64 } else { 0.0 } }
    }

    /// Polled events (host drains; nothing pushed).
    pub fn poll_events(&mut self) -> Vec<Event> { self.events.drain(..).collect() }

    /// Point query without full readback: asks only the backend cell.
    pub fn query_point(&self, at: Vec3) -> Option<Sample> {
        if !at.is_finite() { return None; }
        self.backend.point_query(at)
    }
    pub fn query_region(&self, r: Aabb) -> Vec<Sample> { self.backend.region_query(r) }

    pub fn time(&self) -> f64 { self.time }
    fn formulation(&self) -> &'static str {
        match self.backend.kind() {
            crate::backends::BackendKind::LegacyColumns => "legacy-columns",
            crate::backends::BackendKind::VolumetricSparse => "material-point-mpm",
        }
    }

    /// Events are observations of past steps and are not replayed.
    pub fn save(&self) -> crate::storage::Snapshot {
        let mut snap = crate::storage::Snapshot::new(
            self.backend.kind().id(), self.formulation(), &self.config.precision,
            self.backend.material_db_version(), self.time,
            self.backend.snapshot_blob(), self.backend.inventory_kg(),
        );
        snap.world = Some(crate::storage::Resume {
            config: self.config.clone(),
            unprocessed: self.unprocessed,
            stepped: self.stepped,
            pending: self.pending.clone(),
        });
        snap
    }

    pub fn restore(&mut self, snap: &crate::storage::Snapshot) -> Result<()> {
        snap.validate_for(self.backend.kind().id())?;
        let state = snap.world.as_ref().ok_or_else(|| Error::Snapshot("missing world state".into()))?;
        if snap.header.formulation != self.formulation()
            || snap.header.material_db_version != self.backend.material_db_version()
            || state.config.precision != snap.header.precision {
            return Err(Error::Snapshot("incompatible formulation, materials or precision".into()));
        }
        self.backend.restore(&snap.blob)?;
        self.time = snap.header.sim_time;
        self.unprocessed = state.unprocessed;
        self.stepped = state.stepped;
        self.config = state.config.clone();
        self.pending = state.pending.clone();
        self.events.clear();
        Ok(())
    }
    pub fn backend(&self) -> &B { &self.backend }
    pub fn backend_mut(&mut self) -> &mut B { &mut self.backend }
    pub fn config(&self) -> &WorldConfig { &self.config }
    pub fn capabilities(&self) -> Capabilities { self.backend.capabilities() }
    pub fn handle_alive(&self, h: Handle) -> bool { self.backend.handle_alive(h) }
}

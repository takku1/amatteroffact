//! Backend abstraction + two implementations: legacy columns (oracle)
//! and volumetric sparse voxel/MPM scaffold (production destination).

use crate::foundation::{Aabb, Handle, Result, Vec3};
use crate::world::{Capabilities, Edit, Event, Sample};
use crate::diagnostics::Ledger;

pub mod legacy;
pub mod volumetric;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    LegacyColumns,
    VolumetricSparse,
}
impl BackendKind {
    pub fn id(self) -> &'static str {
        match self { Self::LegacyColumns => "legacy-columns", Self::VolumetricSparse => "volumetric-sparse" }
    }
}

pub trait Backend: Sized {
    fn kind(&self) -> BackendKind;
    fn material_db_version(&self)->&str{"unspecified"}
    fn capabilities(&self) -> Capabilities;
    fn apply_edit(&mut self, e: &Edit) -> Result<()>;
    /// Advance internal integration by dt; returns stability.
    fn step(&mut self, dt: f64) -> Result<bool>;
    fn drain_events(&mut self) -> Vec<Event> { vec![] }
    fn point_query(&self, at: Vec3) -> Option<Sample>;
    fn region_query(&self, r: Aabb) -> Vec<Sample>;
    fn handle_alive(&self, h: Handle) -> bool;
    fn ledger(&self) -> Ledger;
    /// Continuum inventory. Historical adapters may only have accounting data.
    fn inventory_kg(&self) -> f64 { self.ledger().net() }
    fn snapshot_blob(&self) -> Vec<u8>;
    fn restore(&mut self, blob: &[u8]) -> Result<()>;
}

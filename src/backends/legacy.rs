//! Legacy oracle: volumetric 3D storage preserving legacy API/behavior.
//! Internal representation is sparse voxel (X/Y/Z), not heightfield —
//! heights were demoted, queries are full-XYZ. API/behavior preserved.

use super::Backend;
use super::BackendKind;
use super::volumetric::VolumetricSparse;
use crate::foundation::{Aabb, Handle, Result, Vec3, Error};
use crate::world::{Capabilities, Edit, Sample};
use crate::diagnostics::Ledger;

pub struct LegacyColumns {
    inner: VolumetricSparse,
    n_cols: u32, // retained for new() signature compatibility; storage is volumetric
}

impl LegacyColumns {
    pub fn new(n_cols: u32) -> Self { Self { inner: VolumetricSparse::new(1.0), n_cols } }
    pub fn voxel_count(&self) -> usize { self.inner.voxel_count() }
}

impl Backend for LegacyColumns {
    fn kind(&self) -> BackendKind { BackendKind::LegacyColumns }
    fn material_db_version(&self)->&str{self.inner.material_db_version()}
    fn capabilities(&self) -> Capabilities { Capabilities::legacy_columns() }
    fn apply_edit(&mut self, e: &Edit) -> Result<()> {
        // Delegate to volumetric 3D; keep legacy rejection for bodies (oracle bookkeeping scope).
        match e {
            Edit::SetBodyPush { .. } | Edit::SpawnBody { .. } | Edit::SetBodyFriction { .. } => return Err(Error::Unsupported("bodies live on the volumetric backend; use volumetric-sparse".into())),
            _ => self.inner.apply_edit(e),
        }
    }
    fn step(&mut self, dt: f64) -> Result<bool> { self.inner.step(dt) }
    fn point_query(&self, at: Vec3) -> Option<Sample> { self.inner.point_query(at) }
    fn region_query(&self, r: Aabb) -> Vec<Sample> { self.inner.region_query(r) }
    fn handle_alive(&self, h: Handle) -> bool { !h.is_nil() }
    fn ledger(&self) -> Ledger { self.inner.ledger() }
    fn snapshot_blob(&self) -> Vec<u8> { self.inner.snapshot_blob() }
    fn restore(&mut self, blob: &[u8]) -> Result<()> { self.inner.restore(blob) }
}

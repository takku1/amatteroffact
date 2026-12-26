//! MatterBaby: host-independent, backend-independent composition-aware
//! volumetric matter component.
//!
//! Destination: general-purpose volumetric 3D matter (Gaia kernel).
//! Compatibility backend: legacy columns (regression oracle only).
//! See `ARCHITECTURE.md`, `BASELINE.md`, `STATUS.md`.
//!
//! # Contract (host survives backend swap)
//!
//! * Positions/regions `Vec3`/volumes; no column/order/layer concepts.
//! * Opaque generational handles; buffered edits; polled events.
//! * Point queries without full readback.
//! * Host tick separate from internal numerical timestep + substeps.
//! * Versioned snapshots with backend/formulation/material provenance.
//! * Composition-aware materials, per-property models, honest capabilities.
//!
//! Physics is implemented/tested/partially-validated/experimental/known-defective
//! — never "validated" wholesale. Regression baselines document, not certify.

pub mod foundation;
pub mod materials;
mod thermodynamics;
pub use thermodynamics::PhaseResponse;
pub mod rules;
pub mod mpm;
pub mod experiment;
pub mod runs;
pub mod constitutive;
pub mod particles;
pub mod backends;
pub mod world;
pub mod storage;
pub mod diagnostics;

// Re-export the host contract surface.
pub use foundation::{Vec3, Aabb, Handle, Generational, Error, Result};
pub use materials::{Composition, MaterialDef, MaterialDb, PropertyModel, Fact, Basis, PhaseFrac, Arrangement};
pub use rules::RuleSet;
pub use world::{World, WorldConfig, Edit, Event, TickReport, Advance, Capabilities, Support};
pub use backends::{Backend, BackendKind};
pub use storage::{Snapshot, SnapshotHeader, FORMAT_VERSION};
pub use diagnostics::{Ledger, Limit, Conservation, Diagnostics};

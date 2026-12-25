//! Units, geometry, handles, errors. No solver knowledge.

use std::fmt;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub fn new(x: f64, y: f64, z: f64) -> Self { Self { x, y, z } }
    pub fn dot(self, o: Self) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: Self) -> Self {
        Self { x: self.y * o.z - self.z * o.y, y: self.z * o.x - self.x * o.z, z: self.x * o.y - self.y * o.x }
    }
    pub fn norm(self) -> f64 { self.dot(self).sqrt() }
    pub fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    pub fn scale(self, s: f64) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
    // Render scope: not a simulation domain.
}
impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Self { Self { min, max } }
    pub fn contains(&self, p: Vec3) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y && p.z >= self.min.z && p.z <= self.max.z
    }
    pub fn volume(&self) -> f64 {
        ((self.max.x - self.min.x) * (self.max.y - self.min.y) * (self.max.z - self.min.z)).max(0.0)
    }
    pub fn center(&self) -> Vec3 { self.min.add(self.max.sub(self.min).scale(0.5)) }
}

/// Opaque generational handle: index + generation, no layout exposed.
/// Stale generations are rejected, never silently reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle {
    index: u32,
    generation: u32,
}
/// Generational liveness trait for the host-facing arena.
pub trait Generational {
    fn handle(&self) -> Handle;
    fn is_live(&self) -> bool;
}
impl Handle {
    pub fn new(index: u32, generation: u32) -> Self { Self { index, generation } }
    pub fn index(self) -> u32 { self.index }
    pub fn generation(self) -> u32 { self.generation }
    pub fn nil() -> Self { Self { index: u32::MAX, generation: 0 } }
    pub fn is_nil(self) -> bool { self.index == u32::MAX }
}
impl Hash for Handle {
    fn hash<H: Hasher>(&self, s: &mut H) { self.index.hash(s); self.generation.hash(s); }
}
impl fmt::Display for Handle {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.is_nil() { write!(f, "nil") } else { write!(f, "{}@{}", self.index, self.generation) }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    StaleHandle(Handle),
    Invalid(Vec3),
    Unsupported(String),
    Snapshot(String),
    BudgetExceeded(String),
    NonFinite(String),
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::StaleHandle(h) => write!(f, "stale handle {h}"),
            Error::Invalid(p) => write!(f, "invalid position {p:?}"),
            Error::Unsupported(s) => write!(f, "unsupported: {s}"),
            Error::Snapshot(s) => write!(f, "snapshot: {s}"),
            Error::BudgetExceeded(s) => write!(f, "budget exceeded: {s}"),
            Error::NonFinite(s) => write!(f, "non-finite: {s}"),
        }
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;

/// Determinism policy: fixed iteration order, no hashmap-order dependence,
/// integer/ordered accumulation where bit-identity is claimed.
pub mod determinism {
    /// Bit-identical guaranteed for pure consolidation under controlled env.
    pub const BIT_IDENTICAL_FOR_RELOCATION: bool = true;
    /// Physical corrections use validation, not bit-identity.
    pub const BIT_IDENTICAL_UNIVERSAL: bool = false;
}

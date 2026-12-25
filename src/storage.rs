//! Versioned snapshots. Backend/formulation provenance is mandatory;
//! cross-backend restore is never promised without demonstration.

use crate::foundation::{Error, Result};

pub const FORMAT_VERSION: u32 = 2; // v1 legacy column inches; v2 backend-agnostic
pub const BEHAVIOR_VERSION: u32 = 2; // simulation behavior version (separate from API + schema)

#[derive(Debug, Clone)]
pub struct SnapshotHeader {
    pub format_version: u32,
    pub behavior_version: u32,
    pub backend_id: String,
    pub formulation: String,      // "columns-6layer" | "sparse-voxel-mpm"
    pub precision: String,        // "i32-um" | "f64"
    pub material_db_version: String,
    pub feature_flags: Vec<String>,
    pub sim_time: f64,
}

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub header: SnapshotHeader,
    pub mass_kg: f64,
    pub heat_book: i64,     // legacy column checksum equivalent
    pub blob: Vec<u8>,      // backend payload
}

impl Snapshot {
    pub fn new(backend_id: &str, formulation: &str, precision: &str, db: &str, sim_time: f64, blob: Vec<u8>, mass_kg: f64) -> Self {
        Self {
            header: SnapshotHeader {
                format_version: FORMAT_VERSION,
                behavior_version: BEHAVIOR_VERSION,
                backend_id: backend_id.into(),
                formulation: formulation.into(),
                precision: precision.into(),
                material_db_version: db.into(),
                feature_flags: vec![],
                sim_time,
            },
            mass_kg,
            heat_book: 0,
            blob,
        }
    }

    pub fn validate_for(&self, backend_id: &str) -> Result<()> {
        if self.header.backend_id != backend_id {
            return Err(Error::Snapshot(format!("backend {} cannot restore {} (cross-backend unproven)", backend_id, self.header.backend_id)));
        }
        if self.header.format_version != FORMAT_VERSION {
            return Err(Error::Snapshot(format!("format v{} != current v{}", self.header.format_version, FORMAT_VERSION)));
        }
        Ok(())
    }

    /// Deterministic round-trip: serialize -> checksum-stable bytes (flags preserved).
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.header.format_version.to_le_bytes());
        out.extend_from_slice(&self.header.behavior_version.to_le_bytes());
        out.extend_from_slice(self.header.backend_id.as_bytes());
        out.push(0);
        out.extend_from_slice(self.header.formulation.as_bytes());
        out.push(0);
        out.extend_from_slice(self.header.precision.as_bytes());
        out.push(0);
        out.extend_from_slice(self.header.material_db_version.as_bytes());
        out.push(0);
        // Feature flags: count + each null-terminated.
        out.extend_from_slice(&(self.header.feature_flags.len() as u32).to_le_bytes());
        for f in &self.header.feature_flags { out.extend_from_slice(f.as_bytes()); out.push(0); }
        out.extend_from_slice(&self.header.sim_time.to_le_bytes());
        out.extend_from_slice(&self.mass_kg.to_le_bytes());
        out.extend_from_slice(&self.heat_book.to_le_bytes());
        out.extend_from_slice(&(self.blob.len() as u64).to_le_bytes());
        out.extend_from_slice(&self.blob);
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 24 { return Err(Error::Snapshot("truncated snapshot".into())); }
        let fv = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
        let bv = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
        if fv != FORMAT_VERSION {
            return Err(Error::Snapshot(format!("unsupported format v{fv} (want v{FORMAT_VERSION}); legacy v1 rejected at this layer")));
        }
        let mut off = 8usize;
        let read_cstr = |b: &[u8], off: &mut usize| -> String {
            let start = *off;
            while *off < b.len() && b[*off] != 0 { *off += 1; }
            let s = String::from_utf8_lossy(&b[start..*off]).to_string();
            *off += 1;
            s
        };
        let backend_id = read_cstr(bytes, &mut off);
        let formulation = read_cstr(bytes, &mut off);
        let precision = read_cstr(bytes, &mut off);
        let db = read_cstr(bytes, &mut off);
        if bytes.len() < off + 4 { return Err(Error::Snapshot("truncated flags".into())); }
        let nflags = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap()) as usize; off += 4;
        let mut feature_flags = vec![];
        for _ in 0..nflags { feature_flags.push(read_cstr(bytes, &mut off)); }
        if bytes.len() < off + 8 + 8 + 8 + 8 { return Err(Error::Snapshot("truncated numeric fields".into())); }
        let sim_time = f64::from_le_bytes(bytes[off..off + 8].try_into().unwrap()); off += 8;
        let mass_kg = f64::from_le_bytes(bytes[off..off + 8].try_into().unwrap()); off += 8;
        let heat_book = i64::from_le_bytes(bytes[off..off + 8].try_into().unwrap()); off += 8;
        let n = u64::from_le_bytes(bytes[off..off + 8].try_into().unwrap()) as usize; off += 8;
        if bytes.len() < off + n { return Err(Error::Snapshot("truncated payload".into())); }
        Ok(Self {
            header: SnapshotHeader { format_version: fv, behavior_version: bv, backend_id, formulation, precision, material_db_version: db, feature_flags, sim_time },
            mass_kg, heat_book, blob: bytes[off..off + n].to_vec(),
        })
    }
}

# MatterBaby — volumetric matter kernel for Gaia

Host-independent, backend-independent Rust component. Destination: full volumetric 3D.
Compatibility: legacy columns (oracle). Validation: Watch3D.

```rust
use matterbaby::{Aabb, Handle, Snapshot, Vec3, World, WorldConfig, Advance, Edit};
use matterbaby::backends::volumetric::VolumetricSparse;

let mut world = World::new(VolumetricSparse::new(0.5), WorldConfig::default());
world.stage(Edit::AddMatter {
    region: Aabb::new(Vec3::new(0.0,0.0,0.0), Vec3::new(2.0,2.0,1.0)),
    material: Handle::new(7,1), mass_kg: 2000.0, phase: None, temp_c: Some(20.0),
});
let report = world.advance(Advance { requested: 1.0/120.0 });
assert!(report.substeps >= 1);
if let Some(s) = world.query_point(Vec3::new(1.0,1.0,0.5)) { println!("{:?}", s); }
let snap = Snapshot::new("volumetric-sparse","sparse-voxel-mpm","f64","test", world.time(), world.backend().snapshot_blob(), 2000.0);
println!("snapshot {} bytes", snap.encode().len());
```

Docs: `ARCHITECTURE.md` (contract + better math), `BASELINE.md` (source `cbf7d1d` record), `STATUS.md`, `CHANGELOG.md`.
Tests: `cargo test` — 10 contract regressions (handles, buffering, point queries, snapshots, oracle mass, per-property models, honesty).

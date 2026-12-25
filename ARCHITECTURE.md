# MatterBaby architecture (backend-independent, volumetric destination)

## Identity
General-purpose volumetric matter simulation library — host-independent, composition-aware, conservation-driven, GPU-oriented (via Compute trait), scientifically validated. Legacy columns = compatibility backend / regression oracle. Target = full volumetric 3D. Validation = Watch3D. Consumer = Gaia.

## Host contract (survives backend swap)
- Full 3D everywhere: `Vec3`/Aabb XYZ, voxel grids X/Y/Z, `project/advect/contact` along all axes. `query_point` and `region_query` test z as a real axis (inside vs. air above). No heightfield, columns, or `[f64; 2]` anywhere in this repo. The former `legacy/` 2.5D verbatim tree is removed; oracle behavior is preserved via `oracle3d` volumetric tests.
- Material occupancy + composition; state + force fields; spatial/boundary queries; conserved quantities + diagnostics.
- Buffered edits (add/source/sink/remove/force/heat/body/weather); polled events; explicit numerical capabilities.
- Opaque generational `Handle{index,generation}`; stale rejected; no layout exposure.
- Point queries without full readback (`query_point`/`region_query` single-cell); full readback only via explicit snapshot.
- Time split: host `advance(requested)` vs internal `step(dt)` with adaptive substeps, `TickReport{simulated,unprocessed,substeps,stable,budget_over,internal_dt}`.
- Snapshots: backend/formulation/precision/material-DB/feature/format version mandatory; cross-backend restore `Unsupported` unless demonstrated.

## Modules (logical, not crate-per-dir)
- `foundation` math/units/IDs/errors, determinism policy
- `materials` composition/microstructure/phase + per-property models (additive mass, volume-mixture density, Voigt/Reuss/Hill, interface friction, phase-equilibrium data)
- `backends::legacy` volumetric oracle (same API, 3D voxel storage, ledger/limits names)
- `backends::volumetric` sparse voxel/MPM scaffold (projection, Signorini-Coulomb, NGF/enthalpy/Biot routing)
- `world` host contract + capabilities
- `storage` versioned snapshots; `diagnostics` conservation/limits/technique table

## Better math (2024–25 integrated, doc 28)
SIMPLE+omega+jv-closure projection (compatible div/grad adjoint Poisson, Jacobi/PCG; Tait only where compressible; 2024 mixed u-p MPM for locking) · Signorini-Coulomb friction cone + torque ∫r×σn shared with pressure (StiffGIPC/Implicit-Contact-Model refs; No-Free-Slide caveat) · μ(I)+NGF ḡ=Ad²∇²g−(g−g_loc)/t₀ with ξ · objective F=FeFp return-mapping J-library · enthalpy h(T,f)+L Stefan · Biot σ′=σ−αpI + Darcy FV-MPM two-velocity · balanced-force VOF/PLIC Laplace 72 Pa · phase-field Griffith G≥Gc · AMReX-style AMR with conservation gates. Neural constitutive = offline discovery rig only, never runtime.

## Why not column-centered
Columns are a storage choice, not what matter is (STATUS). Public API carries no `LAYERS`, `Column`, page, or tile concepts. Legacy knowledge stays behind `BackendKind::LegacyColumns`.

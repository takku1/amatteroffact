# MatterBaby: status

**Last Updated:** 25 December 2026

**Current Phase:** Rebuilt component v0.2.0 — host-independent contract + both backends live; volumetric scaffold under validation.

**Active Focus:** Production volumetric MPM cycle integrated (P2G/stress/G2P/F/advection in Backend::step); next: F-decomposition, plastic history, certified traction integral, GPU.

**Architecture Summary:** Backend-independent host API over sparse-voxel volumetric backend (destination) with legacy column backend preserved as regression oracle. Composition-aware materials with per-property models, generational handles, buffered edits/polled events, point queries, separated host/integration time, versioned snapshots.

**Key Decisions:** Not a clone — rebuilt; columns not the foundation; diamond/graphite structure rule; no universal combine law; bit-identity only for relocation; gases architectural not current; validated evidence supersedes stale docs.

**Deprecated/Legacy:** Column solver = compatibility only; scalar-threshold fracture, teleport contact, imposed buoyancy, stiff-EOS pressure retired per ledger.

**Last Updated:** 2026-12-25

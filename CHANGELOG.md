# Changelog

## 0.2.0 — 2026-12-25 — Rebuild (not clone)
- Backend-independent `World` contract: handles, buffered edits, polled events, point queries, host/integration split.
- `legacy-columns` CPU oracle (mass conservation, source/sink accounting) and `volumetric-sparse` scaffold (Chorin projection, Signorini-Coulomb, NGF/enthalpy/Biot hooks).
- Composition-aware `MaterialDb` (earth.toml preserved, Assumed provenance) + per-property models; `PhaseEquilibrium` refuses universal mean.
- Versioned snapshots (v2) with backend/format rejects; 10 contract regression tests.
- Baseline/architecture documented; vintage test run stopped pre-complete (wgpu build), no source touch.

## 0.1.0 (source) — gamematerialtest `cbf7d1d` — baseline reference only.

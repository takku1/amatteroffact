# 24 External solvers and volumetric architecture

24 December 2026. What to reuse, what to research, and what MatterBaby is.
Supplements the body–matter master prompt; does not replace it.

## Identity

MatterBaby is a general-purpose computational matter kernel: authoritative
physical state (composition, mass, momentum, energy, occupancy, history),
constitutive evaluation, physical evolution, contact and coupling, transport,
transformation, conservation accounting, spatial queries, and numerical
validity reporting. Voxel grids, particle systems, planetary shells and
rigid-body engines are implementations or consumers of those capabilities,
not the identity. The current height-column solver stays where its
approximations remain valid; it must not define the domain's limits.

The host application supplies domain geometry, coordinate transforms,
gravity and other external forces, boundary conditions, environment, required
accuracy, budgets, and activation. Gaia keeps cube-sphere indexing, planetary
gravity, and geological history; none of that enters the kernel.

## External projects: verified verdicts

Every fact below was checked 24 Dec 2026 against the project's own pages.
Nothing below was cloned, built, or benchmarked — reuse verdicts are
"investigate", never "adopted".

| Project | Verified status | Role for us |
|---|---|---|
| Nexus (dimforge/nexus) | Apache-2.0, Rust, WebGPU/Metal/CUDA/CPU; official docs confirm MPM for deformables/granular/fluid **with one-way rigid coupling**; young, heavy development | Top reuse investigation: GPU implementation patterns, MPM reference; do not depend on it — one-way coupling is exactly our hard problem |
| wgsparkl (dimforge/wgsparkl) | Apache-2.0, "MPM on WebGPU", earlier study project | Read for particle-grid transfers and WGSL MPM technique |
| slosh (dimforge/slosh) | Apache-2.0, cross-platform MPM in Rust + Slang, 2D/3D examples | Read alongside wgsparkl; Slang route is worth noting for shader portability |
| Rapier (+Parry) | Apache-2.0, CPU-only, f32, `enhanced-determinism` (bitwise across thread counts), soft bodies with plasticity/tearing since 0.36 | Body dynamics, joints, collision, determinism patterns; soft-body plasticity model as reference. Never the owner of material state |
| Salva | Apache-2.0, CPU SPH+PBF, pressure/viscosity/surface-tension/multiphase, optional two-way Rapier coupling; games/animation focus | Fluid-solver reference experiments only (pressure, viscosity, interfaces) |
| Bevy | ECS + rendering + scheduling | Optional play3d frontend at most. Never a kernel dependency: the kernel is a headless compute library |
| OpenVDB / NanoVDB / GVDB | OpenVDB CPU-oriented, now Apache-2.0; NanoVDB GPU-friendly but historically static-topology (dynamic GPU topology is Nov 2026 research, fVDB 0.7); GVDB is the superseded CUDA-era line | Pattern yes, library no: shallow tree + bitmask nodes + brick pools map onto our page pool, which already implements the core idea. All are C++, none is Rust/wgpu |
| MLS-MPM + CPIC (Hu et al. 2018) | Claims confirmed verbatim: cutting, dynamic open boundaries, two-way rigid coupling via colored distance fields | Primary volumetric-mechanics paper to reproduce, not just cite |

Scores from the directive stand as research priorities, not measured
ratings: Nexus/wgsparkl and MLS-MPM/CPIC 10, sparse bricks 9, Rapier/Parry
and Salva 8, Bevy 3.

## Science correction (binding)

Solids, liquids and gases do not sit on one slider. A material is a bundle
of independent properties — stiffness, brittleness, porosity, permeability,
viscosity, yield, reactivity — each with its own constitutive law, state
variables and validity range. No universal resistance coefficient, no
interpolation between unrelated models. The engine selects models from
declared capabilities and validity conditions, never from material names.
(This is already the materials-file rule in [14](14-programming-model.md).)

## Architecture: one framework, candidate methods

One physical framework, multiple numerical representations. Candidates, not
commitments: layered continuum (reduced order), MPM/CPIC (large deformation,
volumetric interaction), finite volume (conservative fluid/thermal
transport), rigid-body solver (bodies, joints, contact), DEM (resolved
grains), SPH (particle fluids) — over adaptive spatial infrastructure
(sparse bricks, particle pools, hierarchical indexing, GPU memory) on the
wgpu backend. Sparse grids and MPM are not alternatives; bricks can host the
active MPM grid, FV fields, and particle neighborhoods.

Solver interop is by conservative contract, decided before any second method
lands: state ownership, conserved quantities, interface/thermal/constituent
fluxes, force/torque exchange, boundary compatibility, temporal sync,
resolution transitions with stress/deformation/history preserved, error
estimates, unsupported-state reporting. No duplicate matter, no double-counted
contact/pressure/buoyancy/drag. Reject transitions that lose required state.

## Decision matrix (status: open, evidence-gated)

1. Extend columns — keep where valid; cannot express overhangs, burial,
   or disconnected volumes (shown in [09](09-representations.md)).
2. Sparse volumetric continuum grids — strong candidate; pattern proven
   by our page pool, needs the dynamics law (docs [16](16-slip-inside-ground.md), [18](18-ground-in-motion.md) bound what naive forms get wrong).
3. MLS-MPM/CPIC — high-priority research candidate; reproduce cutting,
   buoyancy, two-way coupling first.
4. Other particle-grid methods — compare against the same bar.
5. External solver integration (Nexus et al.) — reuse patterns and
   reference results; no wholesale adoption before benchmarks.
6. Conservative hybrids — the likely end state, entered through the
   interop contract, never as parallel architectures or new mode flags.

## Next checkpoints (in order)

1. Clone and build slosh/wgsparkl examples; run their 2D/3D demos.
2. Reproduce MLS-MPM/CPIC cutting + buoyancy + two-way coupling on a small
   domain; check conservation and determinism the way our lab does.
3. Port our benchmark cases into the reproduced setup: rigid body into
   liquid, floating/sinking densities, body into grains, collapse burying a
   body, yield-stress entry, fracture, cutting, confined flow, phase change,
   rotated gravity. Analytical/converged references only, no_modes.
4. Measure: conservation error, determinism, convergence, memory, p50/p99.
5. Only then: interop contract draft, then isolated integration checkpoints.

## Explicitly not done here

No repository was cloned, built, or benchmarked; no dependency added; no
engine code changed. Nexus MPM maturity beyond its docs, Slang toolchain
fit, and NanoVDB-dynamic-topology readiness are all unverified and belong to
checkpoints 1–4, not to this document.

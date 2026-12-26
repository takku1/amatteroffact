# Particle-grid gradient fidelity study (2026-12-26)

Question (audit priority 2, from finding F3): how accurate is the
deformation-gradient update near free surfaces and for small
particle clouds? Method: impose the exact shear field
v_x = 0.5 (z - z_c) on a snow lattice (one step, dt = 1/120),
read the center particle's F[0][2] against the analytic value.
Cell size 1.0 m throughout; "sparse" = 0.3 m spacing,
"dense" = 0.15 m spacing; "halo" = one extra particle layer
moving with the same field around the measured cloud.

| Configuration | Fidelity (measured / analytic) |
| --- | --- |
| 3^3 sparse | 0.26 |
| 5^3 sparse | 0.60 |
| 7^3 sparse | 0.82 |
| 9^3 sparse | 0.86 |
| 13^3 sparse | 1.01 |
| 9^3 sparse + halo | 0.96 |
| 13^3 sparse + halo | 1.01 |
| 7^3 dense | 0.35 |
| 13^3 dense | 0.77 |

## Interpretation

Fidelity tracks the cloud's size IN GRID CELLS and the center
particle's distance from the free surface, not the particle
count: the dense 7^3 cloud (0.9 m across, inside ~1 cell) reads
worse than the sparse 5^3. The error is a boundary layer about
one cell thick at free surfaces, caused by one-sided P2G
coverage: boundary nodes receive velocity from one side only,
so the grid field near the surface is a damped, shifted image
of the particle field, and particles advecting their F with
that grid gradient under-read. Interior particles (a cell or
more from any surface) are accurate to ~1%. A halo of
co-moving particles restores most of the deficit (0.86 -> 0.96),
confirming the coverage mechanism.

## Options

1. Wider kernels (quadratic/cubic B-spline): support grows to
   1.5-2 cells; reduces the bias, does not remove it; touches
   every transfer in the engine.
2. Corrected gradient (per-particle moment-matrix
   renormalization, MLS-style): restores first-order
   completeness on truncated stencils; a 3x3 solve per particle
   per step; the principled fix for exactly this error class.
3. APIC-style affine transfer: the F update can use the
   per-particle affine matrix, exact for linear fields at any
   coverage; strongest fix, but a transfer rewrite and a
   snapshot-format change (per-particle C matrix).
4. Accept and document: current state. Interior physics is
   accurate; thin structures and small clouds systematically
   under-deform.

Recommendation: (2) as the scheduled fix — bounded scope,
directly targets the measured mechanism; (3) if a transfer
rewrite is ever undertaken for other reasons. Until then the
measured curve is pinned by the regression gate
p2_fidelity_curve_pinned: no transfer change may push a pinned
configuration more than 0.03 below these values.

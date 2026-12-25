//! Promoted MPM transfer math from research/volumetric/mpm/main.rs.
//! F0 gate: linear (tent) B-spline partition of unity (weights sum to 1).
//! Quadratic APIC/P3D path is future work; F1-F5 red (see PROMOTION.md).

/// Linear tent kernel N(d) = max(1 - |d|, 0). Partition of unity is exact.
pub fn kernel(d: f64) -> f64 { (1.0 - d.abs()).max(0.0) }

/// Weights over nodes at cell offsets -1, 0, 1 from fractional position t.
pub fn bspline1(t: f64) -> [f64; 3] {
    [-1.0, 0.0, 1.0].map(|k| kernel(t - k))
}

/// F0 invariant: sum == 1 for any t in [0,1).
pub fn weights_sum(px: f64, cell: f64) -> f64 {
    let g = (px / cell).fract();
    bspline1(g).iter().sum::<f64>()
}

//! Volumetric body queries over live engine columns.
//!
//! A body is a box (footprint × height) sitting in the column field. This
//! module answers, from the columns alone: what space the body shares with
//! matter, what that matter is, how much liquid it displaces, what bears it,
//! and which way the ground tilts. No material names steer anything; the
//! numbers just describe the overlap.
//!
//! Stacking assumption (matches the renderer's `top` convention): solids
//! (rock, rubble, sand, mud, snow) pile from the floor, liquids (lava, water)
//! sit on top of the solids. Where the engine's true arrangement differs,
//! these are estimates — see the gaps list in the findings doc.

use matter::*;

/// Height of the walker, m. The engine gets the same number (`Thing::tall`).
pub const BODY_H: f64 = 1.8;
const G: f64 = 9.81;

fn rho(k: usize) -> f64 {
    match k {
        LAVA => 2700.0,
        WATER => 1000.0,
        _ => 0.0,
    }
}

/// What the columns say about one body at one moment. All volumes in m³,
// all areas in m², forces in N.
#[derive(Clone, Copy)]
pub struct BodyQuery {
    /// Fraction of body volume inside liquid (0 = dry, 1 = fully immersed).
    pub submerged_frac: f64,
    /// Buoyant force from displaced liquid (hydrostatic estimate).
    pub buoyancy_n: f64,
    /// Body weight for comparison: buoyancy/weight > 1 means rising.
    pub weight_n: f64,
    /// Liquid volume displaced, per liquid layer (layer, m³).
    pub displaced: [(usize, f64); 2],
    /// Footprint area touching solid matter (m²).
    pub contact_area: f64,
    /// Volume of body below the solid top (m²-weighted m³; > 0 = wedged in).
    pub solid_overlap_vol: f64,
    /// Highest solid top under the footprint (m).
    pub support_top: f64,
    /// Deepest liquid under the footprint (m).
    pub liquid_depth: f64,
    /// Ground normal from the solid-top gradient (world x, up, world z).
    pub ground_normal: [f32; 3],
}

/// Sample the columns under an axis-aligned footprint.
/// `at` = body centre in metres, `size` = footprint, `z0` = underside height,
/// `mass` = body mass in kg, `n`, `dx` = world shape.
pub fn query_body(cols: &[Column], n: u32, dx: f64, at: [f32; 2], size: [f32; 2], z0: f64, mass: f32) -> BodyQuery {
    let w = n as usize;
    let (x0, x1) = (at[0] as f64 - size[0] as f64 / 2.0, at[0] as f64 + size[0] as f64 / 2.0);
    let (y0, y1) = (at[1] as f64 - size[1] as f64 / 2.0, at[1] as f64 + size[1] as f64 / 2.0);
    let (cx0, cx1) = ((x0 / dx).floor() as i32, (x1 / dx).ceil() as i32);
    let (cy0, cy1) = ((y0 / dx).floor() as i32, (y1 / dx).ceil() as i32);
    let mut solid_vol = 0.0;
    let mut contact = 0.0;
    let mut lava_vol = 0.0;
    let mut water_vol = 0.0;
    let mut support_top = f64::NEG_INFINITY;
    let mut liquid_depth: f64 = 0.0;
    for cy in cy0..cy1 {
        for cx in cx0..cx1 {
            if cx < 0 || cy < 0 || cx >= n as i32 || cy >= n as i32 {
                continue;
            }
            // Overlap area of this cell with the footprint (fractional edges).
            let ox = ((cx as f64 + 1.0) * dx).min(x1) - (cx as f64 * dx).max(x0);
            let oy = ((cy as f64 + 1.0) * dx).min(y1) - (cy as f64 * dx).max(y0);
            if ox <= 0.0 || oy <= 0.0 {
                continue;
            }
            let area = ox * oy;
            let c = &cols[(cy as usize) * w + cx as usize];
            let m = |u: i32| metres(u);
            let solid = m(c.rock) + m(c.h[RUBBLE]) + m(c.h[SAND]) + m(c.h[MUD]) + m(c.h[SNOW]);
            let lava = m(c.h[LAVA]);
            let water = m(c.h[WATER]);
            let liquid_top = solid + lava + water;
            support_top = support_top.max(solid);
            liquid_depth = liquid_depth.max(lava + water);
            // Solid matter inside the body's span = interpenetration.
            solid_vol += area * (solid - z0).clamp(0.0, BODY_H);
            if solid >= z0 - 0.02 {
                contact += area;
            }
            // Liquid displaced = overlap of body span with the liquid band.
            let lo = z0.max(solid);
            let hi = (z0 + BODY_H).min(liquid_top);
            if hi > lo {
                let wet = (hi - lo) * area;
                let tot = (lava + water).max(1e-9);
                lava_vol += wet * lava / tot;
                water_vol += wet * water / tot;
            }
        }
    }
    let body_vol = size[0] as f64 * size[1] as f64 * BODY_H;
    let buoy = G * (rho(LAVA) * lava_vol + rho(WATER) * water_vol);
    let weight = mass as f64 * G;
    // Ground normal from the solid-top field around the footprint centre.
    let top_at = |x: f64, y: f64| {
        let cx = (x / dx).floor().clamp(0.0, (n - 1) as f64) as usize;
        let cy = (y / dx).floor().clamp(0.0, (n - 1) as f64) as usize;
        let c = &cols[cy * w + cx];
        metres(c.rock + c.h[RUBBLE] + c.h[SAND] + c.h[MUD] + c.h[SNOW])
    };
    let e = dx;
    let gx = (top_at(at[0] as f64 + e, at[1] as f64) - top_at(at[0] as f64 - e, at[1] as f64)) / (2.0 * e);
    let gz = (top_at(at[0] as f64, at[1] as f64 + e) - top_at(at[0] as f64, at[1] as f64 - e)) / (2.0 * e);
    let l = (gx * gx + 1.0 + gz * gz).sqrt();
    BodyQuery {
        submerged_frac: (lava_vol + water_vol) / body_vol.max(1e-9),
        buoyancy_n: buoy,
        weight_n: weight,
        displaced: [(LAVA, lava_vol), (WATER, water_vol)],
        contact_area: contact,
        solid_overlap_vol: solid_vol,
        support_top: if support_top.is_finite() { support_top } else { z0 },
        liquid_depth,
        ground_normal: [(-gx / l) as f32, (1.0 / l) as f32, (-gz / l) as f32],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flat rock at 1.0 m with 1.0 m of water: 4x4 columns, no GPU needed.
    fn tank(n: u32, rock_m: f64, water_m: f64) -> Vec<Column> {
        (0..n * n)
            .map(|_| Column { rock: units(rock_m), h: [0, 0, 0, 0, units(water_m), 0], kind: 0 })
            .collect()
    }

    #[test]
    fn floating_body_matches_archimedes() {
        // 80 kg on a 0.4x0.4 footprint in water: equilibrium draft is 0.5 m,
        // so the underside sits 0.5 under the 2.0 m surface. Displaced
        // 0.08 m^3 -> 785 N of buoyancy against 785 N of weight. Equilibrium.
        let cols = tank(4, 1.0, 1.0);
        let q = query_body(&cols, 4, 0.25, [0.5, 0.5], [0.4, 0.4], 1.5, 80.0);
        assert!((q.buoyancy_n - q.weight_n).abs() < 0.05 * q.weight_n, "buoyancy {} vs weight {}", q.buoyancy_n, q.weight_n);
        assert!((q.submerged_frac - 0.08 / (0.16 * BODY_H)).abs() < 0.05, "submerged {}", q.submerged_frac);
        assert_eq!(q.contact_area, 0.0, "floating body touches nothing solid");
    }

    #[test]
    fn pushed_under_body_is_pushed_back_up() {
        let cols = tank(4, 1.0, 1.0);
        let q = query_body(&cols, 4, 0.25, [0.5, 0.5], [0.4, 0.4], 1.2, 80.0);
        assert!(q.buoyancy_n > 1.5 * q.weight_n, "deeply immersed body must be strongly buoyant, got {}", q.buoyancy_n / q.weight_n);
        assert!(q.displaced[1].1 > 0.1, "the displaced volume must be water, got {:?}", q.displaced);
    }

    #[test]
    fn resting_body_reports_contact_not_buoyancy() {
        let mut cols = tank(4, 1.0, 0.0);
        let q = query_body(&cols, 4, 0.25, [0.5, 0.5], [0.4, 0.4], 1.0, 80.0);
        assert_eq!(q.buoyancy_n, 0.0);
        assert!(q.contact_area > 0.1, "resting body has footprint contact, got {}", q.contact_area);
        assert!(q.solid_overlap_vol < 1e-6, "resting exactly on top interpenetrates nothing");
        cols[5].rock = units(1.3);
        let q2 = query_body(&cols, 4, 0.25, [0.5, 0.5], [0.4, 0.4], 1.0, 80.0);
        assert!(q2.solid_overlap_vol > 0.0, "raised rock inside the span must register as overlap");
        assert!((q2.ground_normal[1] - 1.0).abs() < 0.05, "flat ground has an up normal, got {:?}", q2.ground_normal);
    }
}

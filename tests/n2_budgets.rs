//! N2 budget closure: in a coupled body+fluid run, the change
//! in TOTAL momentum (particles + bodies, via matter_totals)
//! must equal the metered external impulses: gravity on the
//! total mass, liquid-box wall clamping, and the pressure
//! projection's assignment impulse. Buoyancy and drag are
//! internal and must cancel out of the budget by construction.

use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::{Aabb, Backend, Edit, Handle, Vec3};

const DT: f64 = 1.0 / 120.0;
const G: f64 = 9.81;

#[test]
fn n2_momentum_budget_closes() {
    let mut v = VolumetricSparse::new(1.0);
    v.apply_edit(&Edit::AddMatter {
        region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)),
        material: Handle::new(4, 1),
        mass_kg: 8000.0,
        phase: None,
        temp_c: None,
    })
    .unwrap();
    v.apply_edit(&Edit::SpawnBody {
        pose: Vec3::new(1.0, 1.0, 1.4),
        size: Vec3::new(1.0, 1.0, 1.0),
        mass_kg: 500.0,
        mu: 0.6,
    })
    .unwrap();
    let t0 = v.matter_totals();
    let steps = 120;
    for _ in 0..steps {
        v.step(DT).unwrap();
    }
    let t1 = v.matter_totals();
    let dp = t1.momentum.z - t0.momentum.z;
    let grav = -t0.mass_kg * G * DT * steps as f64;
    let metered = grav + t1.boundary_impulse.z + t1.projection_impulse.z;
    let resid = dp - metered;
    // Measured 2026-12-26: |resid| < 8.3e-5 N.s against a
    // 83,385 N.s gravity impulse (relative < 1e-9) - the
    // metering captures every momentum-changing term in this
    // scenario. Gate set at 1e-6 relative, 1000x headroom.
    assert!(
        resid.abs() < 1e-6 * grav.abs(),
        "momentum budget residual {resid:.2} N.s vs gravity impulse {grav:.1} (dp {dp:.1}, boundary {:.1}, projection {:.1})",
        t1.boundary_impulse.z, t1.projection_impulse.z
    );
}

//! Global traction/contact certification (2026-12-26).
//!
//! Certifies the contact path that exists — the rigid-plane impulse
//! solve — at the level of summed tractions, not single-step
//! behavior:
//! 1. A body resting on the plane must be held up by contact
//!    impulses whose total over 5 s balances gravity
//!    (sum J_contact,z = m g T, since Delta p = 0 at rest), and it
//!    must actually stay at rest height with ~zero velocity.
//! 2. A dropped body must come to rest on the plane (zero
//!    restitution), not bounce, tunnel, or creep.
//! 3. Control: the same drop WITHOUT the plane falls — the gate
//!    can fail, so passing it means something.
//! Buoyancy traction totals are certified separately in
//! tests/red_f2_momentum.rs (impulse balance by differencing).

use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::{Advance, Edit, Event, Handle, Vec3, World, WorldConfig};

fn world(with_plane: bool) -> World<VolumetricSparse> {
    let mut w = World::new(VolumetricSparse::new(1.0), WorldConfig::default());
    if with_plane {
        w.backend_mut()
            .set_rigid_plane(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0))
            .unwrap();
    }
    w
}

#[test]
fn resting_body_contact_impulses_balance_gravity() {
    let mut w = world(true);
    let h = Handle::new(0, 1);
    w.stage(Edit::SpawnBody {
        pose: Vec3::new(1.0, 1.0, 0.5),
        size: Vec3::new(1.0, 1.0, 1.0),
        mass_kg: 100.0,
        mu: 0.6,
    });
    w.poll_events();
    let mut j_sum = 0.0;
    let steps = 600; // 5 s
    for _ in 0..steps {
        w.advance(Advance { requested: 1.0 / 120.0 });
        for e in w.poll_events() {
            if let Event::Contact { impulse, .. } = e {
                j_sum += impulse.z;
            }
        }
    }
    let expected = 100.0 * 9.81 * (steps as f64 / 120.0);
    assert!(
        (j_sum - expected).abs() < 0.03 * expected,
        "summed contact impulse {j_sum:.1} vs gravity total {expected:.1}"
    );
    let z = w.backend().body_pose(h).unwrap().z;
    let v = w.backend().body_vel(h).unwrap();
    assert!((z - 0.5).abs() < 0.02, "resting height drifted: z {z}");
    assert!(v.norm() < 0.02, "resting body must be still: v {v:?}");
}

#[test]
fn dropped_body_comes_to_rest_and_control_falls() {
    let drop = |with_plane: bool| -> (f64, f64) {
        let mut w = world(with_plane);
        let h = Handle::new(0, 1);
        w.stage(Edit::SpawnBody {
            pose: Vec3::new(1.0, 1.0, 2.0),
            size: Vec3::new(1.0, 1.0, 1.0),
            mass_kg: 100.0,
            mu: 0.6,
        });
        for _ in 0..600 {
            w.advance(Advance { requested: 1.0 / 120.0 });
        }
        (
            w.backend().body_pose(h).unwrap().z,
            w.backend().body_vel(h).unwrap().norm(),
        )
    };
    let (z, v) = drop(true);
    assert!(
        (z - 0.5).abs() < 0.05 && v < 0.05,
        "dropped body must rest on the plane: z {z}, |v| {v}"
    );
    let (z_free, _) = drop(false);
    assert!(z_free < -10.0, "control without plane must fall: z {z_free}");
}

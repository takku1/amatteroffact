//! F10 gate: a Source edit must distribute its inflow over the
//! region's cells (like AddMatter), not inject one particle at the
//! region center. Mass is conserved exactly either way — what this
//! pins is the spatial distribution.
use matterbaby::backends::volumetric::VolumetricSparse;
use matterbaby::{Aabb, Backend, Edit, Handle, Vec3};

#[test]
fn f10_source_distributes_over_region_cells() {
    let mut v = VolumetricSparse::new(1.0);
    v.set_gravity(Vec3::ZERO);
    v.apply_edit(&Edit::Source {
        region: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)),
        material: Handle::new(4, 1),
        rate_kg_s: 800.0,
    })
    .unwrap();
    v.step(1.0).unwrap();
    let ps = v.particles();
    assert_eq!(ps.len(), 8, "one particle per overlapped cell, got {}", ps.len());
    let total: f64 = ps.iter().map(|p| p.mass).sum();
    assert!((total - 800.0).abs() < 1e-9, "mass conserved: {total}");
    for p in ps {
        assert!((p.mass - 100.0).abs() < 1e-9, "uniform cells share equally: {}", p.mass);
        assert!(
            (p.pos.x - 0.5).abs() < 1e-9 || (p.pos.x - 1.5).abs() < 1e-9,
            "particle at a cell center, not the region center: {:?}",
            p.pos
        );
    }
}

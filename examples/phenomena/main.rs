use matterbaby::{backends::volumetric::VolumetricSparse, Aabb, Backend, Edit, Handle, Vec3};
use std::{
    fs,
    io::{BufWriter, Write},
};
const H: f64 = 0.125;
const DT: f64 = 0.005;
fn point([x, y, z]: [i32; 3]) -> Vec3 {
    Vec3::new(x as f64, y as f64, z as f64).scale(H)
}
fn region(a: [i32; 3], b: [i32; 3]) -> Aabb {
    Aabb::new(point(a), point(b))
}
fn run(name: &str, blocks: &[([i32; 3], [i32; 3])]) -> bool {
    let root = std::env::var("MATTERBABY_LAB_DIR").unwrap_or_else(|_| "runs/lab".into());
    let path = format!("{root}/{name}");
    fs::create_dir_all(&path).unwrap();
    fs::write(format!("{path}/schema.json"), r#"{"version":1,"bounds":[2,1.5,1.5],"cell":0.125,"dt":0.005,"volume":"mass_kg / 1000","pressure":"pre-advection cell","material":"earth_db index"}"#).unwrap();
    let mut v = VolumetricSparse::new(H);
    let tank = region([0; 3], [16, 12, 12]);
    v.set_liquid_box(tank).unwrap();
    v.set_gravity(Vec3::new(0., 0., -9.81));
    for &(a, b) in blocks {
        let cells: i32 = (0..3).map(|i| b[i] - a[i]).product();
        v.apply_edit(&Edit::AddMatter {
            region: region(a, b),
            material: Handle::new(4, 1),
            mass_kg: 1000. * H.powi(3) * cells as f64,
            phase: Some(1.),
            temp_c: Some(20.),
        })
        .unwrap();
    }
    fs::write(format!("{path}/initial.bin"), v.snapshot_blob()).unwrap();
    let file = |s: &str| BufWriter::new(fs::File::create(format!("{path}/{s}.csv")).unwrap());
    let mut series = file("series");
    let mut tracks = file("particles");
    writeln!(series,"step,time_s,mass_error_kg,kinetic_j,potential_j,peak_m_s,com_x_m,com_y_m,com_z_m,occupied_m3,div_s_inv,residual_s_inv2,outside,converged").unwrap();
    writeln!(tracks, "step,id,x,y,z,vx,vy,vz,mass_kg,material,liquid,temp_c,density,pressure,deformation,volume_m3").unwrap();
    let m = v.raw_inventory_kg();
    let mut ok = true;
    for step in 0..=300 {
        if name == "whirlpool" && (1..=120).contains(&step) {
            for x in 0..4 {
                for y in 0..4 {
                    v.apply_edit(&Edit::ForceField {
                        region: region([4 * x, 3 * y, 0], [4 * x + 4, 3 * y + 3, 12]),
                        accel: Vec3::new((3 - 2 * y) as f64 * 1.5, (2 * x - 3) as f64 * 2., 0.),
                    })
                    .unwrap();
                }
            }
        }
        let before: Vec<_> = v.particles().iter().map(|p| p.pos).collect();
        let good = step == 0 || v.step(DT).unwrap();
        assert_eq!(
            before.len(),
            v.particles().len(),
            "Fixed population expected in these closed water tests"
        );
        let t = v.matter_totals();
        let mut com = Vec3::ZERO;
        let mut peak = 0_f64;
        let mut outside = 0;
        for p in v.particles() {
            com = com.add(p.pos.scale(p.mass / m));
            peak = peak.max(p.vel.norm());
            outside += usize::from(!tank.contains(p.pos) || !p.vel.is_finite());
        }
        let (d, r) = v.projection_errors();
        let err = t.mass_kg - m;
        ok &= good && outside == 0 && err.abs() < 1e-8 && (name != "control" || peak < 1e-8);
        writeln!(
            series,
            "{step},{},{err},{},{},{peak},{},{},{},{},{d},{r},{outside},{good}",
            step as f64 * DT,
            t.kinetic_j,
            t.gravitational_j,
            com.x,
            com.y,
            com.z,
            v.voxel_count() as f64 * H.powi(3)
        )
        .unwrap();
        if step % 3 == 0 || outside > 0 {
            for (i, p) in v.particles().iter().enumerate() {
                let (a, b) = (p.pos, p.vel);
                writeln!(
                    tracks,
                    "{step},{i},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                    a.x,
                    a.y,
                    a.z,
                    b.x,
                    b.y,
                    b.z,
                    p.mass,
                    p.mat,
                    p.liq,
                    p.temp_c,
                    v.point_query(a).map_or(f64::NAN, |cell| cell.density_kg_m3),
                    if step == 0 {
                        f64::NAN
                    } else {
                        v.pressure_at(before[i])
                    },
                    matterbaby::constitutive::det3(p.f),
                    water_volume(p.mass, p.mat, p.liq)
                )
                .unwrap();
            }
        }
        if outside > 0 {
            println!("{name}: stopped at {step}, {outside} invalid");
            break;
        }
    }
    println!("{name} checks={ok}");
    ok
}
fn water_volume(mass: f64, material: u32, liquid: f64) -> f64 {
    assert!(
        material == 4 && liquid == 1.,
        "Update the exporter for mixed or non-water matter"
    );
    mass / 1000.
}

fn main() {
    let pool = ([0, 0, 0], [16, 12, 2]);
    let cases: [(&str, &[([i32; 3], [i32; 3])]); 7] = [
        ("control", &[pool]),
        ("dam_breach", &[([0, 1, 0], [5, 9, 10])]),
        ("waterfall", &[pool, ([1, 3, 5], [4, 9, 11])]),
        (
            "flash_flood",
            &[([0, 0, 0], [7, 5, 8]), ([11, 8, 0], [16, 12, 7])],
        ),
        ("tidal_bore", &[pool, ([0, 0, 2], [4, 12, 7])]),
        ("whirlpool", &[([0, 0, 0], [16, 12, 4])]),
        ("raindrop_splash", &[pool, ([6, 4, 8], [10, 8, 12])]),
    ];
    let mut pass = true;
    for (name, blocks) in cases {
        pass &= run(name, blocks)
    }
    if !pass {
        std::process::exit(1)
    }
}

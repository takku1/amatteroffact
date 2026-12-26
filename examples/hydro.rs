use matterbaby::{backends::volumetric::VolumetricSparse, Aabb, Backend, Edit, Handle, Vec3};
use std::{fs, io::Write, process::Command};
fn git(args: &[&str]) -> String {
    let o = Command::new("git").args(args).output().unwrap();
    assert!(o.status.success());
    String::from_utf8(o.stdout).unwrap().trim().to_string()
}
fn main() {
    let commit = git(&["rev-parse", "HEAD"]);
    let dirty = !git(&[
        "status",
        "--porcelain",
        "--",
        "src",
        "examples/hydro.rs",
        "Cargo.toml",
    ])
    .is_empty();
    let mut passed = true;
    for (n, steps, axis) in [
        (2, 8000, 2),
        (4, 8000, 2),
        (4, 16000, 2),
        (4, 8000, 0),
        (4, 8000, 1),
    ] {
        let h = 1. / n as f64;
        let dt = 8. / steps as f64;
        let mut v = VolumetricSparse::new(h);
        let mut g = [0.; 3];
        g[axis] = -9.81;
        let mut high = [1.; 3];
        high[axis] = 2.;
        let vec = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]);
        v.set_gravity(vec(g));
        v.set_liquid_box(Aabb::new(Vec3::ZERO, vec(high))).unwrap();
        v.apply_edit(&Edit::AddMatter {
            region: Aabb::new(Vec3::ZERO, Vec3::new(1., 1., 1.)),
            material: Handle::new(4, 1),
            mass_kg: 1000.,
            phase: Some(1.),
            temp_c: Some(20.),
        })
        .unwrap();
        let path = format!("runs/hydro-{n}-{steps}-{axis}");
        fs::create_dir_all(&path).unwrap();
        fs::write(format!("{path}/initial-state.bin"), v.snapshot_blob()).unwrap();
        let db = matterbaby::materials::earth_db().version;
        fs::write(format!("{path}/manifest.json"),format!(r#"{{"commit":"{commit}","dirty":{dirty},"method":"MPM FLIP then MAC half-cell PIC CG","db":"{db}","h_m":{h},"dt_s":{dt},"duration_s":8,"steps":{steps},"gravity":{g:?},"box_max":{high:?},"initial":"unit cube at origin, 1000 kg water at rest, 20 C, slip walls and atmospheric free surface","limits":"max abs by series column excluding step, 1e-6 Pa, 1e-6 N/m3, 1e-8 m/s RMS and peak, 1e-8 /s divergence, 1e-7 /s^2 algebraic, 1e-8 kg/m3, 1e-10 m3, 1e-8 m, 1e-8 kg, 1e-6 kg m/s, 1e-6 J mechanical, 1e-6 J thermal"}}"#)).unwrap();
        let mut series = fs::File::create(format!("{path}/series.csv")).unwrap();
        writeln!(series,"step,pressure_error,force_density_error,rms_speed,peak_speed,divergence,residual,density_error,volume_error,drift,mass_error,momentum,mechanical_error,thermal_error").unwrap();
        let start = v.matter_totals();
        let initial: Vec<_> = v.particles().iter().map(|p| p.pos).collect();
        let mut peaks = [0.0_f64; 13];
        let mut stable = true;
        let now = std::time::Instant::now();
        let mut profile = fs::File::create(format!("{path}/pressure.csv")).unwrap();
        writeln!(profile, "depth_m,pressure_pa,reference_pa").unwrap();
        for step in 1..=steps {
            stable &= v.step(dt).unwrap();
            let mut m = [0.0_f64; 13];
            for (p, x) in v.particles().iter().zip(&initial) {
                let depth = 1. - [p.pos.x, p.pos.y, p.pos.z][axis];
                let pressure = v.pressure_at(p.pos);
                if step == steps {
                    writeln!(profile, "{depth},{pressure},{}", 9810. * depth).unwrap();
                }
                m[0] = m[0].max((pressure - 9810. * depth).abs());
                let mut force = 0.;
                for j in 0..3 {
                    let mut offset = [0.; 3];
                    offset[j] = h;
                    let adj = p.pos.add(vec(offset));
                    let grad = if v.point_query(adj).is_some() {
                        (v.pressure_at(adj) - pressure) / h
                    } else if j == axis {
                        -2. * pressure / h
                    } else {
                        (pressure - v.pressure_at(p.pos.sub(vec(offset)))) / h
                    };
                    force += (grad - 1000. * g[j]).powi(2);
                }
                m[1] = m[1].max(force.sqrt());
                m[2] += p.vel.dot(p.vel);
                m[3] = m[3].max(p.vel.norm());
                m[6] = m[6].max((v.point_query(p.pos).unwrap().density_kg_m3 - 1000.).abs());
                m[8] = m[8].max(p.pos.sub(*x).norm());
            }
            m[2] = (m[2] / initial.len() as f64).sqrt();
            (m[4], m[5]) = v.projection_errors();
            m[7] = (v.voxel_count() as f64 * h.powi(3) - 1.).abs();
            let t = v.matter_totals();
            m[9] = (t.mass_kg - 1000.).abs();
            m[10] = t.momentum.norm();
            m[11] = (t.kinetic_j + t.gravitational_j - start.gravitational_j).abs();
            m[12] = ((t.sensible_j - start.sensible_j) + (t.latent_j - start.latent_j)).abs();
            for (peak, value) in peaks.iter_mut().zip(m) {
                stable &= value.is_finite();
                *peak = peak.max(value);
            }
            if step == 1 || step % 100 == 0 {
                write!(series, "{step}").unwrap();
                for x in m {
                    write!(series, ",{x:e}").unwrap();
                }
                writeln!(series).unwrap();
            }
        }
        let ok = stable
            && peaks
                .iter()
                .zip([
                    1e-6, 1e-6, 1e-8, 1e-8, 1e-8, 1e-7, 1e-8, 1e-10, 1e-8, 1e-8, 1e-6, 1e-6, 1e-6,
                ])
                .all(|(x, y)| *x <= y);
        let verdict = if ok { "PASS" } else { "FAIL" };
        let seconds = now.elapsed().as_secs_f64();
        println!("{path} {verdict} {peaks:?} {seconds:.3}s");
        fs::write(
            format!("{path}/verdict.json"),
            format!(r#"{{"verdict":"{verdict}","peaks":{peaks:?},"elapsed_s":{seconds}}}"#),
        )
        .unwrap();
        passed &= ok;
    }
    assert!(passed);
}

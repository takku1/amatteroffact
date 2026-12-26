"""Prepare immutable frames for Blender and encode one MP4 per experiment."""

import argparse
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

import numpy as np
from recording import simulate, verify, digest
from report import report
from scipy.ndimage import gaussian_filter

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "target/lab_lib"))
from skimage.measure import marching_cubes

MODES = "matter points grid wireframe composition velocity pressure temperature density stress deformation contact errors".split()


def surface(points, volumes, dx, sigma):
    """Gaussian volume fraction. Fit the isovalue, never move particle centers."""
    low = np.floor((points.min(0) - 4 * sigma) / dx) * dx - dx
    grid = (points - low) / dx
    size = np.ceil(grid.max(0) + 4 * sigma / dx + 2).astype(int)
    if np.prod(size) > 32000000:
        raise ValueError("Dense volume exceeds 32M samples. Increase --dx.")
    field = np.zeros(size, np.float32)
    base = grid.astype(int)
    frac = grid - base
    for offset in np.ndindex(2, 2, 2):
        weights = np.prod(np.where(offset, frac, 1 - frac), axis=1)
        np.add.at(field, tuple((base + offset).T), weights * volumes / dx**3)
    gaussian_filter(field, sigma / dx, output=field, mode="constant")
    target = volumes.sum()
    count = max(1, round(target / dx**3))
    if count >= field.size:
        raise ValueError("Particle volumes exceed field domain")
    level = float(np.partition(field.ravel(), -count)[-count])
    if not 0 < level < field.max():
        raise ValueError("Unresolved surface. Check --dx and particle volumes.")
    lower, upper = 0.0, float(field.max())
    best = None
    for _ in range(7):
        verts, faces, _, _ = marching_cubes(
            field, level, spacing=(dx,) * 3, allow_degenerate=False
        )
        verts = verts.astype(float) + low
        a, b, c = verts[faces].transpose(1, 0, 2)
        volume = np.einsum("ij,ij->", a, np.cross(b, c)) / 6
        err = abs(abs(volume) - target)
        if best is None or err < best[0]:
            best = (
                err,
                verts,
                faces if volume > 0 else faces[:, ::-1],
                level,
                abs(volume),
            )
        if err < target * 0.001:
            break
        if abs(volume) > target:
            lower = level
        else:
            upper = level
        # Estimate slope from the density histogram around this isovalue.
        slope = np.count_nonzero(abs(field - level) < 0.045) * dx**3 / 0.09
        candidate = level + (abs(volume) - target) / max(slope, 1e-10)
        level = candidate if lower < candidate < upper else (lower + upper) / 2
    return best[1:]


def annotate(job, opt):
    import cv2

    folder = Path(job["folder"])
    for j, step, t, outside in job["frames"]:
        path = folder / f"{j}.png"
        im = cv2.imread(str(path))
        s = opt.width / 1280

        def label(x, y, msg, color=(240, 240, 240)):
            origin = (round(x * s), round(y * s))
            for col, stroke in [((26, 24, 20), 3), (color, 1)]:
                cv2.putText(
                    im,
                    msg,
                    origin,
                    cv2.FONT_HERSHEY_SIMPLEX,
                    0.55 * s,
                    col,
                    max(1, round(stroke * s)),
                    cv2.LINE_AA,
                )

        label(
            28, 40, job["case"].replace("_", " ").upper() + "   /   " + opt.mode.upper()
        )
        label(976, 40, f"STEP {step:03d}     {t:.3f} s")
        if outside:
            label(28, 76, f"{outside} OUTSIDE DOMAIN", (80, 100, 255))
        if job["limits"]:
            lo, hi = job["limits"]
            units = dict(
                pressure="Pa",
                density="kg/m3",
                temperature="C",
                velocity="m/s",
                deformation="det F",
                stress="Pa",
                contact="N",
                errors="outside",
            )
            label(
                28,
                opt.height / s - 25,
                f"Blue {lo:.4g}   /   Yellow {hi:.4g}   {units[opt.mode]}    Grey = unavailable",
            )
        cv2.imwrite(str(path), im, [cv2.IMWRITE_PNG_COMPRESSION, 2])


def prepare(case, opt, folder):
    data = np.genfromtxt(case / "particles.csv", delimiter=",", names=True, ndmin=1)
    info = np.genfromtxt(case / "series.csv", delimiter=",", names=True, ndmin=1)
    times = dict(zip(info["step"], info["time_s"]))
    steps = np.unique(data["step"])
    ts = np.array([times[k] for k in steps])
    if opt.step is not None:
        if opt.step not in steps:
            raise ValueError(f"Step {opt.step} not recorded in {case}")
        indices = [np.searchsorted(steps, opt.step)]
    else:
        sample = np.arange(ts[0], ts[-1], opt.speed / opt.fps)
        indices = [np.argmin(abs(ts - t)) for t in sample] + [len(ts) - 1]
    frames = list(dict.fromkeys(indices))
    if np.any(np.diff(ts) <= 0):
        raise ValueError("Expected strictly increasing sample times")
    fields = dict(temperature="temp_c", stress="stress_pa", contact="contact_n")
    key = fields.get(opt.mode, opt.mode)
    values = None
    if opt.mode == "velocity":
        values = np.linalg.norm(
            np.stack([data[k] for k in ("vx", "vy", "vz")], 1), axis=1
        )
    elif opt.mode == "errors":
        values = np.any(
            (np.stack([data[k] for k in "xyz"], 1) < 0)
            | (np.stack([data[k] for k in "xyz"], 1) > opt.bounds),
            1,
        ).astype(float)
    elif opt.mode not in ("matter", "wireframe", "grid", "points", "composition"):
        if key not in data.dtype.names or not np.isfinite(data[key]).any():
            raise ValueError(
                f"{case.name}: no recorded {key}. Cannot display {opt.mode}."
            )
        values = data[key]
    limits = (
        None if values is None else [float(np.nanmin(values)), float(np.nanmax(values))]
    )
    index = []
    with (folder / "geometry.csv").open("w", newline="") as out:
        log = csv.writer(out)
        log.writerow(
            [
                "step",
                "material",
                "particles",
                "target_m3",
                "mesh_m3",
                "isovalue",
                "relative_error",
            ]
        )
        for j in frames:
            mask = data["step"] == steps[j]
            rows = data[mask]
            p = np.stack([rows[k] for k in "xyz"], 1)
            if not np.isfinite(p).all():
                raise ValueError(f"Nonfinite coordinates at step {steps[j]}")
            outside = np.any((p < 0) | (p > opt.bounds), 1)
            mat = rows["material"].astype(int)
            if not np.isin(mat, range(10)).all():
                raise ValueError(
                    "Unmapped material index. Review material mapping first."
                )
            mat[mat >= 6] = 6
            mat[(mat == 4) & (rows["liquid"] == 0)] = -1
            payload = dict(points=p, material=mat, outside=outside)
            if values is not None:
                payload["values"] = values[mask]
            if opt.mode in ("matter", "wireframe"):
                for m in np.unique(mat):
                    vol = rows["volume_m3"][mat == m]
                    if not np.all(np.isfinite(vol) & (vol > 0)):
                        raise ValueError("Expected positive physical volume per point")
                    v, f, level, actual = surface(p[mat == m], vol, opt.dx, opt.sigma)
                    payload[f"v{m}"], payload[f"f{m}"] = v, f
                    log.writerow(
                        [
                            int(steps[j]),
                            m,
                            len(vol),
                            vol.sum(),
                            actual,
                            level,
                            actual / vol.sum() - 1,
                        ]
                    )
            np.savez(folder / f"{j}.npz", **payload)
            index.append([int(j), int(steps[j]), float(ts[j]), int(outside.sum())])
    return dict(
        folder=str(folder),
        case=case.name,
        frames=index,
        limits=limits,
        sequence=list(map(int, indices)),
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", default="runs/lab")
    parser.add_argument("--case", nargs="+")
    parser.add_argument("--simulate", action="store_true")
    parser.add_argument("--mode", choices=MODES, default="matter")
    parser.add_argument("--step", type=int)
    parser.add_argument("--bounds", type=float, nargs=3, default=[2, 1.5, 1.5])
    parser.add_argument(
        "--camera",
        type=float,
        nargs=3,
        default=[28, 24, 5.8],
        metavar=("AZ", "EL", "DIST"),
    )
    parser.add_argument("--clip", type=float, nargs=2, default=[0.01, 100])
    for name, default in dict(
        width=1920,
        height=1080,
        samples=48,
        fps=24,
        speed=0.2,
        cell=0.125,
        dx=0.025,
        sigma=0.065,
    ).items():
        parser.add_argument("--" + name, type=type(default), default=default)
    parser.add_argument("--cpu", action="store_true")
    parser.add_argument(
        "--blender",
        default=shutil.which("blender")
        or r"C:\Program Files\Blender Foundation\Blender 5.3\blender.exe",
    )
    opt = parser.parse_args()
    if (
        min(
            opt.width,
            opt.height,
            opt.samples,
            opt.speed,
            opt.fps,
            opt.dx,
            opt.sigma,
            opt.cell,
            *opt.bounds,
            *opt.clip,
            opt.camera[2],
        )
        <= 0
        or opt.clip[0] >= opt.clip[1]
        or opt.width % 2
        or opt.height % 2
    ):
        parser.error(
            "Check dimensions (positive, even), positive settings and near/far order"
        )
    os.chdir(ROOT)
    root = Path(opt.root).resolve()
    if opt.simulate:
        simulate(root)
    cases = (
        [root / k for k in opt.case]
        if opt.case
        else sorted(p.parent for p in root.glob("*/particles.csv"))
    )
    if not cases:
        parser.error("No experiments. Run with --simulate.")
    for case in cases:
        verify(root, case)
        if (case / "schema.json").exists():
            schema = json.loads((case / "schema.json").read_text())
            if schema["bounds"] != opt.bounds or schema["cell"] != opt.cell:
                parser.error(
                    "Match --bounds and --cell to schema.json before rendering."
                )
        folder = case / (opt.mode if opt.step is None else f"{opt.mode}-{opt.step}")
        folder.mkdir(exist_ok=True)
        print(case.name, flush=True)
        job = prepare(case, opt, folder)
        job["sha256"] = {
            f.name: digest(f)
            for f in [
                case / "particles.csv",
                case / "series.csv",
                HERE / "render.py",
                HERE / "cycles_lab.py",
            ]
        }
        config = folder / "job.json"
        config.write_text(json.dumps(dict(**vars(opt), job=job), indent=2))
        with (folder / "blender.log").open("w") as log:
            subprocess.run(
                [
                    opt.blender,
                    "-b",
                    "--factory-startup",
                    "--python-exit-code",
                    "2",
                    "-P",
                    str(HERE / "cycles_lab.py"),
                    "--",
                    str(config),
                ],
                stdout=log,
                stderr=subprocess.STDOUT,
                check=True,
                cwd=folder,
            )
        verify(root, case)
        annotate(job, opt)
        if opt.step is not None:
            continue
        # Repeat recorded images for slow motion. No synthesized states.
        with subprocess.Popen(
            [
                "ffmpeg",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "image2pipe",
                "-framerate",
                str(opt.fps),
                "-vcodec",
                "png",
                "-i",
                "-",
                "-c:v",
                "libx264",
                "-crf",
                "16",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
                str(case / f"{case.name}-{opt.mode}.mp4"),
            ],
            stdin=subprocess.PIPE,
        ) as enc:
            for j in job["sequence"]:
                enc.stdin.write((folder / f"{j}.png").read_bytes())
        if enc.returncode:
            raise RuntimeError("FFmpeg failed")

    report(root)
    if opt.simulate:
        sys.exit(json.loads((root / "manifest.json").read_text())["exit_code"])


if __name__ == "__main__":
    main()

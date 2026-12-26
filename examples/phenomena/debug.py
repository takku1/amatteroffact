"""Render only recorded Matterbaby states. Run from the repository root."""

from pathlib import Path
import csv
import subprocess
import cv2 as cv
import numpy as np

root = Path("runs/phenomena")
bounds = np.array([2.0, 1.5, 1.5])
white, cyan, muted, red = (
    (245, 246, 240),
    (222, 218, 69),
    (175, 155, 132),
    (91, 98, 255),
)
titles = dict(
    dam_breach="Dam breach",
    waterfall="Waterfall pulse",
    flash_flood="Opposing flood fronts",
    tidal_bore="Tidal bore",
    whirlpool="Forced whirlpool",
    raindrop_splash="Drop impact",
    control="Still water",
)


def draw(xyz, speed, angle, title, number, row, faces):
    img = np.full((720, 1280, 3), (30, 20, 13), np.uint8)

    def label(x, y, s, color=white, size=0.6):
        cv.putText(
            img,
            s,
            (x, y),
            cv.FONT_HERSHEY_SIMPLEX,
            size,
            color,
            1 if size < 0.9 else 2,
            cv.LINE_AA,
        )

    c, s = np.cos(angle), np.sin(angle)
    basis = np.array(
        [
            [c, s, 0],
            [0.5 * s, -0.5 * c, -np.sqrt(0.75)],
            [-np.sqrt(0.75) * s, np.sqrt(0.75) * c, -0.5],
        ]
    )

    def project(p):
        a = (np.asarray(p) - [1, 0.75, 0.66]) @ basis.T
        depth = a[..., 2] + 5.0
        return np.rint(a[..., :2] * 1300 / depth[..., None] + [440, 353]).astype(
            int
        ), depth

    def line(a, b, color=(73, 56, 41)):
        p, _ = project([a, b])
        cv.line(img, p[0], p[1], color, 1, cv.LINE_AA)

    for x in np.arange(0, 2.01, 0.125):
        line([x, 0, 0], [x, 1.5, 0])
    for y in np.arange(0, 1.51, 0.125):
        line([0, y, 0], [2, y, 0])
    for x in [0, 2]:
        for y in [0, 1.5]:
            line([x, y, 0], [x, y, 1.5])
        line([x, 0, 1.5], [x, 1.5, 1.5])
    for y in [0, 1.5]:
        line([0, y, 1.5], [2, y, 1.5])
    for i, axis in enumerate("XYZ"):
        end = np.eye(3)[i] * bounds
        line([0, 0, 0], end, muted)
        label(*project(end * 1.06)[0], axis, cyan, 0.48)
    pix, z = project(xyz)
    bad = np.any((xyz < 0) | (xyz > bounds), axis=1)
    colors = (
        (
            (1 - speed[:, None]) * np.array([182, 98, 25])
            + speed[:, None] * np.array([195, 250, 116])
        )
        .astype(int)
        .tolist()
    )
    for i in z.argsort()[::-1]:
        x, y = pix[i]
        r = round(68 / z[i])
        col = colors[i]
        cv.circle(img, (x, y), r, tuple(v // 2 for v in col), -1, cv.LINE_AA)
        cv.circle(img, (x - 1, y - 2), r - 2, col, -1, cv.LINE_AA)
        cv.circle(img, (x - r // 3, y - r // 3), r // 5, white, -1, cv.LINE_AA)
    for p in pix[bad]:
        cv.circle(img, p, 19, red, 2, cv.LINE_AA)
    label(
        42,
        46,
        "MATTERBABY    /    VOLUMETRIC LIQUIDS                                    %02d   /   07"
        % number,
        cyan,
        0.53,
    )
    cv.rectangle(img, (874, 0), (1280, 720), (40, 28, 19), -1)
    label(904, 86, title, white, 0.86)
    label(904, 132, "%.3f s    /    STEP %03d" % (row[1], row[0]), cyan)
    for j, (key, val) in enumerate(
        [
            ("PARTICLES", str(len(xyz))),
            ("PEAK SPEED", "%.3f m/s" % row[5]),
            ("MASS DRIFT", "%.2e kg" % row[2]),
            ("KINETIC", "%.1f J" % row[3]),
            ("DIVERGENCE", "%.2e /s" % row[10]),
            ("OUTSIDE", str(int(row[12]))),
        ]
    ):
        label(904, 220 + j * 49, key, muted, 0.48)
        label(1060, 220 + j * 49, val)
    label(
        904,
        552,
        "WALL EXIT   " + faces if row[12] else "CONTAINED",
        red if row[12] else cyan,
        0.72,
    )
    label(904, 620, "SPEED    /    0 - 3+ m/s", muted, 0.48)
    for k in range(300):
        cv.line(
            img,
            (904 + k, 642),
            (904 + k, 649),
            (182 + k * 13 // 300, 98 + k * 152 // 300, 25 + k * 91 // 300),
        )
    return img


with (root / "summary.csv").open("w", newline="") as out:
    report = csv.writer(out)
    report.writerow(
        "case,end_s,outside,faces,peak_m_s,max_abs_mass_error_kg,max_div,max_residual,unconverged_steps".split(
            ","
        )
    )
    cmd = "ffmpeg -loglevel error -y -f rawvideo -pix_fmt bgr24 -s 1280x720 -r 24 -i - -c:v libx264 -crf 17 -pix_fmt yuv420p -movflags +faststart".split()
    with subprocess.Popen(
        cmd + [str(root / "review.mp4")], stdin=subprocess.PIPE
    ) as enc:
        for n, (name, title) in enumerate(titles.items(), 1):
            folder = root / name
            data = np.loadtxt(folder / "particles.csv", delimiter=",", skiprows=1)
            rows = np.loadtxt(
                folder / "series.csv", delimiter=",", skiprows=1, usecols=range(13)
            )
            fails = (folder / "series.csv").read_text().count(",false")
            steps = np.unique(data[:, 0]).astype(int)
            assert steps[-1] == rows[-1, 0]
            last = data[data[:, 0] == steps[-1], 2:5]
            faces = " ".join(
                axis + sign
                for axis, col, b in zip("XYZ", last.T, bounds)
                for sign, test in [("-", col < 0), ("+", col > b)]
                if test.any()
            )
            report.writerow(
                [
                    name,
                    rows[-1, 1],
                    int(rows[-1, 12]),
                    faces,
                    rows[:, 5].max(),
                    abs(rows[:, 2]).max(),
                    rows[:, 10].max(),
                    rows[:, 11].max(),
                    fails,
                ]
            )
            for frame, step in enumerate(
                np.rint(np.linspace(0, len(steps) - 1, 96)).astype(int)
            ):
                k = steps[step]
                ps = data[data[:, 0] == k]
                img = draw(
                    ps[:, 2:5],
                    np.minimum(1, np.linalg.norm(ps[:, 5:], axis=1) / 3),
                    0.24 + 0.63 * frame / 95,
                    title,
                    n,
                    rows[k],
                    faces,
                )
                enc.stdin.write(img.tobytes())
            cv.imwrite(str(folder / "end.jpg"), img)
            for _ in range(24):
                enc.stdin.write(img.tobytes())
    assert enc.returncode == 0

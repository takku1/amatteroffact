"""Build a portable, local review page from finished lab recordings."""

import csv
from html import escape
from pathlib import Path
import sys

import numpy as np


def report(root):
    cards = []
    with (root / "summary.csv").open("w", newline="") as out:
        writer = csv.writer(out)
        writer.writerow(
            "case,end_s,outside,peak_speed_m_s,peak_abs_mass_error_kg,peak_div_s_inv,unconverged_steps,max_abs_surface_volume_error_pct".split(
                ","
            )
        )
        for path in sorted(root.glob("*/series.csv")):
            case = path.parent
            series = np.genfromtxt(
                path, delimiter=",", names=True, dtype=None, encoding="utf8", ndmin=1
            )
            last = series[-1]
            geometry = case / "matter/geometry.csv"
            if geometry.exists():
                errors = np.genfromtxt(geometry, delimiter=",", names=True, ndmin=1)[
                    "relative_error"
                ]
                error = float(np.max(abs(errors)) * 100)
            else:
                error = None
            failed = np.count_nonzero(
                np.char.lower(series["converged"].astype(str)) == "false"
            )
            peak = series["peak_m_s"].max()
            outside = int(last["outside"])
            writer.writerow(
                [
                    case.name,
                    last["time_s"],
                    outside,
                    peak,
                    abs(series["mass_error_kg"]).max(),
                    abs(series["div_s_inv"]).max(),
                    failed,
                    error,
                ]
            )
            videos = sorted(
                case.glob("*.mp4"), key=lambda p: ("matter" not in p.name, p.name)
            )
            if not videos:
                continue
            name = escape(case.name)
            opts = "".join(
                f'<option value="{escape(v.name)}">{escape(v.stem[len(case.name) + 1 :])}</option>'
                for v in videos
            )
            label = f"{outside} outside" if outside else "Contained"
            color = "warn" if outside else "ok"
            links = "".join(
                f'<a href="{name}/{key}.csv">{key.split("/")[-1]}</a>'
                for key in ["series", "particles", "matter/geometry"]
                if (case / f"{key}.csv").exists()
            )
            cards.append(f"""<article>
<h2>{name.replace("_", " ").title()} <span class="{color}">{label}</span></h2>
<video controls muted playsinline preload="metadata" src="{name}/{escape(videos[0].name)}"></video>
<div><select aria-label="Video mode" onchange="switchMode(this)">{opts}</select>
{last["time_s"]:.3f} s recorded &nbsp; / &nbsp; {peak:.3g} m/s peak</div>
<footer>{links}</footer></article>""")
    stills = sorted(root.glob("dam_breach/*-64/*.png"))
    compare = ""
    if stills:
        choices = "".join(
            f'<option value="{p.relative_to(root).as_posix()}">{p.parent.name[:-3]}</option>'
            for p in stills
        )
        compare = f"""<article><h2>Dam breach &nbsp; / &nbsp; step 64</h2>
<img src="{stills[0].relative_to(root).as_posix()}" alt="Diagnostic projection">
<div><select aria-label="Diagnostic field" onchange="this.closest('article').querySelector('img').src=this.value">{choices}</select>0.320 s &nbsp; / &nbsp; diagnostic still</div>
<footer>Red markers show escaped centers.</footer></article>"""
    html = (
        """<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>MatterBaby | Experiment review</title>
<style>
body{background:#10171d;color:#eaf0f4;font:16px system-ui;margin:4vw auto;width:min(92%,1320px)}
h1{font-weight:500;letter-spacing:-.04em;font-size:clamp(30px,4vw,56px);margin:.35em 0}
main{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,480px),1fr));gap:24px;margin-top:30px}
article{background:#1c2730;border-radius:12px;overflow:hidden}
video,img{width:100%;display:block;aspect-ratio:16/9;background:#202a35}
h2,div,footer{margin:16px 20px;font-size:16px;font-weight:500}
span{float:right;font-size:14px}.warn{color:#ffab88}.ok,a,b{color:#80dec7}
a{margin-right:20px;text-underline-offset:4px}
div,footer,p{color:#bccad5;font-size:14px}
select{color:inherit;background:#11191e;border:1px solid #44535f;padding:6px;margin-right:16px}
</style>
<body><b>MATTERBABY &nbsp; / &nbsp; LAB</b><h1>Experiment review</h1>
<p>Each clip ends at the first escaped center or the experiment time limit. Time labels show simulated seconds.</p>
<a href="summary.csv">Summary CSV</a><a href="manifest.json">Recording manifest</a>
<main>"""
        + "".join(cards)
        + compare
        + """</main>
<script>
function switchMode(select){
 const v=select.closest('article').querySelector('video');
 const t=v.currentTime; const url=new URL(select.value,v.src);
 v.onloadedmetadata=()=>{v.currentTime=Math.min(t,v.duration)};
 v.src=url.href;
}
</script></body></html>"""
    )
    if (root / "video-review.jpg").exists():
        note = """<p><strong>Water-only test suite.</strong> These seven experiments do not simulate rock, soil or terrain failure.</p>
<a href="video-review.jpg">Compare all 21 frames</a>
<a href="../../examples/phenomena/LAND_EVENTS.md">Land experiments and missing physics</a>"""
        html = html.replace("<main>", note + "<main>")
    (root / "index.html").write_text(html, encoding="utf8")


if __name__ == "__main__":
    report(Path(sys.argv[1] if len(sys.argv) > 1 else "runs/lab"))


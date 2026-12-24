"""Draws the experiments and builds the atlas.

    py tools/experiments/atlas.py [states] [atlas] [name,name...]

`states` holds what `matter experiments` wrote (default src/matter/target/experiments).
`atlas` is where pictures and pages go (default docs/current/experiments).
Nothing is simulated here: every pixel comes from the saved states. Needs numpy and Pillow.
"""
import html, json, math, shutil, sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
RUBBLE, SAND, MUD, LAVA, WATER, SNOW = range(6)
HOT, WARM, SILT, SALT, SOAK, BRINE, CEMENT, THAW, BOND = range(9)
NAMES = ["Rubble", "Sand", "Mud", "Lava", "Water", "Snow"]
INKS = np.array([[135, 120, 110], [222, 196, 135], [98, 70, 45], [255, 190, 20], [40, 105, 165], [245, 248, 255]], float)
ROCKS = np.array([[95, 92, 95], [112, 108, 98], [128, 108, 90], [150, 105, 85]], float)
SOAKED, CEMENTED, SILTY, ICE, COOL, THING = (np.array(c, float) for c in ([118, 92, 62], [250, 246, 240], [150, 120, 75], [196, 224, 238], [200, 40, 20], [215, 70, 60]))
SKY, INK, PAPER = (228, 234, 240), (30, 34, 40), (255, 255, 255)
VERDICTS = {"credible": "#2e7d4f", "partly": "#b07a12", "incorrect": "#b3372f", "inconclusive": "#66707c", "unsupported": "#7a4fa3"}


def font(size):
    return ImageFont.load_default(size)


def seconds(t):
    if t < 100: return f"{t:.3g} s"
    return f"{t / 60:.3g} min" if t < 5400 else f"{t / 3600:.3g} h"


class State:
    """One saved moment, as arrays [row, column]."""
    def __init__(self, path, rec, things):
        w, h = rec["size"]; n = w * h; a = np.fromfile(path, "<i4")
        col = a[:8 * n].reshape(h, w, 8); self.rock = col[..., 0] * 1e-6; self.h = col[..., 1:7] * 1e-6; self.kind = col[..., 7] & 3
        self.q = a[8 * n:17 * n].reshape(h, w, 9).astype(float); self.v = np.frombuffer(a[17 * n:].tobytes(), "<f4").reshape(h, w, 2, 6)
        self.top = self.rock + self.h.sum(-1); self.things = things; self.rec = rec
        loose = np.maximum(self.h[..., 0] + self.h[..., 1], 1e-6); water = np.maximum(self.h[..., WATER], 1e-6)
        self.loose = loose; self.wet = np.clip(self.q[..., SOAK] * 1e-6 / (0.4 * loose), 0, 1); self.cement = np.clip(self.q[..., CEMENT] * 1e-6 / (0.4 * loose), 0, 1)
        self.ice = np.clip(-self.q[..., WARM] * 1e-6 / (3.34 * water), 0, 1); self.silt = self.q[..., SILT] * 1e-6 / water
        self.lava_c = 1000 + self.q[..., HOT] * 100 / np.maximum(rec["rho"][LAVA] * 1200 * self.h[..., LAVA], 1e-3)

    def inks(self):
        """Colour of each layer in each column. What the matter is going through shows."""
        def mix(a, b, t): return a + (b - a) * np.clip(t, 0, 1)[..., None]
        out = [mix(mix(np.broadcast_to(INKS[k], self.top.shape + (3,)), SOAKED, 0.8 * self.wet), CEMENTED, 6 * self.cement) for k in (0, 1)]
        out += [np.broadcast_to(INKS[MUD], self.top.shape + (3,)), mix(np.broadcast_to(COOL, self.top.shape + (3,)), INKS[LAVA], (self.lava_c - 1000) / 150)]
        out += [mix(mix(np.broadcast_to(INKS[WATER], self.top.shape + (3,)), SILTY, 40 * self.silt), ICE, self.ice), np.broadcast_to(INKS[SNOW], self.top.shape + (3,))]
        return out

    def above(self):
        """Seen from above, lit from the upper left."""
        rgb = ROCKS[self.kind].copy(); inks = self.inks(); dx = self.rec["dx"]
        for k, full in enumerate((0.05, 0.03, 0.03, 0.02, 0.2, 0.05)):
            a = np.minimum(self.h[..., k] / full, 0.85 if k == WATER else 1)[..., None]; rgb += (inks[k] - rgb) * a
        z = np.pad(self.top, 1, mode="edge"); gx = (z[1:-1, 2:] - z[1:-1, :-2]) / (2 * dx); gy = (z[2:, 1:-1] - z[:-2, 1:-1]) / (2 * dx)
        light = np.clip((0.5 * gx + 0.5 * gy + 0.7) / np.sqrt(1 + gx ** 2 + gy ** 2) / 0.7, 0.35, 1.25); light[self.h[..., LAVA] > 0.02] = 1
        self.light = light
        return np.clip(rgb * light[..., None], 0, 255).astype(np.uint8)


def fit(rec, wide):
    """Pixels per column: whole when growing, a fraction when shrinking."""
    w = rec["size"][0]; return max(1, wide // w) if w <= wide else wide / w


def picture_above(s, wide):
    k = fit(s.rec, wide); w, h = s.rec["size"]; img = Image.fromarray(s.above()).resize((round(w * k), round(h * k)), Image.NEAREST if k >= 1 else Image.LANCZOS)
    d = ImageDraw.Draw(img); m = k / s.rec["dx"]
    for x, y, _, a, b, _ in s.things: d.rectangle([(x - a) * m, (y - b) * m, (x + a) * m, (y + b) * m], fill=tuple(THING.astype(int)), outline=(20, 20, 20))
    row = s.rec["row_m"] * m
    for x in (0, img.width - 13): d.line([x, row, x + 12, row], fill=(0, 0, 0), width=2)
    return img


def section_range(states):
    r = min(int(states[0].rec["row_m"] / states[0].rec["dx"]), states[0].rec["size"][1] - 1)
    lo = min(s.rock[r].min() for s in states); hi = max(s.top[r].max() for s in states)
    for s in states:
        for x, y, z, a, b, _ in s.things:
            if abs(y - s.rec["row_m"]) < b and abs(z) < 3 * abs(hi) + 5: hi = max(hi, min(z + a, hi + 0.5 * (hi - lo) + 1))
    return r, lo - 0.1 * (hi - lo) - 0.02, hi + 0.12 * (hi - lo) + 0.02


def picture_section(s, r, lo, hi, wide, tall):
    w = s.rec["size"][0]; z = (hi - (np.arange(tall) + 0.5) / tall * (hi - lo))[:, None]; inks = s.inks()
    rgb = np.broadcast_to(np.array(SKY, float), (tall, w, 3)).copy(); level = s.rock[r].copy()
    for k in range(6):
        up = level + s.h[r, :, k]; on = (z >= level) & (z < up); rgb[on] = np.broadcast_to(inks[k][r], (tall, w, 3))[on]; level = up
    on = np.broadcast_to(z < s.rock[r], (tall, w)); rgb[on] = np.broadcast_to(ROCKS[s.kind[r]] * 0.8, (tall, w, 3))[on]
    img = Image.fromarray(rgb.astype(np.uint8)).resize((wide, tall), Image.NEAREST if wide >= w else Image.LANCZOS); d = ImageDraw.Draw(img)
    m = wide / (w * s.rec["dx"]); up = tall / (hi - lo)
    for x, y, zz, a, b, _ in s.things:
        if abs(y - s.rec["row_m"]) < b + s.rec["dx"]:
            p = [(x - a) * m, (hi - zz - 2 * a) * up, (x + a) * m, (hi - zz) * up]
            if p[3] > 0 and p[1] < tall: d.rectangle(p, fill=tuple(THING.astype(int)), outline=(20, 20, 20))
    return img


def picture_oblique(s, lo, hi, wide):
    """Seen at an angle from the front. Upright faces show the layers inside, so slopes, banks and heaps read as shapes."""
    h, w = s.top.shape; step = max(1, w // 384); pick = (slice(None, None, step), slice(None, None, step))
    top, rock = s.top[pick], s.rock[pick]; layers = s.h[pick]; face = s.above()[pick]; inks = [i[pick] for i in s.inks()]; dx = s.rec["dx"] * step; H, W = top.shape
    lift = min(0.35 * H * dx / max(hi - lo, 1e-6), 3.0) if hi - lo < 0.35 * H * dx else 0.35 * H * dx / (hi - lo)
    k = 2 if W <= 256 else 1; depth, rise = 0.5 * k, k * lift * 0.87 / dx; tall = int(H * depth + (hi - lo) * rise) + 14 * k
    img = np.broadcast_to(np.array(SKY, np.uint8), (tall, W, 3)).copy(); rows = np.arange(tall)[:, None]

    def base(y): return (hi - lo) * rise + 6 * k + y * depth
    for y in range(H):
        ground = base(y); here = ground - (np.clip(top[y], lo, hi) - lo) * rise; near = here + depth + 1
        on = (rows >= here) & (rows < near); img[on] = np.broadcast_to(face[y], (tall, W, 3))[on]
        front = near; ends = np.full(W, base(H) if y == H - 1 else 0.0)
        if y < H - 1: ends = base(y + 1) - (np.clip(top[y + 1], lo, hi) - lo) * rise + 1
        if (ends > front).any():
            level = np.clip(rock[y], lo, hi); on = (rows >= front) & (rows < ends) & (rows >= ground - (level - lo) * rise); img[on] = np.broadcast_to((ROCKS[s.kind[pick][y]] * 0.7).astype(np.uint8), (tall, W, 3))[on]
            for j in range(6):
                up = level + layers[y, :, j]; on = (rows >= front) & (rows < ends) & (rows >= ground - (np.clip(up, lo, hi) - lo) * rise) & (rows < ground - (np.clip(level, lo, hi) - lo) * rise)
                img[on] = np.broadcast_to((inks[j][y] * 0.75).astype(np.uint8), (tall, W, 3))[on]; level = up
            if y < H - 1:  # a slope, not a face: keep the colour of the ground
                on = (rows >= front) & (rows < ends) & (top[y] - top[y + 1] < 1.2 * dx); img[on] = np.broadcast_to(face[y], (tall, W, 3))[on]
        for x, yy, z, a, b, _ in s.things:
            if y == min(int((yy + b) / dx), H - 1):
                x0, x1 = int((x - a) / dx), max(int((x + a) / dx), int((x - a) / dx) + 1); z0 = ground - (min(max(z, lo), hi) - lo) * rise; z1 = z0 - 2 * a * rise
                img[int(max(z1, 0)):int(max(z0, 0)), max(x0, 0):x1] = THING * 0.8; img[int(max(z1 - 2 * b / dx * depth, 0)):int(max(z1, 0)), max(x0, 0):x1] = THING
    out = Image.fromarray(img); return out.resize((wide, round(out.height * wide / out.width / (k if k > 1 else 1))), Image.LANCZOS)


# ---- diagnostics: the same scale in every experiment, except height change, whose range is printed ----

STOPS = {"heat": ["#0b1026", "#3b1f6b", "#8c2981", "#de4968", "#fe9f6d", "#fcfdbf"], "blue": ["#f4f8fb", "#bcd9ea", "#6fb0d6", "#2f7fb8", "#0b4a85", "#062a52"], "split": ["#8c4a0f", "#d8a05a", "#f6f3ee", "#6fa8cf", "#134f8a"], "green": ["#fbf7e9", "#d9d38f", "#93b45a", "#3f8a4d", "#0f5543"]}


def colour(t, name):
    c = np.array([[int(s[i:i + 2], 16) for i in (1, 3, 5)] for s in STOPS[name]], float); x = np.clip(t, 0, 1) * (len(c) - 1); i = np.minimum(x.astype(int), len(c) - 2); f = (x - i)[..., None]
    return c[i] * (1 - f) + c[i + 1] * f


def diagnostics(s, first, span):
    """[title, unit, values, valid, scale name, lowest, highest, logarithmic]"""
    rho = np.array(s.rec["rho"]); there = s.h > 1e-3; right = np.concatenate([there[:, 1:], there[:, -1:]], 1); below = np.concatenate([there[1:], there[-1:]], 0)
    speed = np.maximum(np.where(there | right, abs(s.v[:, :, 0]), 0), np.where(there | below, abs(s.v[:, :, 1]), 0)).max(-1)
    load = (s.h * rho).sum(-1) * s.rec["g"]; load = load + 0.4 * 1000 * s.wet * s.loose * (s.loose > 1e-3) * s.rec["g"]
    water_c = s.q[..., WARM] * 100 / np.maximum(s.h[..., WATER] * 1000 * 4186, 1e-3); water_c = np.where(water_c < 0, np.where(s.ice >= 1, (s.q[..., WARM] * 100 + s.h[..., WATER] * 3.34e8) / np.maximum(s.h[..., WATER] * 1000 * 2093, 1e-3), 0), water_c)
    hot = s.h[..., LAVA] > 1e-3; wet = s.h[..., WATER] > 1e-3
    # One scale for frost, water and lava: equal steps for -40 to 0, 0 to 100 and 1000 to 1150.
    t = np.where(hot, 0.67 + 0.33 * (s.lava_c - 1000) / 150, np.where(water_c < 0, 0.33 + water_c / 40 * 0.33, 0.34 + water_c / 100 * 0.32))
    grains = s.loose > 2e-3; bytes_ = s.q[..., BOND].astype(np.int64) & 0xFFFFFFFF; bond = np.zeros_like(s.top); held = np.zeros_like(there[..., 0])
    for k, b in ((RUBBLE, 0), (SAND, 1), (MUD, 2), (SNOW, 3)): bond = np.where(there[..., k], ((bytes_ >> (8 * b)) & 255) / 255, bond); held |= there[..., k]
    return [("Speed of the fastest layer", "m/s", speed, there.any(-1), "heat", 1e-3, 10, True), ("Weight on the rock", "Pa", load, there.any(-1), "heat", 100, 1e6, True), ("Depth of open water", "m", s.h[..., WATER], wet, "blue", 0.01, 10, True),
            ("Gaps full of water", "share", s.wet, grains, "blue", 0, 1, False), ("Temperature of water and lava", "C", t, hot | wet, "heat", -40, 1150, None), ("Bonds left in the top layer", "share", bond, held, "green", 0, 1, False),
            ("Sand carried by water", "share", s.silt, wet, "heat", 1e-5, 0.3, True), ("Height gained or lost", "m", s.top - first.top, np.ones_like(held), "split", -span, span, False)]


def picture_diagnostics(states, rec, wide=250):
    peak = max(range(1, len(states)), key=lambda i: motion(states[i])) if len(states) > 2 else 1; shown = sorted({peak, len(states) - 1})
    span = max(float(np.percentile(abs(s.top - states[0].top), 99.8)) for s in states); span = float(f"{max(span, 0.001):.1g}")
    cells = [(i, diagnostics(states[i], states[0], span)) for i in shown]; w, h = rec["size"]; tall = max(round(wide * h / w), 20); head, foot = 22, 34; block = head + tall + foot + 8
    out = Image.new("RGB", (4 * (wide + 14) + 6, sum(20 + 2 * block for _ in cells)), PAPER); d = ImageDraw.Draw(out); y0 = 0
    for i, maps in cells:
        d.text((8, y0 + 3), f"After {seconds(rec['times'][i])}" + (" (most motion of the pictured moments)" if i == peak else ""), INK, font(14)); y0 += 20
        for n, (title, unit, v, ok, name, lo, hi, log) in enumerate(maps):
            x, y = 8 + n % 4 * (wide + 14), y0 + n // 4 * block
            t = v if log is None else (np.log(np.maximum(v, 1e-12) / lo) / math.log(hi / lo) if log else (v - lo) / (hi - lo))
            rgb = colour(t, name); rgb[~ok] = (205, 208, 212); d.text((x, y + 3), f"{title}, {unit}", INK, font(12))
            out.paste(Image.fromarray(rgb.astype(np.uint8)).resize((wide, tall), Image.NEAREST if wide >= w else Image.LANCZOS), (x, y + head))
            out.paste(Image.fromarray(colour(np.tile(np.linspace(0, 1, wide), (9, 1)), name).astype(np.uint8)), (x, y + head + tall + 4))
            marks = [(0, "-40"), (0.33, "0"), (0.66, "100 | 1000"), (1, "1150")] if log is None else [(0, f"{lo:g}"), (0.5, f"{math.sqrt(lo * hi) if log else (lo + hi) / 2:.2g}"), (1, f"{hi:g}")]
            for a, text in marks: d.text((x + a * wide, y + head + tall + 15), text, INK, font(10), anchor="la" if a == 0 else "ra" if a == 1 else "ma")
        y0 += 2 * block
    return out


def motion(s):
    return float((0.5 * np.array(s.rec["rho"]) * s.h * (s.v ** 2).sum(2)).sum())


def picture_series(rec, rows):
    """Three lines over time: the experiment's own measure, motion energy and fastest speed."""
    wide, tall, left = 400, 150, 58; out = Image.new("RGB", (3 * (wide + 12), tall + 52), PAPER); d = ImageDraw.Draw(out)
    for n, (title, col, ink) in enumerate([(rec["probe"], 1, "#1f5f99"), ("motion energy, J", 2, "#b3372f"), ("fastest speed, m/s", 3, "#2e7d4f")]):
        x0, y0 = n * (wide + 12) + left, 26; w = wide - left - 8; t, v = rows[:, 0], rows[:, col]; lo, hi = float(np.nanmin(v)), float(np.nanmax(v))
        if n: lo = 0.0
        if hi - lo < 1e-9: hi = lo + 1
        d.text((x0 - left + 6, 5), title[0].upper() + title[1:], INK, font(13)); d.rectangle([x0, y0, x0 + w, y0 + tall], outline=(190, 196, 203))
        pts = [(x0 + a / t[-1] * w, y0 + tall - (b - lo) / (hi - lo) * tall) for a, b in zip(t, v)]; d.line(pts, fill=ink, width=2)
        for time in rec["times"]: d.line([x0 + time / t[-1] * w, y0 + tall, x0 + time / t[-1] * w, y0 + tall - 6], fill=(0, 0, 0))
        for a in (0, 0.5, 1): d.text((x0 - 4, y0 + tall * (1 - a)), f"{lo + a * (hi - lo):.3g}", INK, font(10), anchor="rm"); d.text((x0 + a * w, y0 + tall + 4), seconds(a * t[-1]), INK, font(10), anchor=["la", "ma", "ra"][int(a * 2)])
    return out


def picture_sheet(states, rec):
    """Above, at an angle and cut through, one column of pictures per moment, with sizes, times and a legend."""
    n = len(states); wide = 512 if n <= 4 else 400; w, h = rec["size"]; dx = rec["dx"]; row, lo, hi = section_range(states); all_lo = min(s.rock.min() for s in states); all_hi = max(s.top.max() for s in states)
    tops = [picture_above(s, wide) for s in states]; W, T = tops[0].size; views = [picture_oblique(s, all_lo, all_hi, W) for s in states]; V, C = views[0].height, 130
    head, bar, legend = 24, 22, 46; gap = 12; out = Image.new("RGB", (n * (W + gap) - gap + 46, head + T + 8 + V + bar + C + bar + legend), PAPER); d = ImageDraw.Draw(out)
    for i, s in enumerate(states):
        x = 46 + i * (W + gap); d.text((x, 4), "Start" if i == 0 else f"After {seconds(rec['times'][i])}", INK, font(15)); y = head
        out.paste(tops[i], (x, y)); y += T + 8; out.paste(views[i], (x, y)); y += V
        d.text((x, y + 4), f"Cut at the black ticks; heights x {((C / (hi - lo)) / (W / (w * dx))):.2g}", INK, font(12)); y += bar
        out.paste(picture_section(s, row, lo, hi, W, C), (x, y)); y += C
        for a in range(5): d.text((x + a * W / 4, y + 3), f"{a * w * dx / 4:.3g} m", INK, font(11), anchor=["la", "ma", "ma", "ma", "ra"][a])
    yc = head + T + 8 + V + bar
    for a in (0, 0.5, 1): d.text((42, yc + C * (1 - a)), f"{lo + a * (hi - lo):.3g} m", INK, font(10), anchor=["rs", "rm", "rt"][int(a * 2)])
    for a in (0, 0.5, 1): d.text((42, head + T * a), f"{h * dx * a:.3g} m", INK, font(10), anchor=["rt", "rm", "rs"][int(a * 2)])
    d.text((2, head + T + 12), "At an\nangle", INK, font(11)); x, y = 46, out.height - legend + 24
    keys = [(ROCKS[k], f"Rock {k + 1}") for k in sorted(set(np.unique(np.concatenate([s.kind.ravel() for s in states]))))] + [(INKS[k], NAMES[k]) for k in range(6) if any(s.h[..., k].max() > 1e-4 for s in states)]
    if any(((s.wet > 0.2) & (s.loose > 1e-3)).any() for s in states): keys.append((SOAKED, "Soaked grains"))
    if any(((s.cement > 0.01) & (s.loose > 1e-3)).any() for s in states): keys.append((CEMENTED, "Cemented grains"))
    if any(((s.silt > 2e-3) & (s.h[..., WATER] > 1e-3)).any() for s in states): keys.append((SILTY, "Silty water"))
    if any(((s.ice > 0.1) & (s.h[..., WATER] > 1e-3)).any() for s in states): keys.append((ICE, "Ice"))
    if any(s.things for s in states): keys.append((THING, "Solid thing"))
    for c, name in keys:
        d.rectangle([x, y, x + 14, y + 14], fill=tuple(int(v) for v in c), outline=(120, 126, 134)); d.text((x + 19, y), name, INK, font(12)); x += 34 + d.textlength(name, font(12))
    return out


STYLE = """:root{--ink:#1e2228;--soft:#5d6670;--line:#d9dee3;--back:#f6f7f8;--card:#fff;--link:#1f5f99}
@media(prefers-color-scheme:dark){:root{--ink:#e6e9ec;--soft:#a0a8b1;--line:#343b43;--back:#15181c;--card:#1e2328;--link:#7db7e8}}
*{box-sizing:border-box}body{margin:0;background:var(--back);color:var(--ink);font:16px/1.55 system-ui,sans-serif}main{max-width:1240px;margin:auto;padding:28px 16px 60px}
h1{font-size:30px;line-height:1.2;margin:0 0 8px}h2{font-size:21px;margin:36px 0 12px}h3{font-size:16px;line-height:1.3;margin:0}p{max-width:76ch;margin:8px 0}a{color:var(--link)}
img{max-width:100%;height:auto;display:block;background:#fff}.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(270px,1fr));gap:16px}
.card{background:var(--card);border:1px solid var(--line);border-radius:6px;overflow:hidden;color:inherit;text-decoration:none;display:flex;flex-direction:column}.card img{width:100%;height:170px;object-fit:cover}.card div{padding:10px 12px 14px}.card p{font-size:14px;color:var(--soft);margin:6px 0 0}
.card:hover,.card:focus-visible{border-color:var(--link)}.tag{display:inline-block;color:#fff;border-radius:3px;padding:1px 8px;font-size:13px;margin-bottom:6px}
.bar{display:flex;flex-wrap:wrap;gap:8px;margin:16px 0}.bar button{font:inherit;font-size:14px;padding:5px 12px;border:1px solid var(--line);border-radius:4px;background:var(--card);color:inherit;cursor:pointer}.bar button[aria-pressed=true]{border-color:var(--link);outline:1px solid var(--link)}
table{border-collapse:collapse;font-size:15px;width:100%}td,th{border-bottom:1px solid var(--line);padding:6px 10px 6px 0;text-align:left;vertical-align:top}th{color:var(--soft);font-weight:500}td.name{white-space:nowrap;color:var(--soft)}
.wide{overflow-x:auto}code,pre{font:13px/1.5 ui-monospace,Consolas,monospace}pre{white-space:pre-wrap;overflow-wrap:anywhere;background:var(--card);border:1px solid var(--line);padding:12px;border-radius:6px}nav{display:flex;justify-content:space-between;gap:16px;margin:0 0 18px;font-size:15px}figure{margin:14px 0 26px}figcaption{color:var(--soft);font-size:14px;margin-bottom:6px}"""


def page(title, body): return f'<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{html.escape(title)}</title><style>{STYLE}</style></head><body><main>{body}</main></body></html>\n'


def tag(v): return f'<span class="tag" style="background:{VERDICTS[v]}">{v.capitalize()}</span>'


def squeeze(img):
    """256 colours, with the legend counted heavily so that its colours come through unchanged."""
    strip = img.crop((0, img.height - 26, img.width, img.height)).resize((img.width, max(img.height // 2, 26)), Image.NEAREST)
    both = Image.new("RGB", (img.width, img.height + strip.height)); both.paste(img, (0, 0)); both.paste(strip, (0, img.height))
    return img.quantize(palette=both.quantize(256, dither=Image.Dither.NONE), dither=Image.Dither.NONE)


def draw(job):
    source, target = job; rec = json.loads((source / "record.json").read_text(encoding="utf-8")); target.mkdir(parents=True, exist_ok=True)
    states = [State(source / f"state-{i}.bin", rec, rec["things"][i]) for i in range(len(rec["times"]))]
    sheet = picture_sheet(states, rec); squeeze(sheet).save(target / "sheet.png", optimize=True)
    picture_diagnostics(states, rec).save(target / "diagnostics.png", optimize=True)
    rows = np.genfromtxt(source / "series.csv", delimiter=",", skip_header=1); picture_series(rec, rows).quantize(64).save(target / "series.png", optimize=True)
    # The thumbnail is the moment that differs most from the start, seen from above.
    best = max(range(1, len(states)), key=lambda i: float(np.abs(states[i].above().astype(int) - states[0].above()).mean())); thumb = picture_above(states[best], 540); thumb.thumbnail((540, 400)); thumb.convert("RGB").save(target / "thumb.jpg", quality=82)
    for f in ("record.json", "series.csv"): shutil.copyfile(source / f, target / f)
    return rec["name"]


def experiment_page(rec, a, before, after):
    e = html.escape; w, h = rec["size"]; dx = rec["dx"]; same = a.get("repeat")
    facts = [("Size", f"{w * dx:g} x {h * dx:g} m, {w} x {h} columns of {dx * 100:g} cm"), ("Time simulated", f"{seconds(rec['times'][-1])} in {rec['steps']:,} steps of {rec['dt'] * 1000:.3g} ms"), ("Gravity", f"{rec['g']:g} m/s2"),
             ("Mass and heat", f"Off by {rec['mass_off']} and {rec['heat_off']} units"), ("Anomalies", "; ".join(rec["anomalies"]) or "None"), ("Speed", f"{rec['ms_per_step']:.3f} ms per step, {rec['times_real']:.0f} times real time"),
             ("Fastest matter", f"{rec['fastest']:.3g} m/s (the engine clamps at {rec['speed_cap']:.3g})"), ("Memory", f"{rec['bytes'] / 1e6:.0f} MB set aside, room for everything; pages in use at the end: {rec['pages_used']}"),
             ("Tiles awake", f"{rec['awake'][-1]} of {w * h // 256} at the end"), ("State hash", rec["state_hash"] + (" (a second run gave the same)" if same else "")), ("GPU", rec["gpu"])]
    if "step_ms" in rec:
        t = rec["step_ms"]; facts += [("One step on the GPU", f"middle {t['median']} ms, 95% under {t['p95']}, 99% under {t['p99']}, worst {t['worst']}; {t['timed']} steps timed" if t["timed"] else "Not timed"), ("Commit", rec["revision"] + (" (with files changed since)" if rec["revision"].endswith("+") else "")), ("Shader", rec["shader_hash"]), ("Hash of everything", rec["whole_hash"] + ": columns, contents, speeds and things")]
    body = f'<nav><a href="../index.html">Atlas</a><span>{f"<a href=../{before}/index.html>Previous</a>" if before else ""} {f"<a href=../{after}/index.html>Next</a>" if after else ""}</span></nav>{tag(a["verdict"])}<h1>{e(rec["title"])}</h1><p>{e(rec["field"])}, experiment {e(rec["name"][:2])}</p>'
    body += f'<div class="wide"><table><tr><td class="name">Expected</td><td>{e(rec["expect"])}</td></tr><tr><td class="name">Observed</td><td>{e(rec["found"][0].upper() + rec["found"][1:])}.</td></tr><tr><td class="name">Assessment</td><td>{e(a["why"])}</td></tr></table></div>'
    body += '<figure><figcaption>From above, at an angle, and cut through</figcaption><a href="sheet.png"><img src="sheet.png" alt="Pictures of each moment"></a></figure><figure><figcaption>Over time. Ticks mark the pictures. <a href="series.csv">Numbers</a></figcaption><img src="series.png" alt="Time series"></figure>'
    body += '<figure><figcaption>Diagnostics. Scales are the same in every experiment, except height. Grey: does not apply. Weight on the rock is worked out from the depths; the engine keeps no stress.</figcaption><a href="diagnostics.png"><img src="diagnostics.png" alt="Diagnostic maps"></a></figure>'
    body += '<h2>Measurements</h2><div class="wide"><table>' + "".join(f'<tr><td class="name">{k}</td><td>{e(str(v))}</td></tr>' for k, v in facts) + f'</table></div><h2>Run it again</h2><p>In <code>src/matter</code>. There is no random seed: the ground is built from fixed formulas and the engine gives the same bits each time.</p><pre>{e(rec["command"])}\npy ../../tools/experiments/atlas.py target/experiments ../../docs/current/experiments {e(rec["name"])}</pre><details><summary>Material numbers and stages</summary><pre>{e(rec["params"])}</pre><pre>{e(json.dumps(rec["stages"]))}</pre></details>'
    return page(rec["title"], body)


def main():
    source = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "src/matter/target/experiments"; target = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "docs/current/experiments"; only = sys.argv[3].split(",") if len(sys.argv) > 3 else None
    jobs = [(d, target / d.name) for d in sorted(source.iterdir()) if (d / "record.json").exists() and (not only or any(o in d.name for o in only))]
    if only != ["pages"]:
        with ProcessPoolExecutor(8) as pool:
            for name in pool.map(draw, jobs): print("drew", name)
    notes = json.loads((Path(__file__).parent / "assessments.json").read_text(encoding="utf-8")); recs = [json.loads((d / "record.json").read_text(encoding="utf-8")) for d in sorted(target.iterdir()) if (d / "record.json").exists()]
    lost = {"verdict": "inconclusive", "why": "Not assessed yet."}; get = lambda r: notes["experiments"].get(r["name"][3:], lost)
    for i, r in enumerate(recs): (target / r["name"] / "index.html").write_text(experiment_page(r, get(r), recs[i - 1]["name"] if i else None, recs[i + 1]["name"] if i + 1 < len(recs) else None), encoding="utf-8")
    e = html.escape; count = {v: sum(get(r)["verdict"] == v for r in recs) for v in VERDICTS}; fields = list(dict.fromkeys(r["field"] for r in recs))
    body = f'<h1>Atlas of {len(recs)} experiments</h1>' + "".join(f"<p>{e(t)}</p>" for t in notes["intro"]) + '<h2>What we learned</h2><div class="wide"><table>' + "".join(f'<tr><td>{e(a)}</td><td>{" ".join(f"<a href={r["name"]}/index.html>{r["name"][:2]}</a>" for r in recs if r["name"][3:] in b)}</td></tr>' for a, b in notes["findings"]) + "</table></div>"
    body += '<div class="bar" role="group" aria-label="Show"><button aria-pressed="true" data-v="">All ' + str(len(recs)) + "</button>" + "".join(f'<button aria-pressed="false" data-v="{v}">{v.capitalize()} {c}</button>' for v, c in count.items() if c) + "</div>"
    for f in fields: body += f'<section><h2>{e(f)}</h2><div class="grid">' + "".join(f'<a class="card" data-v="{get(r)["verdict"]}" href="{r["name"]}/index.html"><img loading="lazy" src="{r["name"]}/thumb.jpg" alt=""><div>{tag(get(r)["verdict"])}<h3>{r["name"][:2]}. {e(r["title"])}</h3><p>{e(get(r)["why"])}</p></div></a>' for r in recs if r["field"] == f) + "</div></section>"
    body += """<script>const b=[...document.querySelectorAll('.bar button')];b.forEach(x=>x.onclick=()=>{b.forEach(y=>y.setAttribute('aria-pressed',y===x));document.querySelectorAll('.card').forEach(c=>c.hidden=x.dataset.v&&c.dataset.v!==x.dataset.v);document.querySelectorAll('.card').forEach(c=>c.style.display=c.hidden?'none':'');document.querySelectorAll('section').forEach(s=>s.hidden=![...s.querySelectorAll('.card')].some(c=>!c.hidden))})</script>"""
    (target / "index.html").write_text(page("Atlas of experiments", body), encoding="utf-8")
    link = lambda r: f'[{r["name"][:2]}]({r["name"]}/sheet.png)'
    md = ["# Atlas of experiments", ""] + [t + "\n" for t in notes["intro"]] + ["**Browse it with pictures:** open `index.html` in this folder.", "", "## What we learned", "", "| Finding | Experiments |", "|---|---|"] + [f'| {a} | {", ".join(link(r) for r in recs if r["name"][3:] in b)} |' for a, b in notes["findings"]]
    md += ["", "## Verdicts", "", "| Verdict | Experiments |", "|---|---|"] + [f"| {v.capitalize()} | {c} |" for v, c in count.items()]
    timed = [r for r in recs if r.get("step_ms", {}).get("timed")]
    if timed:
        at = lambda k: sorted(r["step_ms"][k] for r in timed); slow = sorted(timed, key=lambda r: -r["step_ms"]["worst"])[:5]
        md += ["", "## Time of a step", "", f"GPU time of single steps, up to 600 in each of {len(timed)} scenes, ms. Steps while the ground is shaken are not timed.", "", "| | Middle scene | Slowest scene |", "|---|---|---|"] + [f"| {name} | {at(k)[len(timed) // 2]:.3f} | {at(k)[-1]:.3f} |" for name, k in (("Median step", "median"), ("95% of steps under", "p95"), ("99% of steps under", "p99"), ("Worst step", "worst"))]
        md += ["", "Highest single steps: " + ", ".join(f'{r["name"][:2]} {r["title"]} ({r["step_ms"]["worst"]:.2f} ms)' for r in slow) + "."]
    for f in fields:
        md += ["", f"## {f}", "", "| | Experiment | Observed | Verdict | Why |", "|---|---|---|---|---|"] + [f'| [![]({r["name"]}/thumb.jpg)]({r["name"]}/sheet.png) | **{r["name"][:2]}. {r["title"]}** ([sheet]({r["name"]}/sheet.png), [diagnostics]({r["name"]}/diagnostics.png), [series]({r["name"]}/series.png)) | {r["found"]} | {get(r)["verdict"].capitalize()} | {get(r)["why"]} |' for r in recs if r["field"] == f]
    (target / "README.md").write_text("\n".join(md) + "\n", encoding="utf-8"); print(len(recs), "in the atlas;", count, "; not assessed:", [r["name"] for r in recs if r["name"][3:] not in notes["experiments"]])


if __name__ == "__main__": main()

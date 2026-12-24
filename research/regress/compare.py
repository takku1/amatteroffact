"""Compares two runs of the scenes by the size of what changed, not by the words.

    py -3 compare.py <folder before> <folder after>

A number may differ by 2% of itself or by the least that matters for its unit, whichever is more. The least that matters is
a tenth of a cell for lengths and what fills a cell that deep for volumes; the rest are written below. The curve measured over
time may stray by 2% of its own range on average. Scenes where a start moved by a few millionths of a metre already gives a
wide spread are listed with that spread, which was measured, and a number inside it says nothing either way.
"""
import json, os, re, sys

LEAST = {"m/s": 0.05, "mm": 1.0, "%": 1.0, "C": 1.0, "s": 0.1, "minutes": 0.1}
SPREAD = {"08-wave-on-beach": (3, 0.38, 2.1, "how far the second 4 t crate goes, m: 34 runs, each start moved by 0 to 64 um")}

def read(d):
    return {n: json.load(open(f"{d}/{n}/record.json", encoding="utf8")) for n in sorted(os.listdir(d)) if os.path.exists(f"{d}/{n}/record.json")}

def numbers(text):
    """Every number with the first unit that follows it."""
    out = []
    for m in re.finditer(r"-?\d+(?:\.\d+)?", text):
        unit = re.search(r"(?<![\w.])(m3|m2|m/s|mm|m|%|C|s|minutes)(?![\w/])", text[m.end():].replace("%", " % "))
        out.append((float(m[0]), unit[1] if unit else ""))
    return out

def curve(d, n):
    with open(f"{d}/{n}/series.csv", encoding="utf8") as f:
        return [float(l.rsplit(",", 4)[-4]) for l in f.read().split("\n")[1:] if l]

def least(unit, dx):
    return {"m": 0.1 * dx, "m3": 0.1 * dx ** 3 * 10, "m2": dx * dx}.get(unit, LEAST.get(unit, 0.0))

def main(before, after):
    a, b = read(before), read(after); both = [n for n in a if n in b]; bad = small = same = 0
    print(f"{len(both)} scenes in both; only before: {sorted(set(a) - set(b))}; only after: {sorted(set(b) - set(a))}")
    for n in both:
        x, y = a[n], b[n]; told = []
        if y["mass_off"] or y["heat_off"]: told.append("BOOKS OFF")
        if x["as_expected"] != y["as_expected"]: told.append("verdict changed")
        p, q = numbers(x["found"]), numbers(y["found"])
        if len(p) != len(q): told.append("other words")
        for i, ((u, unit), (v, _)) in enumerate(zip(p, q)):
            if abs(u - v) <= max(0.02 * abs(u), least(unit, x["dx"])) * 1.0001: continue
            wide = SPREAD.get(n); known = wide and wide[1] <= v <= wide[2]
            told.append(f"{u:g} -> {v:g} {unit}" + (f" (inside the known spread {wide[1]} to {wide[2]})" if known else ""))
        c, d = curve(before, n), curve(after, n)
        if c and len(c) == len(d):
            span = max(c) - min(c); off = sum(abs(i - j) for i, j in zip(c, d)) / len(c)
            if span > 0 and off > 0.02 * span: told.append(f"curve strays {100 * off / span:.1f}% of its range")
        if x["whole_hash"] == y["whole_hash"]: same += 1
        elif not told: small += 1
        if told: bad += 1; print(f"  {n}: " + "; ".join(told))
    print(f"same bits {same}, different but below what matters {small}, to be explained {bad}")
    return bad

if __name__ == "__main__":
    sys.exit(1 if main(*sys.argv[1:3]) else 0)

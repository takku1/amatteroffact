"""Layers in the order in which matter came to lie, repeats allowed. A slice of columns, slow motion without inertia.

A column is a list of [material, thickness in um], bottom to top. Nothing is ever sorted.
Rule: at the same height, matter moves from the higher pressure to the lower, if the difference beats its strength.
It enters the next column at the height at which it left: into its own kind if that lies there, else at the nearest seam.
"""
import sys, random
G, DX, DT = 9.81, 0.25, 0.02
#            density  friction  strength Pa  thickness of flow Pa s
STUFF = {"sand": (1600, 0.6, 0, 2000), "mud": (1800, 0.0, 200, 500), "lava": (2700, 0.0, 20, 1000), "water": (1000, 0.0, 0, 200)}


def seams(col, rock):
    z = [rock]
    for _, h in col: z.append(z[-1] + h)
    return z


def loads(col, law):
    """Weight above the foot of each layer, Pa; one more entry, 0, for the top."""
    w = [0.0]
    for m, h in reversed(col): w.append(w[-1] + law[m][0] * G * h * 1e-6)
    return w[::-1]


def pressure(col, z, w, law, at):
    if at >= z[-1]: return 0.0
    for i, (m, _) in enumerate(col):
        if at < z[i + 1]: return w[i + 1] + law[m][0] * G * (z[i + 1] - at) * 1e-6
    return 0.0


def put(col, z, m, h, at):
    """Adds h of m at a height. `z` are the seams before the step."""
    for i in range(len(col)):
        if z[i] <= at < z[i + 1] and col[i][0] == m: col[i][1] += h; return
    s = min(range(len(z)), key=lambda i: (abs(z[i] - at), i))
    for i in (s, s - 1):
        if 0 <= i < len(col) and col[i][0] == m: col[i][1] += h; return
    col.insert(s, [m, h]); z.insert(s, z[s])


def step(cols, rock, law):
    n = len(cols); Z = [seams(c, r) for c, r in zip(cols, rock)]; W = [loads(c, law) for c in cols]; moves = []
    for a in range(n):
        for b in (a - 1, a + 1):
            if not 0 <= b < n: continue
            for i, (m, h) in enumerate(cols[a]):
                low = max(Z[a][i], rock[b]); high = Z[a][i + 1]
                if high <= low: continue
                rho, mu, tough, eta = law[m]; at = (low + high) // 2; d = (high - low) * 1e-6
                push = pressure(cols[a], Z[a], W[a], law, at) - pressure(cols[b], Z[b], W[b], law, at)
                # Held at its foot and top by friction under the load on it, and by its own strength.
                hold = tough + mu * (W[a][i + 1] + rho * G * d)
                drive = push * d / DX - hold
                if drive <= 0: continue
                q = int(min(drive * d * d / (3 * eta) * DT / DX * 1e6, (high - low) / 6))
                if q > 0: moves.append((a, i, b, m, q, at))
    new = [[l[:] for l in c] for c in cols]
    for a, i, _, _, q, _ in moves: new[a][i][1] -= q
    for a, i, b, m, q, at in moves: put(new[b], Z[b], m, q, at)
    out = []
    for c in new:
        t = []
        for m, h in c:
            if h == 0: continue
            if t and t[-1][0] == m: t[-1][1] += h
            else: t.append([m, h])
        out.append(t)
    return out


def total(cols):
    t = {}
    for c in cols:
        for m, h in c: t[m] = t.get(m, 0) + h
    return t


def height_energy(cols, rock, law):
    e = 0.0
    for c, r in zip(cols, rock):
        z = r
        for m, h in c: e += law[m][0] * G * h * 1e-6 * (z + h / 2) * 1e-6; z += h
    return e


def run(name, cols, rock, steps, law=STUFF):
    mass, e0 = total(cols), height_energy(cols, rock, law); e = e0; rise = 0.0; most = 0
    for _ in range(steps):
        cols = step(cols, rock, law); f = height_energy(cols, rock, law); rise = max(rise, (f - e) / e0); e = f; most = max(most, max(map(len, cols)))
    off = sum(abs(mass[m] - total(cols).get(m, 0)) for m in mass)
    mid = cols[len(cols) // 2]; print(f"{name}: off by {off}, height energy {100 * (e / e0 - 1):+.2f}% (largest rise in a step {rise:.0e}), at most {most} layers")
    print("   middle, bottom to top:", ", ".join(f"{m} {h / 1e4:.1f} cm" for m, h in mid)); assert off == 0
    return cols


def main():
    n, cm = 41, 10000; flat = [0] * n; mid = lambda i, r: abs(i - n // 2) <= r
    run("mud thrown onto a lava pool", [[["lava", 50 * cm]] + ([["mud", 30 * cm]] if mid(i, 3) else []) for i in range(n)], flat, 1500)
    run("lava poured onto mud", [[["mud", 50 * cm]] + ([["lava", 60 * cm]] if mid(i, 3) else []) for i in range(n)], flat, 1500)
    run("sand, mud, sand, mud", [[["sand", 20 * cm], ["mud", 20 * cm], ["sand", 20 * cm], ["mud", 40 * cm if mid(i, 5) else 10 * cm]] for i in range(n)], flat, 1500)
    run("strong mud holds lava up", [[["mud", 50 * cm]] + ([["lava", 60 * cm]] if mid(i, 3) else []) for i in range(n)], flat, 1500, {**STUFF, "mud": (1800, 0.0, 20000, 500)})
    # Names are only names: other names, or the same names in another order, give the same numbers. A mirror image stays one.
    random.seed(1); start = [[[random.choice(list(STUFF)), random.randrange(5, 40) * cm] for _ in range(4)] for _ in range(n)]; rock = [random.randrange(0, 30) * cm for _ in range(n)]
    start = [[l for j, l in enumerate(c) if j == 0 or c[j - 1][0] != l[0]] for c in start]
    names = list(STUFF); other = dict(zip(names, ["d", "b", "c", "a"])); law2 = {other[m]: STUFF[m] for m in reversed(names)}
    a, b, c = start, [[[other[m], h] for m, h in col] for col in start], start[::-1]; rock3 = rock[::-1]
    for _ in range(400): a, b, c = step(a, rock, STUFF), step(b, rock, law2), step(c, rock3, STUFF)
    same = [[[other[m], h] for m, h in col] for col in a] == b; print("random heap, 400 steps: renamed gives the same units:", same, "| mirrored gives the same units:", a == c[::-1], "| at most", max(map(len, a)), "layers")
    assert same


main()

"""Ground as a volume in motion: elastic give, lasting strain, weight and inertia, with every joule accounted for.

Triangles (four to a cell), explicit steps, two dimensions, small strains. Strength as in the limit studies: in-plane shear
radius <= sin(phi) p + c cos(phi). No damping of any kind is added. Pressure is positive.
Checks: a layer under a sudden load (exact), a strip on mud and sand against the proofs, pressed, let go and pressed again,
and cuts below and above their known height.          usage: py -3 ground.py layer | mud|sand [finest cell, m] [seconds] | cut [cell, m] [ratio ...]
"""
import os, sys, time
os.environ.setdefault('OPENBLAS_NUM_THREADS', '1')
import numpy as np, scipy.sparse as sp
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'slip'))
from limit import grade
GRAV = 9.81

class Ground:
    """`live[i, j]`: which cells of the grid exist. x to the right, z down. K: in-plane stiffness (lambda + G)."""
    def __init__(s, dx, dz, live, rho, K, shear, mu, c, widen=0.0):
        X, Z = np.r_[0, np.cumsum(dx)], np.r_[0, np.cumsum(dz)]; ids = {}; pts = []; tri = []
        def node(x, z):
            k = (round(x, 9), round(z, 9))
            if k not in ids: ids[k] = len(pts); pts.append(k)
            return ids[k]
        for i, j in zip(*np.nonzero(live)):
            a, b, d, e = node(X[i], Z[j]), node(X[i + 1], Z[j]), node(X[i + 1], Z[j + 1]), node(X[i], Z[j + 1]); m = node((X[i] + X[i + 1]) / 2, (Z[j] + Z[j + 1]) / 2)
            tri += [(a, b, m), (b, d, m), (d, e, m), (e, a, m)]
        s.x = np.array(pts); T = np.array(tri); s.n, s.T = len(pts), T; P = s.x[T]; x, z = P[..., 0], P[..., 1]
        two = (x[:, 1] - x[:, 0]) * (z[:, 2] - z[:, 0]) - (x[:, 2] - x[:, 0]) * (z[:, 1] - z[:, 0]); s.A = abs(two) / 2
        bx = np.c_[z[:, 1] - z[:, 2], z[:, 2] - z[:, 0], z[:, 0] - z[:, 1]] / two[:, None]; bz = np.c_[x[:, 2] - x[:, 1], x[:, 0] - x[:, 2], x[:, 1] - x[:, 0]] / two[:, None]
        r = np.repeat(np.arange(len(T)), 3); s.Dx = sp.csr_matrix((bx.ravel(), (r, T.ravel())), shape=(len(T), s.n)); s.Dz = sp.csr_matrix((bz.ravel(), (r, T.ravel())), shape=(len(T), s.n)); s.DxT, s.DzT = s.Dx.T.tocsr(), s.Dz.T.tocsr()
        s.m = np.bincount(T.ravel(), np.repeat(rho * s.A / 3, 3), s.n); s.K, s.G = K, shear; s.sin, s.cos = mu / np.hypot(1, mu), c / np.hypot(1, mu); s.wide = widen / np.hypot(1, widen)
        s.tip = -c / mu if mu else -np.inf; s.v = np.zeros((s.n, 2)); s.u = np.zeros((s.n, 2)); s.p, s.d, s.t = (np.zeros(len(T)) for _ in range(3)); s.lasting = np.zeros(len(T))
        height = 2 * s.A / np.max([np.hypot(*(P[:, a] - P[:, b]).T) for a, b in ((0, 1), (1, 2), (2, 0))], axis=0); s.dt = 0.5 * height.min() / np.sqrt((K + shear) / rho)
        s.fixed = np.zeros((s.n, 2), bool); s.drive = np.zeros((s.n, 2)); s.push = np.zeros((s.n, 2)); s.g = GRAV; s.work = s.lost = 0.0; s.least = 0.0; s.F = None; s.mid = P.mean(axis=1)
    def force(s): sx, sz, a = s.p + s.d, s.p - s.d, s.A; return np.c_[s.DxT @ (a * sx) + s.DzT @ (a * s.t), s.DxT @ (a * s.t) + s.DzT @ (a * sz)] + s.push + np.c_[np.zeros(s.n), s.m * s.g]
    def stored(s): return (s.A * (s.p ** 2 / s.K + (s.d ** 2 + s.t ** 2) / s.G) / 2).sum()
    def moving(s): return 0.5 * (s.m[:, None] * s.v ** 2).sum()
    def step(s):
        h = s.dt; F = s.force() if s.F is None else s.F; v = s.v + h / 2 * F / s.m[:, None]; v[s.fixed] = s.drive[s.fixed]; du = h * v; s.u += du
        before, old = s.stored(), (s.p, s.d, s.t); ex, ez = -(s.Dx @ du[:, 0]), -(s.Dz @ du[:, 1]); g = -(s.Dz @ du[:, 0] + s.Dx @ du[:, 1])      # shortening
        p, d, t = s.p + s.K * (ex + ez), s.d + s.G * (ex - ez), s.t + s.G * g
        R = np.hypot(d, t); over = R - s.sin * p - s.cos; y = over > 0
        if y.any():
            slip = np.where(y, over / (s.G + s.K * s.sin * s.wide), 0); p2 = p + s.K * s.wide * slip; R2 = s.sin * p2 + s.cos; tip = y & (R2 < 0)
            f = np.where(y, np.maximum(R2, 0) / np.maximum(R, 1e-30), 1); d, t = d * f, t * f; p = np.where(tip, s.tip, p2); s.lasting += slip
        s.p, s.d, s.t = p, d, t
        done = s.A * ((old[0] + p) / 2 * (ex + ez) + (old[1] + d) / 2 * (ex - ez) + (old[2] + t) / 2 * g); lost = done.sum() - (s.stored() - before); s.lost += lost; s.least = min(s.least, lost)
        N = s.force(); s.v = v + h / 2 * N / s.m[:, None]; s.v[s.fixed] = s.drive[s.fixed]
        outer = s.push + np.c_[np.zeros(s.n), s.m * s.g]; s.work += (outer * du).sum() - ((F + N) / 2)[s.fixed] @ du[s.fixed]; s.F = N
    def missing(s, start): return s.work - (s.stored() + s.moving() - start) - s.lost

def layer():
    """Load put at once on an elastic layer: it swings around the settled depth qH/M between 0 and twice that."""
    H, q, rho, K, G = 2.0, 10e3, 1600, 8e6, 4e6; dz = np.full(20, H / 20); g = Ground(np.full(2, 0.1), dz, np.ones((2, 20), bool), rho, K, G, 0, 1e12); g.g = 0
    x, z = g.x.T; g.fixed[:, 0] = True; g.fixed[z > H - 1e-9, 1] = True; top = z < 1e-9; g.push[top, 1] = q * np.where((x[top] > 0.01) & (x[top] < 0.19), 0.1, 0.05)
    M = K + G; period = 4 * H / np.sqrt(M / rho); U = []
    while len(U) * g.dt < 2 * period: g.step(); U.append(g.u[top, 1].mean())
    U = np.array(U); print(f"layer, sudden load: greatest sinking {U.max() * 1e3:.3f} mm, exact {2 * q * H / M * 1e3:.3f}; after two periods {U[-1] * 1e6:.1f} um, exact 0; mean {U.mean() * 1e3:.3f} mm, exact {q * H / M * 1e3:.3f}; energy missing {g.missing(0):.1e} of {np.abs(q * U.max() * .2):.1e} J")

def strip(name, first, K, G, rho, mu, c, sink, seconds, widen=0.0, K0=0.5, known='', part=1.0):
    clock = time.time(); half = 0.8; u = grade(first, half, 1.25, 0.3)[::-1]; dx = np.r_[u, grade(first, 3.2, 1.25, 0.4)]; dz = grade(first, 2.0, 1.25, 0.3)
    g = Ground(dx, dz, np.ones((len(dx), len(dz)), bool), rho, K, G, mu, c, widen); x, z = g.x.T; v = rho * GRAV * g.mid[:, 1]; g.p, g.d = v * (1 + K0) / 2, v * (K0 - 1) / 2
    g.fixed[(x < 1e-9) | (x > x.max() - 1e-9), 0] = True; g.fixed[z > z.max() - 1e-9] = True; foot = (z < 1e-9) & (x < half + 1e-9); g.fixed[foot] = True; g.dt *= part; start = g.stored(); rows = []
    parts = ((1, 0.75), (-1, 0.10), (1, 0.35)); total = sum(b for _, b in parts); now = 0.0; load = lambda: g.force()[foot, 1].sum() / half
    for sign, share in parts:
        T = seconds * share / total; n = int(T / g.dt); speed = sign * sink * share / total / T
        for k in range(n):
            g.drive[foot, 1] = speed * min(1, 10 * k / n, 10 * (n - k) / n) / 0.9; g.step()
            if k % 50 == 0: rows.append((g.u[foot, 1].mean(), -load(), sign))
        rows.append((g.u[foot, 1].mean(), -load(), sign))
    r = np.array(rows); turn = [i for i in range(1, len(r)) if r[i, 2] != r[i - 1, 2]]; f = lambda i: f"{r[i, 1] / 1e3:.1f} kPa at {r[i, 0] * 1e3:.1f} mm"; a, b = turn
    print(f"{name}, finest cell {first * 1e3:g} mm, {seconds:g} s of motion, {len(g.T)} triangles, {int(seconds / g.dt)} steps, {time.time() - clock:.0f} s | {known}")
    print("  sinking mm: load kPa   " + '  '.join(f"{w * 1e3:.0f}: {np.interp(w, r[:a, 0], r[:a, 1]) / 1e3:.1f}" for w in np.linspace(0, r[a - 1, 0], 9)[1:]))
    print(f"  pressed to {f(a - 1)}; let go to {f(b - 1)}; pressed again to {f(-1)}")
    if name.startswith('why'): print('  pressed again, mm: kPa   ' + '  '.join(f"{q[0] * 1e3:.0f}: {q[1] / 1e3:.0f}" for q in r[b::max(1, (len(r) - b) // 14)]))
    away = r[a:b][(r[a:b, 1] > 0.3 * r[a - 1, 1]) & (r[a:b, 1] < 0.8 * r[a - 1, 1])]; first_ = r[:a][r[:a, 1] < 0.3 * r[a - 1, 1]]; slope = lambda q: np.polyfit(q[:, 0], q[:, 1], 1)[0] / 1e6 if len(q) > 2 else np.nan
    print(f"  stiffness MPa/m: first {slope(first_[2:]):.2f}, letting go {slope(away):.2f}; energy J: put in {g.work:.1f}, stored {g.stored() - start:.1f}, moving {g.moving():.2g}, lost to lasting strain {g.lost:.1f}, missing {g.missing(start):.1e}; least loss in a step {g.least:.1e}")

def cut(ratio, first=0.125, H=2.0):
    """An upright cut of a ground without friction; ratio: height x weight / strength. Known limit 3.78 (4 % less with these cells)."""
    c = 10e3; rho = ratio * c / GRAV / H; n = int(H / first); live = np.ones((3 * n, 2 * n), bool); live[2 * n:, :n] = False; g = Ground(np.full(3 * n, first), np.full(2 * n, first), live, rho, 1e7, 2e6, 0, c); x, z = g.x.T
    g.fixed[(x < 1e-9) | (x > x.max() - 1e-9), 0] = True; g.fixed[z > z.max() - 1e-9] = True; full = g.g; steps = int(3.0 / g.dt); corner = np.argmin(np.hypot(x - 2 * H, z)); out = []
    for k in range(steps): g.g = full * min(1, k / steps * 1.5); g.F = None; g.step(); out.append(g.v[corner, 1])
    out = np.array(out); q = len(out) // 10; print(f"cut, height x weight / strength {ratio}, cells {first * 1e3:g} mm: edge sank {g.u[corner, 1] * 1e3:.1f} mm; mean speed in the last tenths {out[-2 * q:-q].mean() * 1e3:.2f}, {out[-q:].mean() * 1e3:.2f} mm/s", flush=True)

def why(k):
    """Sand that lost its hold when pressed again slowly: one thing changed at a time."""
    base = dict(first=0.1, K=1e7, G=4e6, rho=1600, mu=0.6, c=1.0, sink=0.12, seconds=16.0); change = [('as it was', {}), ('half the step', dict(part=0.5)), ('a quarter of the step', dict(part=0.25)), ('8 s', dict(seconds=8.0)), ('12 s', dict(seconds=12.0)), ('24 s', dict(seconds=24.0)),
        ('widens a little, 0.1', dict(widen=0.1)), ('strength 100 Pa', dict(c=100.0)), ('strength 1000 Pa', dict(c=1000.0)), ('cells of 50 mm', dict(first=0.05)), ('step 0.9', dict(part=0.9)), ('start K0 0.6', dict(K0=0.6))]
    strip('why: ' + change[k][0], **{**base, **change[k][1]})

if __name__ == '__main__':
    w = sys.argv[1]; first = float(sys.argv[2]) if w != 'why' and len(sys.argv) > 2 else 0.1; seconds = float(sys.argv[3]) if len(sys.argv) > 3 else 4.0
    if w == 'why': why(int(sys.argv[2]))
    if w == 'layer': layer()
    if w == 'mud': strip('mud', first, 2e7, 1e6, 1600, 0.0, 5000.0, 0.10, seconds, known='exact 25.7')
    if w == 'sand': strip('sand, widening', first, 1e7, 4e6, 1600, 0.6, 1.0, 0.12, seconds, widen=0.6, known='proofs 190 to 266, means 218'); strip('sand, not widening', first, 1e7, 4e6, 1600, 0.6, 1.0, 0.12, seconds, known='no proof covers this')
    if w == 'cut': [cut(r, first) for r in map(float, sys.argv[3:] or (3.0, 3.4, 3.8, 4.2))]

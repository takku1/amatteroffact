"""Three answers instead of two: is a column's verdict right, wrong, or not known without more work?

Truth is closed in by two proofs (bound.py) for each random ground, so a state is known to stand, known to fall, or unresolved.
Two cheap checks that are proofs as well come first:
  holds  upright stress is the weight above, sideways stress is even along each level and nothing at a free face.
  slides a rigid wedge above a straight line slips and opens as the flow rule asks.
Between them the answer is 'uncertain' and goes to the slice test.   usage: py -3 screen.py [number of grounds]
"""
import sys, time, concurrent.futures as cf
import numpy as np, scipy.sparse as sp
from scipy.optimize import linprog
import admit, limit
from limit import G
from bound import Rows, slopes, strength, N
CELL, WIDE, HIGH, NEVER = 0.4, 20, 6, 50.0

def ground(seed):
    n, q, rho, mu, c = admit.ground(seed); return np.maximum(1, np.round(n[::2] / 2).astype(int)), (q[::2] + q[1::2]) / 2, rho, mu, c

def mesh(n):
    P = {}; T = []; col = []; edges = {}
    for i in range(WIDE):
        for j in range(HIGH - n[i], HIGH):
            a, b, c, d = (i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1); m = (i + .5, j + .5)
            T += [(a, b, m), (b, c, m), (c, d, m), (d, a, m)]; col += [i] * 4
    for t, tri in enumerate(T):
        for e in range(3):
            i, j = e, (e + 1) % 3; p, q = tri[i], tri[j]; edges.setdefault((min(p, q), max(p, q)), []).append((t, i, j) if p < q else (t, j, i))
    return np.array(T) * CELL, edges, col

def proof(side, n, q, rho, mu, c):
    """Largest multiple of weight and load surely borne ('below'), smallest that surely fells it ('above')."""
    s, co = strength(mu); T, edges, col = mesh(n); ang = np.arange(N) * 2 * np.pi / N; w = rho * G / c; q = q / c; E = Rows(); tight = np.cos(np.pi / N)
    rock = lambda p, r: p[0] == r[0] in (0, WIDE) or p[1] == r[1] == HIGH
    if side == 'below':
        var = lambda t, i, k: 9 * t + 3 * i + k; f = 9 * len(T); num = f + 1
        for t, tri in enumerate(T):
            bx, bz, _ = slopes(tri)
            E.add([(var(t, i, 0), bx[i]) for i in range(3)] + [(var(t, i, 2), bz[i]) for i in range(3)]); E.add([(var(t, i, 1), bz[i]) for i in range(3)] + [(var(t, i, 2), bx[i]) for i in range(3)] + [(f, -w)])
        for (p, r), who in edges.items():
            d = np.subtract(r, p); l = np.hypot(*d); nx, nz = d[1] / l, -d[0] / l
            force = lambda t, i: ([(var(t, i, 0), nx), (var(t, i, 2), nz)], [(var(t, i, 2), nx), (var(t, i, 1), nz)])
            for e in (1, 2):
                if len(who) == 2:
                    for a, b in zip(force(who[0][0], who[0][e]), force(who[1][0], who[1][e])): E.add(a + [(k, -v) for k, v in b])
                elif not rock(p, r):
                    t, i = who[0][0], who[0][e]; E.add([(var(t, i, 2), 1)])
                    if p[1] == r[1]: E.add([(var(t, i, 1), 1), (f, -q[col[t]])])
                    else: E.add([(var(t, i, 0), 1)])
        m = 3 * len(T); at = np.arange(m) * 3; r_, k_, v_ = [], [], []
        for a, g in enumerate(ang):
            for o, val in enumerate(((np.cos(g) - s * tight) / 2, (-np.cos(g) - s * tight) / 2, np.sin(g))): r_.append(a * m + np.arange(m)); k_.append(at + o); v_.append(np.full(m, val))
        cost = np.zeros(num); cost[f] = -1; A = sp.csr_matrix((np.concatenate(v_), (np.concatenate(r_), np.concatenate(k_))), shape=(m * N, num))
        z = linprog(cost, A_ub=A, b_ub=np.full(m * N, co * tight), A_eq=E.matrix(num), b_eq=E.b, bounds=[(None, None)] * f + [(0, NEVER)], method='highs-ipm', options=dict(time_limit=20)); return -z.fun if z.status == 0 else np.nan
    var = lambda t, i, k: 6 * t + 2 * i + k; nv = 6 * len(T); num = nv + N * len(T) + 4 * len(edges); cost = np.zeros(num); work = []; lo = np.zeros(num); lo[:nv] = -np.inf
    for t, tri in enumerate(T):
        bx, bz, area = slopes(tri); y = nv + N * t; C, S = np.cos(ang), np.sin(ang)
        for terms, coef in (([(var(t, i, 0), -bx[i]) for i in range(3)], (C - s) / 2), ([(var(t, i, 1), -bz[i]) for i in range(3)], (-C - s) / 2), ([(var(t, i, 0), -bz[i]) for i in range(3)] + [(var(t, i, 1), -bx[i]) for i in range(3)], S)): E.add(terms + [(y + a, -coef[a]) for a in range(N)])
        cost[y:y + N] += area * co; work += [(var(t, i, 1), w * area / 3) for i in range(3)]
    for h, ((p, r), who) in enumerate(edges.items()):
        d = np.subtract(r, p) * CELL; l = np.hypot(*d); along = d / l; nrm = np.array([d[1], -d[0]]) / l
        if np.dot(T[who[0][0]].mean(axis=0) - np.array(p) * CELL, nrm) < 0: nrm = -nrm
        for e in (1, 2):
            a = (who[0][0], who[0][e]); k = nv + N * len(T) + 4 * h + 2 * (e - 1)
            if len(who) == 1 and not rock(p, r):
                if p[1] == r[1]: work.append((var(*a, 1), q[col[a[0]]] * l / 2))
                continue
            jump = lambda u: [(var(*a, o), u[o]) for o in (0, 1)] + ([(var(who[1][0], who[1][e], o), -u[o]) for o in (0, 1)] if len(who) == 2 else [])
            E.add(jump(along) + [(k, -1), (k + 1, 1)]); E.add(jump(nrm) + [(k, -mu), (k + 1, -mu)]); cost[k:k + 2] += l / 2
    E.add(work, 1.0)
    z = linprog(cost, A_eq=E.matrix(num), b_eq=E.b, bounds=np.c_[lo, np.full(num, np.inf)], method='highs-ipm', options=dict(time_limit=20))
    return min(z.fun, NEVER) if z.status == 0 else NEVER if z.status == 2 else np.nan          # no motion possible: never falls

def holds(n, q, rho, mu, c):
    r = mu + np.hypot(1, mu); k = r * r; least = NEVER
    for j in range(HIGH):
        for z in (j * CELL, (j + 1) * CELL):                    # depth of the level: top and foot of a layer
            v = np.where(n >= HIGH - j, q + rho * G * (z - (HIGH - n) * CELL), -1.0); i = 0
            while i < WIDE:
                if v[i] < 0: i += 1; continue
                e = i
                while e < WIDE and v[e] >= 0: e += 1
                top, low = v[i:e].max(), v[i:e].min(); free = i > 0 or e < WIDE
                if free: least = min(least, 2 * c * r / top if top > 0 else NEVER)
                elif top / k > low * k: least = min(least, 2 * c * (r + 1 / r) / (top / k - low * k))
                i = e
    return least

def slides(n, q, rho, mu, c):
    phi = np.arctan(mu); least = NEVER
    for m, load in ((n, q), (n[::-1], q[::-1])):                # wedge moves towards falling column numbers
        h = m * CELL
        for a in range(1, WIDE):
            for z in np.arange(0, h[a] / CELL) * CELL:          # leaves through the face left of column a, at height z
                if h[a - 1] > z + 1e-9: continue
                W = 0.0
                for b in range(a, WIDE):
                    for y in np.arange(z / CELL + 1, HIGH + 1) * CELL:      # rises to height y at the far side of column b
                        t = np.arctan2(y - z, (b + 1 - a) * CELL)
                        if t <= phi: continue
                        x = (np.arange(a, b + 1) - a) * CELL; line = z + np.tan(t) * x; end = line + np.tan(t) * CELL; H = h[a:b + 1]
                        if np.any(H[:-1] < end[:-1] - 1e-9): continue        # the line must stay in the ground up to the last column
                        cut = min((H[-1] - line[-1]) / np.tan(t), CELL)
                        if cut <= 0 or (cut == CELL and H[-1] > end[-1] + 1e-9 and (b + 1 == WIDE or h[b + 1] > end[-1] + 1e-9)): continue
                        part = np.full(b + 1 - a, CELL); part[-1] = cut; W = (rho * G * part * (H - line - np.tan(t) * part / 2) + load[a:b + 1] * part).sum()
                        least = min(least, c * part.sum() / np.cos(t) * np.cos(phi) / (W * np.sin(t - phi)))
    return least

def study(seed):
    limit.LIMIT = 15; g = ground(seed); n, q, rho, mu, c = g; lo = proof('below', *g); up = NEVER if lo > 0.99 * NEVER else proof('above', *g); old = admit.CELL, admit.WIDE, admit.HIGH; admit.CELL, admit.WIDE, admit.HIGH = CELL, WIDE, HIGH
    block = min(admit.block(*g), NEVER); admit.CELL, admit.WIDE, admit.HIGH = old
    fine = lambda rule: limit.solve(np.repeat(np.repeat(np.arange(HIGH)[None] >= HIGH - n[:, None], 2, 0), 2, 1), CELL / 2, CELL / 2, rho, mu, c, rule, 'weight', mean=True, press=np.repeat(q, 2), most=NEVER)
    return seed, lo, up, holds(*g), slides(*g), block, fine('slices'), fine('volume')

if __name__ == '__main__':
    t = time.time(); many = int(sys.argv[1]) if len(sys.argv) > 1 else 200
    with cf.ProcessPoolExecutor(6) as pool: R = np.array([x for x in pool.map(study, range(1000, 1000 + many))], float)
    R = R[np.isfinite(R).all(axis=1)]; _, lo, up, ho, sl, bl, sc, vo = R.T; print(f"{many} new grounds, {len(R)} solved; cells {CELL} m")
    some = up < 0.99 * NEVER; print(f"surely gives way / surely stands: median {np.median(up[some] / lo[some]):.2f}, up to {np.max(up[some] / lo[some]):.1f}")
    e = 1e-3; print(f"proofs in the wrong order: {np.sum(lo > up * (1 + e))}; 'holds' above what surely falls: {np.sum(ho > up * (1 + e))}; 'slides' below what surely stands: {np.sum(sl < lo * (1 - e))}")
    print(f"volume with means between the proofs in {100 * np.mean((vo >= lo * (1 - e)) & (vo <= up * (1 + e))):.0f} % of grounds, above in {np.sum(vo > up * (1 + e))}, below in {np.sum(vo < lo * (1 - e))}")
    print(f"slices above what surely falls in {np.sum(sc > up * (1 + e))} grounds, by at most {100 * (np.max(sc / up) - 1):.0f} %")
    mid = np.sqrt(lo * up); mid[~some] = 2.0; f = mid[:, None] * np.exp(np.linspace(np.log(0.15), np.log(4), 12))[None]; X = lambda a: a[:, None]
    stands, falls = f < X(lo), f > X(up); known = stands | falls; says = f < X(bl); wrong = (stands & ~says) | (falls & says)
    print(f"\nstates {f.size}: known to stand {stands.sum()}, known to fall {falls.sum()}, unresolved {(~known).sum()}; column wrong in {wrong.sum()} of the known")
    sure_s, sure_f = f < X(ho), f > X(sl); clear = sure_s | sure_f
    ok = (sure_s & says) | (sure_f & ~says); no = clear & ~ok
    row = lambda name, a, b, u: print(f"{name:<34}{100 * a.mean():6.1f} %{100 * b.mean():6.1f} %{100 * u.mean():6.1f} %   {np.sum(a & wrong):5d}      {100 * np.sum(b & known & ~wrong) / max(1, np.sum(known & ~wrong)):5.1f} %")
    print("\n                                    suffices  does not  uncertain  wrong let through  needless")
    row('the two cheap proofs', ok, no, ~clear)
    for th in (1.0, 0.9, 0.8):
        s2 = f < th * X(sc); keep = ok | (~clear & s2 & says); row(f'and slices, threshold {th}', keep, ~keep, np.zeros_like(keep))
    for th in (1.0,): keep = (f < X(sc)) & says; row('slices alone', keep, ~keep, np.zeros_like(keep))
    print(f"\n{time.time() - t:.0f} s")

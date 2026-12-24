"""Rigorous bounds on what ground bears under a stiff, rough strip, in an upright cut (Lysmer; Sloan).

below  A stress that is linear in each triangle, balances exactly, passes unbroken from triangle to triangle and nowhere
       passes the strength (circle replaced by a polygon inside it). The ground surely bears this.
above  A motion in which triangles strain and slide, obeying the flow rule of the strength (polygon outside the circle).
       The ground surely gives way at this.
Ground is a box with fixed, rough sides and floor, half of it, mirrored at the middle of the strip.   usage: py -3 bound.py
"""
import concurrent.futures as cf, time, sys
import numpy as np, scipy.sparse as sp
from scipy.optimize import linprog
from limit import grade, G, MUD, SAND
N = 24

def mesh(first, growth, half, far, deep):
    u = grade(first, half, growth, 0.4)[::-1]; x = np.r_[0, np.cumsum(np.r_[u, grade(first, far, growth, 0.4)])]; z = np.r_[0, np.cumsum(grade(first, deep, growth, 0.4))]
    P, T = [], []
    for i in range(len(x) - 1):
        for j in range(len(z) - 1):
            a, b, c, d = (x[i], z[j]), (x[i + 1], z[j]), (x[i + 1], z[j + 1]), (x[i], z[j + 1]); m = ((a[0] + c[0]) / 2, (a[1] + c[1]) / 2)
            T += [(a, b, m), (b, c, m), (c, d, m), (d, a, m)]
    T = np.array(T); edges = {}
    for t, tri in enumerate(T):
        for e in range(3):
            i, j = e, (e + 1) % 3; p, q = tuple(np.round(tri[i], 9)), tuple(np.round(tri[j], 9))
            edges.setdefault((min(p, q), max(p, q)), []).append((t, i, j) if p < q else (t, j, i))
    return T, edges, x[-1], z[-1]

class Rows:
    def __init__(s): s.r, s.k, s.v, s.b = [], [], [], []
    def add(s, terms, right=0.0):
        for k, v in terms: s.r.append(len(s.b)); s.k.append(k); s.v.append(v)
        s.b.append(right)
    def matrix(s, n): return sp.csr_matrix((s.v, (s.r, s.k)), shape=(len(s.b), n))
def slopes(tri):
    (x1, z1), (x2, z2), (x3, z3) = tri; two = (x2 - x1) * (z3 - z1) - (x3 - x1) * (z2 - z1)
    return np.array([z2 - z3, z3 - z1, z1 - z2]) / two, np.array([x3 - x2, x1 - x3, x2 - x1]) / two, abs(two) / 2
def strength(mu): s = mu / np.hypot(1, mu); return s, 1 / np.hypot(1, mu)

def solve(side, soil, first, growth, half=0.8, far=4.8, deep=2.4):
    rho, mu, c = soil; s, co = strength(mu); T, edges, X, Z = mesh(first, growth, half, far, deep); ang = np.arange(N) * 2 * np.pi / N
    unit = c or rho * G * 1.0; w = rho * G / unit; c = c / unit; E = Rows()
    if side == 'below':                                         # unknown: sx, sz, t at each corner of each triangle
        var = lambda t, i, k: 9 * t + 3 * i + k; n = 9 * len(T); cost = np.zeros(n); tight = np.cos(np.pi / N)
        for t, tri in enumerate(T):
            bx, bz, _ = slopes(tri)
            E.add([(var(t, i, 0), bx[i]) for i in range(3)] + [(var(t, i, 2), bz[i]) for i in range(3)]); E.add([(var(t, i, 1), bz[i]) for i in range(3)] + [(var(t, i, 2), bx[i]) for i in range(3)], w)
        for (p, q), who in edges.items():
            d = np.subtract(q, p); l = np.hypot(*d); nx, nz = d[1] / l, -d[0] / l
            force = lambda t, i: ([(var(t, i, 0), nx), (var(t, i, 2), nz)], [(var(t, i, 2), nx), (var(t, i, 1), nz)])
            for e in (1, 2):
                if len(who) == 2:
                    for a, b in zip(force(who[0][0], who[0][e]), force(who[1][0], who[1][e])): E.add(a + [(k, -v) for k, v in b])
                elif p[1] == q[1] == 0:                         # top
                    t, i = who[0][0], who[0][e]
                    if max(p[0], q[0]) <= half + 1e-9: cost[var(t, i, 1)] -= l / 2 / half
                    else: E.add([(var(t, i, 1), 1)]); E.add([(var(t, i, 2), 1)])
                elif p[0] == q[0] == 0: E.add([(var(who[0][0], who[0][e], 2), 1)])    # mirror
        m = 3 * len(T); at = np.arange(m) * 3; r, k, v = [], [], []
        for a, g in enumerate(ang):
            for f, val in enumerate(((np.cos(g) - s * tight) / 2, (-np.cos(g) - s * tight) / 2, np.sin(g))): r.append(a * m + np.arange(m)); k.append(at + f); v.append(np.full(m, val))
        z = linprog(cost, A_ub=sp.csr_matrix((np.concatenate(v), (np.concatenate(r), np.concatenate(k))), shape=(m * N, n)), b_ub=np.full(m * N, c * co * tight), A_eq=E.matrix(n), b_eq=E.b, bounds=(None, None), method='highs-ipm', options=dict(time_limit=110))
        return None if z.status else -z.fun * unit
    # above: unknown: speeds at each corner of each triangle; rates of yield; slip each way at both ends of each inner edge
    inner = [(e, who) for e, who in edges.items()]; var = lambda t, i, k: 6 * t + 2 * i + k; nv = 6 * len(T); ny = N * len(T); n = nv + ny + 4 * len(inner); cost = np.zeros(n)
    lo = np.full(n, 0.0); lo[:nv] = -np.inf
    for t, tri in enumerate(T):
        bx, bz, area = slopes(tri); y = nv + N * t; co_a, si = np.cos(ang), np.sin(ang)
        # Pressure is positive, so the work of stress sx is done by shortening: -du/dx.
        for terms, coef in (([(var(t, i, 0), -bx[i]) for i in range(3)], (co_a - s) / 2), ([(var(t, i, 1), -bz[i]) for i in range(3)], (-co_a - s) / 2), ([(var(t, i, 0), -bz[i]) for i in range(3)] + [(var(t, i, 1), -bx[i]) for i in range(3)], si)):
            E.add(terms + [(y + a, -coef[a]) for a in range(N)])
        cost[y:y + N] += area * c * co
        for i in range(3): cost[var(t, i, 1)] -= w * area / 3   # sinking matter helps the load
    for h, ((p, q), who) in enumerate(inner):
        d = np.subtract(q, p); l = np.hypot(*d); along = d / l; nrm = np.array([d[1], -d[0]]) / l; t0 = who[0][0]; mid = T[t0].mean(axis=0)
        if np.dot(mid - np.array(p), nrm) < 0: nrm = -nrm       # away from the other side, towards the first triangle
        for e in (1, 2):
            a = (who[0][0], who[0][e]); k = nv + ny + 4 * h + 2 * (e - 1)
            if len(who) == 2: b = (who[1][0], who[1][e]); jump = lambda u: [(var(*a, f), u[f]) for f in (0, 1)] + [(var(*b, f), -u[f]) for f in (0, 1)]; right = lambda u: 0.0
            elif p[1] == q[1] == 0:
                if max(p[0], q[0]) > half + 1e-9: continue      # open top
                jump = lambda u: [(var(*a, f), u[f]) for f in (0, 1)]; right = lambda u: u[1]    # the strip sinks at 1
            elif p[0] == q[0] == 0: E.add([(var(*a, 0), 1)]); continue
            else: jump = lambda u: [(var(*a, f), u[f]) for f in (0, 1)]; right = lambda u: 0.0
            # Slip either way opens the edge by friction x slip (flow rule); slip costs strength.
            E.add(jump(along) + [(k, -1), (k + 1, 1)], right(along)); E.add(jump(nrm) + [(k, -mu), (k + 1, -mu)], right(nrm)); cost[k:k + 2] += l / 2 * c
    z = linprog(cost, A_eq=E.matrix(n), b_eq=E.b, bounds=np.c_[lo, np.full(n, np.inf)], method='highs-ipm', options=dict(time_limit=110))
    return None if z.status else z.fun * unit / half

def job(a): t = time.time(); r = solve(*a); return a, r, time.time() - t
if __name__ == '__main__':
    soils = (('mud', MUD, '25.7 exact'), ('sand, friction angle 30', (1600, 3 ** -0.5, 0.0), '185 published'), ('sand, friction 0.6', SAND, '-')); sizes = ((0.1, 1.8), (0.03, 1.7), (0.01, 1.7), (0.01, 1.45))
    J = [(side, soil, *h) for h in sizes[::-1] for _, soil, _ in soils for side in ('below', 'above')]
    with cf.ProcessPoolExecutor(6) as pool: A = {a: (r, t) for a, r, t in pool.map(job, J)}
    print("Stiff, rough strip 1.6 m wide, kPa: surely borne / surely gives way. Triangles: " + ', '.join(f'{len(mesh(*h, 0.8, 4.8, 2.4)[0])}' for h in sizes) + "\n")
    f = lambda v: f'{v / 1e3:7.1f}' if v is not None else '      -'
    for name, soil, known in soils: print(f"{name:<25}" + '  '.join(f(A[('below', soil, *h)][0]) + ' /' + f(A[('above', soil, *h)][0]) for h in sizes) + f"   {known}")
    print(f"\nslowest solve {max(t for _, t in A.values()):.0f} s")

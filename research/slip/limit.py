"""Which stresses must a representation hold to find what ground can bear? A vertical cut through ground (x, z), no time steps.

Limit analysis: the most load for which some stress exists that balances everywhere and nowhere passes the strength of the
ground (Mohr-Coulomb, circle drawn as a polygon of 24 sides, which is at most 0.9 % too strong). The same grid and the same
strength, with two rules of balance:
  volume  sideways and upright forces both balance
  slices  each slice of a column can move sideways by itself, but its weight and load bear straight down
One slice for each column is the column as the engine has it: a block.

usage: py -3 limit.py strip|cut|heap|cells|beside|all
"""
import sys, time, concurrent.futures as cf
import numpy as np, scipy.sparse as sp
from scipy.optimize import linprog

G, SIDES, LIMIT = 9.81, 24, 110      # LIMIT: seconds for one solve

def solve(live, dx, dz, rho, mu, c, rule, seek, load=None, smooth=False, beside=0.0):
    """live[i, j]: is there ground in column i, slice j from the top. Seeks the most mean load on the columns `load`,
    the most weight ('weight', as a multiple), or the least strength ('strength', Pa). `beside`: load on the open top of the other columns, Pa. Pressure counts as positive."""
    nx, nz = live.shape; n = nx * nz; cell = lambda i, j: i * nz + j; corner = lambda i, j: 2 * n + i * (nz + 1) + j
    top = 2 * n + (nx + 1) * (nz + 1); size = top + nx + 1; free = size - 1      # stresses, loads on top, what is sought
    on = lambda i, j: 0 <= i < nx and 0 <= j < nz and live[i, j]
    lo, hi = np.full(size, -np.inf), np.full(size, np.inf); lo[free] = 0
    if load is None: load = np.zeros(nx, bool)
    r, k, v, b = [], [], [], []
    def row(terms, right):
        for a, x in terms: r.append(len(b)); k.append(a); v.append(x)
        b.append(right)
    w = rho * G
    # Forces on the matter between the middles of two cells, or between a middle and the open side.
    for i in range(nx + 1):
        for j in range(nz):
            a, z = on(i - 1, j), on(i, j)
            if not (a or z) or i in (0, nx): continue                             # the two ends are smooth walls
            d = dx if a and z else dx / 2; t = []
            if z: t.append((cell(i, j), 1 / d))
            if a: t.append((cell(i - 1, j), -1 / d))
            row(t + [(corner(i, j + 1), 1 / dz), (corner(i, j), -1 / dz)], 0)
    for i in range(nx):
        for j in range(nz):
            if not on(i, j): continue
            a = on(i, j - 1); d = dz if a else dz / 2; t = [(n + cell(i, j), 1 / d)]
            if a: t.append((n + cell(i, j - 1), -1 / d))
            elif load[i] or beside: t.append((top + i, -1 / d))
            if rule == 'volume': t += [(corner(i + 1, j), 1 / dx), (corner(i, j), -1 / dx)]
            if seek == 'weight': row(t + [(free, -w)], 0)
            else: row(t, w)
    # Open sides and smooth walls carry no shear; a rough load may.
    for i in range(nx + 1):
        for j in range(nz + 1):
            around = [on(i - 1, j - 1), on(i, j - 1), on(i - 1, j), on(i, j)]
            closed = j == nz or i in (0, nx) or all(around)
            under = j == 0 and not smooth and 0 < i < nx and load[i - 1] and load[i]
            if i in (0, nx) or not (closed or under) or (j == nz and not (around[0] or around[1])): lo[corner(i, j)] = hi[corner(i, j)] = 0
            elif j == nz and not (around[0] and around[1]): lo[corner(i, j)] = hi[corner(i, j)] = 0
    lo[top:free] = np.where(load, 0, beside); hi[top:free] = np.where(load, np.inf, beside)
    for i in range(nx):
        for j in range(nz):
            if not live[i, j]: lo[[cell(i, j), n + cell(i, j)]] = hi[[cell(i, j), n + cell(i, j)]] = 0
    eq = sp.csr_matrix((v, (r, k)), shape=(len(b), size))
    # Strength, at the four corners of every cell.
    s, co = mu / np.hypot(1, mu), 1 / np.hypot(1, mu)
    I, J = np.nonzero(live); q = np.arange(SIDES) * 2 * np.pi / SIDES
    ci, cj = (np.concatenate([I + a for a in (0, 1) for _ in (0, 1)]), np.concatenate([J + a for _ in (0, 1) for a in (0, 1)]))
    ce = np.tile(I * nz + J, 4); m = len(ce); C = 2 * n + ci * (nz + 1) + cj; R = np.arange(m * SIDES).reshape(SIDES, m)
    rows, cols, vals = [], [], []
    for a, ang in enumerate(q):
        for col, val in ((ce, np.cos(ang) / 2 - s / 2), (n + ce, -np.cos(ang) / 2 - s / 2), (C, np.sin(ang))):
            rows.append(R[a]); cols.append(col); vals.append(np.full(m, val))
        if seek == 'strength': rows.append(R[a]); cols.append(np.full(m, free)); vals.append(np.full(m, -co))
    ub = sp.csr_matrix((np.concatenate(vals), (np.concatenate(rows), np.concatenate(cols))), shape=(m * SIDES, size))
    cost = np.zeros(size)
    if seek == 'load': cost[top:free] = -load.astype(float) / load.sum(); hi[free] = 0
    else: cost[free] = -1 if seek == 'weight' else 1
    unit = c if c > 0 else beside or rho * G * nz * dz                                       # stresses of order one
    if seek == 'weight': pass
    scale = np.full(size, unit); 
    if seek == 'weight': scale[free] = 1.0
    D = sp.diags(scale); z = linprog(cost * scale / (1 if seek == 'weight' else unit), A_ub=ub @ D / unit, b_ub=np.full(m * SIDES, 0 if seek == 'strength' else c * co / unit),
        A_eq=eq @ D / unit * dz, b_eq=np.array(b) / unit * dz, bounds=np.c_[lo / scale, hi / scale], method='highs-ipm', options=dict(time_limit=LIMIT))
    if z.status == 3: return np.inf
    if z.status == 2: return np.nan
    if z.x is None or z.status not in (0,): return None
    return abs(z.fun) * (1 if seek == 'weight' else unit)

def strip(soil, rule, deep, cell, slices, wide=1.6, long=None, beside=0.0):
    rho, mu, c = soil; long = long or max(4 * wide, 3 * deep); nx = round(long / cell); load = (np.arange(nx) + 0.5) * cell < wide / 2
    return solve(np.ones((nx, slices), bool), cell, deep / slices, rho, mu, c, rule, 'load', load, beside=beside)
def cut(mu, rule, cell):
    """Height at which a cut falls, times weight over strength. Ground 1 m high and 2 m long on rock."""
    n = round(1 / cell); live = np.zeros((round(2.25 * n), n), bool); live[:2 * n] = True
    return solve(live, cell, cell, 1000 / G, mu, 1000.0, rule, 'weight')
def heap(slope, rule, n):
    """Strength that loose grains of friction 0.6 would still need to lie at this slope, as a share of weight x height."""
    dz = 1 / n; dx = dz / slope; live = np.array([[j >= i for j in range(n)] for i in range(n)])
    return solve(live, dx, dz, 1000 / G, 0.6, 0.0, rule, 'strength') / 1000

MUD, SAND = (1800, 0.0, 5e3), (1600, 0.6, 0.0)
def job(a):
    t = time.time(); f = dict(strip=strip, cut=cut, heap=heap)[a[0]](*a[1:]); return a, f, time.time() - t
def run(jobs):
    with cf.ProcessPoolExecutor(6) as pool: return {a: (f, t) for a, f, t in pool.map(job, jobs)}
def show(x, of=1): return ' ' * 8 + '-' if x is None else f"{'-' if x is None else 'none' if np.isnan(x) else 'any' if np.isinf(x) else f'{x / of:.2f}':>9}"

if __name__ == '__main__':
    what = sys.argv[1] if len(sys.argv) > 1 else 'all'; J = []
    if what in ('strip', 'all'):
        for soil in (MUD, SAND):
            for deep in (0.8, 1.6, 3.2):
                J += [('strip', soil, 'slices', deep, 0.1, m) for m in (1, 2, 4, 8, 16)] + [('strip', soil, 'volume', deep, c, round(deep / c)) for c in (0.2, 0.1)]
    if what in ('cut', 'all'): J += [('cut', mu, r, c) for mu in (0.0, 0.6) for r in ('slices', 'volume') for c in (0.125, 0.0625, 0.03125)]
    if what in ('heap', 'all'): J += [('heap', s, r, n) for s in (0.4, 0.55, 0.7, 1.0, 2.0) for r in ('slices', 'volume') for n in (8, 16, 32)]
    if what in ('cells', 'all'): J += [('strip', SAND, r, 1.2, c, round(1.2 / c), 1.6, 4.0) for r in ('slices', 'volume') for c in (0.2, 0.1, 0.0666667, 0.05)]
    light = (0.001, 0.6, 0.0)
    if what in ('beside', 'all'): J += [('strip', soil, r, deep, c, round(deep / c), 1.6, 8.0 if soil is light else 5.6, 1e4) for soil, deep in ((light, 1.6), (SAND, 0.8), (SAND, 1.6), (SAND, 3.2)) for r in ('slices', 'volume') for c in (0.4, 0.2, 0.1333333, 0.1) if deep < 3 or c > 0.12] + [('strip', soil, 'slices', deep, 0.1333333, 1, 1.6, 8.0 if soil is light else 5.6, 1e4) for soil, deep in ((light, 1.6), (SAND, 0.8), (SAND, 1.6), (SAND, 3.2))]
    A = run(J); g = lambda *a: show(A.get(a, (None,))[0], a[1][2] or 1e3)
    if what in ('strip', 'all'):
        print("Most mean load on a stiff, rough strip 1.6 m wide. Mud: x strength (exact on deep ground 5.14). Sand, friction 0.6: kPa\n")
        print(f"{'':<16}" + ''.join(f"{m:>9}" for m in (1, 2, 4, 8, 16)) + f"{'vol 0.2':>9}{'vol 0.1':>9}   (slices to a column, 0.1 m wide; volume)")
        for name, soil in (('mud', MUD), ('sand', SAND)):
            for deep in (0.8, 1.6, 3.2):
                print(f"{name + f', {deep} m deep':<16}" + ''.join(g('strip', soil, 'slices', deep, 0.1, m) for m in (1, 2, 4, 8, 16)) + ''.join(g('strip', soil, 'volume', deep, c, round(deep / c)) for c in (0.2, 0.1)))
    if what in ('cells', 'all'):
        print("\nThe same on sand 1.2 m deep, slices as thin as the cells are wide, kPa. Cells 0.2, 0.1, 0.067, 0.05 m\n")
        for r in ('slices', 'volume'): print(f"{r:<8}" + ''.join(g('strip', SAND, r, 1.2, c, round(1.2 / c), 1.6, 4.0) for c in (0.2, 0.1, 0.0666667, 0.05)))
    if what in ('beside', 'all'):
        print("\nSand with 10 kPa of weight on the ground beside the load, kPa. Block, then slices and volume with cells of 0.4, 0.2, 0.133, 0.1 m. Weightless on deep ground is exactly 205\n")
        for name, soil, deep in (('weightless, 1.6 m', light, 1.6), ('sand, 0.8 m', SAND, 0.8), ('sand, 1.6 m', SAND, 1.6), ('sand, 3.2 m', SAND, 3.2)):
            far = 8.0 if soil is light else 5.6; print(f"{name:<18}" + g('strip', soil, 'slices', deep, 0.1333333, 1, 1.6, far, 1e4) + ' |' + ' |'.join(''.join(g('strip', soil, r, deep, c, round(deep / c), 1.6, far, 1e4) for c in (0.4, 0.2, 0.1333333, 0.1)) for r in ('slices', 'volume')))
    if what in ('cut', 'all'):
        print("\nHeight of a cut that just stands, x strength / weight. Known: 3.78 without friction, 6.7 to 6.8 with 0.6; Culmann 4 and 7.06\n")
        for mu in (0.0, 0.6):
            for r in ('slices', 'volume'): print(f"friction {mu}, {r:<8} cells 1/8, 1/16, 1/32: " + ''.join(show(A[('cut', mu, r, c)][0]) for c in (0.125, 0.0625, 0.03125)))
    if what in ('heap', 'all'):
        print("\nStrength that loose grains (friction 0.6) still need at a slope, % of weight x height. Should fall to 0 with finer cells below 0.6, and not above\n")
        for s in (0.4, 0.55, 0.7, 1.0, 2.0):
            for r in ('slices', 'volume'): print(f"slope {s:<5}{r:<8} 8, 16, 32 steps: " + ''.join(show(A[('heap', s, r, n)][0], 0.01) for n in (8, 16, 32)))
    print(f"\nslowest solve {max(t for _, t in A.values()):.0f} s; {sum(v is None for v, _ in A.values())} not finished")

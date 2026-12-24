"""How can an engine tell that a column no longer suffices, while the ground is still at rest?

Random grounds on rock: a slope, bank or cut, sometimes a trench, and loads, sharp or fading. Weight and loads are raised
together until the ground gives way, once as volume (the truth here), once as slices and once as block columns that remember
their sideways stress. At a state below or above that, a column is adequate if it gives the same verdict as volume: stands
or falls. Each sign is a number worked out from the state; above a threshold it calls for a finer form. Thresholds are set
on one half of the grounds so that at most 1 % of the wrong verdicts are missed, and judged on the other half.

usage: py -3 admit.py [number of grounds]
"""
import sys, time, concurrent.futures as cf
import numpy as np, scipy.sparse as sp
from scipy.optimize import linprog
import limit
from limit import solve, G
CELL, WIDE, HIGH, NEVER = 0.2, 40, 12, 50.0      # NEVER: ground that bears this many times its weight and load is taken to bear any

def ground(seed):
    r = np.random.default_rng(seed); x = (np.arange(WIDE) + 0.5) * CELL; base = r.uniform(0.8, 2.4); h = np.full(WIDE, base); kind = r.integers(4)
    if kind: drop = r.uniform(0.2, 1) * (base - 0.2); run = 0 if kind == 3 else r.uniform(0.3, 4); a = r.uniform(2.5, 5); h -= drop * np.clip((x - a) / max(run, 1e-6), 0, 1)
    if r.random() < 0.2: a = r.uniform(1, 6.5); h[(x > a) & (x < a + r.uniform(0.4, 1.2))] *= r.uniform(0.3, 0.8)
    n = np.clip(np.round(h / CELL).astype(int), 1, HIGH); q = np.zeros(WIDE)
    for _ in range(r.integers(3)):
        a, w, fade = r.uniform(0.5, 7.5), r.uniform(0.2, 1.2), r.choice([1e-6, 0.4, 1.2]); q += r.uniform(5, 60) * 1e3 * np.clip(1 - (abs(x - a) - w) / fade, 0, 1)
    return n, q, r.uniform(1500, 2000), r.choice([0, r.uniform(0.2, 0.8)], p=[0.25, 0.75]), r.uniform(1, 12) * 1e3

def block(n, q, rho, mu, c):
    """Weight, as a multiple, at which columns that move as blocks give way (document 15)."""
    N = len(n); h = n * CELL; v = 0.5 * rho * G * h + q; r = mu + np.hypot(1, mu); A, b, E = [], [], []     # unknown: d of each column, shear at each foot, multiple
    for i in range(N):
        for sign, k, room in ((1, r * r - 1, 2 * c * r), (-1, 1 - 1 / r ** 2, 2 * c / r)): row = np.zeros(2 * N); row[i] = sign; row[-1] = -k * v[i]; A.append(row / c); b.append(room / c)
    for i in range(1, N):
        row = np.zeros(2 * N); row[i], row[i - 1] = h[i], -h[i - 1]; row[-1] = h[i] * v[i] - h[i - 1] * v[i - 1]; row[N + i - 1] = CELL; E.append(row / c)
        for sign in (1, -1): row = np.zeros(2 * N); row[N + i - 1] = sign; row[-1] = -mu * (rho * G * (h[i] + h[i - 1]) / 2 + (q[i] + q[i - 1]) / 2); A.append(row / c); b.append(1)
    cost = np.zeros(2 * N); cost[-1] = -1; scale = np.r_[np.full(2 * N - 1, c), 1]
    z = linprog(cost, A_ub=np.array(A) * scale, b_ub=b, A_eq=np.array(E) * scale, b_eq=np.zeros(N - 1), bounds=[(None, None)] * (2 * N - 1) + [(0, NEVER)], method='highs')
    return -z.fun if z.status == 0 else np.nan

def wedge(n, q, rho, mu, c, f):
    """Local form of the slice test, face by face: does the ground on one side need more hold than its neighbour can give?"""
    k = (mu + np.hypot(1, mu)) ** 2; worst = 0.0
    for a, b in ((slice(None, -1), slice(1, None)), (slice(1, None), slice(None, -1))):
        for z in np.arange(HIGH) * CELL + CELL / 2:
            va, vb = [np.where(n[s] * CELL > z, f * (q[s] + rho * G * (n[s] * CELL - z)), -1) for s in (a, b)]
            hold = 2 * c * np.sqrt(k) + np.where(vb >= 0, k * (np.maximum(vb, 0) * k + 2 * c * np.sqrt(k)), 0); worst = max(worst, (va / hold).max())
    return worst

def study(seed):
    limit.LIMIT = 12; n, q, rho, mu, c = ground(seed); live = np.arange(HIGH)[None] >= HIGH - n[:, None]; out = {}
    for name, rule in (('volume', 'volume'), ('slices', 'slices')): out[name] = solve(live, CELL, CELL, rho, mu, c, rule, 'weight', mean=True, press=q, most=NEVER)
    fine = seed % 25 == 0 and solve(np.kron(live, np.ones((2, 2), bool)), CELL / 2, CELL / 2, rho, mu, c, 'volume', 'weight', mean=True, press=np.repeat(q, 2), most=NEVER) or None
    out['block'] = block(n, q, rho, mu, c); states = []
    if any(v is None or not np.isfinite(v) for v in out.values()): return seed, out, fine, None
    end = out['volume'] if out['volume'] < 0.99 * NEVER else 2.0             # where nothing ever gives way: up to about 3 times what is there
    r = np.random.default_rng(seed + 10 ** 6); h = n * CELL; load = q + rho * G * h
    for share in (0.2, 0.35, 0.5, 0.65, 0.8, 0.9, 1.1, 1.3, 1.6):
        f = share * end * r.uniform(0.95, 1.05); foot = np.diff(h * (0.5 * rho * G * h + q)) * f / CELL
        states.append((f / out['volume'], (out['block'] > f) != (out['volume'] > f), out['block'] > f, dict(
            slices=f / out['slices'], wedge=wedge(n, q, rho, mu, c, f), blocks=f / out['block'],
            foot=np.max(abs(foot) / (c + mu * f * (load[1:] + load[:-1]) / 2)), gradient=np.max(abs(np.diff(load))) * f / CELL / (2 * c / 1.0),
            steepness=np.max(abs(np.diff(h))) / CELL, stress=np.max(f * load) / (2 * c * (mu + np.hypot(1, mu))))))
    return seed, out, fine, states

if __name__ == '__main__':
    t = time.time(); many = int(sys.argv[1]) if len(sys.argv) > 1 else 300
    with cf.ProcessPoolExecutor(6) as pool: R = list(pool.map(study, range(many)))
    good = [x for x in R if x[3]]; half = [[s for x in good if x[0] % 2 == k for s in x[3]] for k in (0, 1)]
    L = np.array([[x[1][k] for k in ('volume', 'slices', 'block')] for x in good]); never = L[:, 0] > 0.99 * NEVER
    print(f"{many} grounds, {len(good)} solved in all three forms, {never.sum()} of them never give way; cells {CELL} m")
    ratio = [x[2] / x[1]['volume'] for x in R if x[2] and x[1]['volume'] and x[1]['volume'] < 0.99 * NEVER]; print(f"truth with cells half as wide, {len(ratio)} grounds: {np.mean(ratio):.3f} of it on average, {min(ratio):.2f} to {max(ratio):.2f}")
    for k, name in ((1, 'slices'), (2, 'blocks')): v = L[~never, k] / L[~never, 0]; print(f"{name} / volume: median {np.median(v):.2f}, from {v.min():.2f} to {v.max():.2f}; more than 5 % too strong in {100 * np.mean(v > 1.05):.0f} % of grounds")
    for k, name in ((0, 'to set thresholds'), (1, 'to judge')): h = half[k]; print(f"states {name}: {len(h)}, column wrong in {sum(s[1] for s in h)}, of these {sum(s[1] and s[2] for s in h)} say it stands though it falls")
    print("\nsign, threshold | missed: wrong verdicts not caught, and those that say 'stands' | needless: right verdicts sent on")
    for sign in half[0][0][3]:
        bad = np.sort([s[3][sign] for s in half[0] if s[1]]); cut = bad[int(0.01 * len(bad))] * (1 - 1e-9); test = half[1]
        w = [s for s in test if s[1]]; d = [s for s in w if s[2]]; o = [s for s in test if not s[1]]; m = lambda q: 100 * np.mean([s[3][sign] < cut for s in q]) if q else 0
        print(f"{sign:<10}{cut:7.2f} | {m(w):5.1f} % {m(d):5.1f} % | {100 - m(o):5.0f} %")
    print("\nwith the threshold that theory gives, 1: ")
    for sign in ('slices', 'wedge'):
        test = half[0] + half[1]; w = [s for s in test if s[1]]; d = [s for s in w if s[2]]; o = [s for s in test if not s[1]]; m = lambda q: 100 * np.mean([s[3][sign] < 1 for s in q])
        print(f"{sign:<10}   1.00 | {m(w):5.1f} % {m(d):5.1f} % | {100 - m(o):5.0f} %")
    print(f"\n{time.time() - t:.0f} s")

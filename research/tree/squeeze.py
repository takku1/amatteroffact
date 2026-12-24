"""How many numbers does a field of ground at failure need, written in different ways, for the same error?

The field: mud pressed by a strip until it slides, from research/motion, on 128 x 64 even cells. Three stresses and the lasting
strain, which is history. Ways: coarser even cells; a tree that splits where a cell's mean is too far off (block side 1 or 4);
wavelets (Haar), largest parts kept; and low rank (SVD), the two-dimensional form of tensor compression. Places are counted:
a kept wavelet part or a tree cell costs one number more for its address, a block one for all in it.    usage: py -3 squeeze.py
"""
import os, sys, time
os.environ.setdefault('OPENBLAS_NUM_THREADS', '2')
import numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'motion'))
from ground import Ground, GRAV
W, H, CELL = 128, 64, 1 / 32

def fields():
    g = Ground(np.full(W, CELL), np.full(H, CELL), np.ones((W, H), bool), 1600, 2e7, 1e6, 0.0, 5000.0); x, z = g.x.T; g.p = 1600 * GRAV * g.mid[:, 1]
    g.fixed[(x < 1e-9) | (x > x.max() - 1e-9), 0] = True; g.fixed[z > z.max() - 1e-9] = True; foot = (z < 1e-9) & (x < 0.8 + 1e-9); g.fixed[foot] = True; T = 1.0; n = int(T / g.dt)
    for k in range(n): g.drive[foot, 1] = 0.05 * min(1, 10 * k / n); g.step()
    print(f"mud, {len(g.T)} triangles, {n} steps, load {-g.force()[foot, 1].sum() / 0.8 / 1e3:.1f} kPa")
    q = lambda a: a.reshape(W, H, 4).mean(-1); return {'pressure, weight taken off': q(g.p - 1600 * GRAV * g.mid[:, 1]), 'upright less sideways': q(g.d), 'shear': q(g.t), 'lasting strain': q(g.lasting)}

mean = lambda a, b: a.reshape(a.shape[0] // b, b, a.shape[1] // b, b).mean((1, 3)); wide = lambda a, b: a.repeat(b, 0).repeat(b, 1)
def coarse(f): return [(mean(f, b).size, wide(mean(f, b), b)) for b in (1, 2, 4, 8, 16)]
def tree(f, block):
    out = []
    for tol in np.geomspace(1e-4, 1, 30) * np.abs(f).max():
        got = np.zeros_like(f); cost = 0; todo = [(i, j, 64) for i in (0, 64) for j in (0,)]
        while todo:
            i, j, s = todo.pop(); a = f[i:i + s, j:j + s]; c = max(s // block, 1); b = wide(mean(a, c), c)
            if c == 1 or np.sqrt(((a - b) ** 2).mean()) * s / 64 ** 1 <= tol: got[i:i + s, j:j + s] = b; cost += (s // c) ** 2 + 1
            else: h = s // 2; todo += [(i, j, h), (i + h, j, h), (i, j + h, h), (i + h, j + h, h)]
        out.append((cost, got))
    return out
def haar(f, back=False):
    a = f.copy(); steps = [(W >> k, H >> k) for k in range(6)]; r = np.sqrt(0.5)
    for w, h in (steps[::-1] if back else steps):
        s = a[:w, :h].copy()
        if not back:
            s = np.r_[s[0::2] + s[1::2], s[0::2] - s[1::2]] * r; s = np.c_[s[:, 0::2] + s[:, 1::2], s[:, 0::2] - s[:, 1::2]] * r
        else:
            t = np.empty_like(s); lo, hi = s[:, :h // 2], s[:, h // 2:]; t[:, 0::2], t[:, 1::2] = (lo + hi) * r, (lo - hi) * r; s = np.empty_like(t); lo, hi = t[:w // 2], t[w // 2:]; s[0::2], s[1::2] = (lo + hi) * r, (lo - hi) * r
        a[:w, :h] = s
    return a
def wavelets(f):
    a = haar(f); order = np.argsort(-abs(a.ravel())); out = []
    for k in np.unique(np.geomspace(8, f.size, 60).astype(int)): b = np.zeros(f.size); b[order[:k]] = a.ravel()[order[:k]]; out.append((min(2 * k, f.size), haar(b.reshape(f.shape), True)))
    return out
def rank(f): u, s, v = np.linalg.svd(f, full_matrices=False); return [(r * (W + H), (u[:, :r] * s[:r]) @ v[:r]) for r in range(1, 65)]

if __name__ == '__main__':
    F = fields(); ways = {'coarser even cells': coarse, 'tree, single cells': lambda f: tree(f, 1), 'tree, blocks of 4': lambda f: tree(f, 4), 'wavelets': wavelets, 'low rank': rank}
    assert np.allclose(haar(haar(F['shear']), True), F['shear']); print(f"share of the {W * H} numbers needed for a mean error of 20, 10, 5, 2 % of the field\n")
    for name, f in F.items():
        print(name)
        for way, fn in ways.items():
            pts = [(c, np.sqrt(((g - f) ** 2).mean() / (f ** 2).mean())) for c, g in fn(f)]
            print(f"  {way:<22}" + ''.join(f"{min([100 * c / f.size for c, e in pts if e <= t] or [100]):8.0f} %" for t in (0.2, 0.1, 0.05, 0.02)))

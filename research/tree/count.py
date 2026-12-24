"""How many cells does each way of dividing space need for the same fineness?

One rule for all: a cell may be as wide as `share` x its distance to the edge of the load, but not finer than the finest and
not coarser than the coarsest. The load is 1.6 m wide (a strip in 2D, a square in 3D) on ground 6.4 m wide and 3.2 m deep.
Blocks are divided whole: if any cell in them must be finer, all are. Counts only; no physics and no times.  usage: py -3 count.py
"""
import numpy as np
COARSE = 0.2; SHARE = 0.25

def edge(lo, hi, dim):
    """Shortest distance from boxes to the edge of the load."""
    zed = lo[:, -1]                                            # depth of the top of the box
    far = lambda a, b, c: np.maximum(0, np.maximum(a - c, c - b))
    if dim == 2: return np.min([np.hypot(far(lo[:, 0], hi[:, 0], c), zed) for c in (-0.8, 0.8)], axis=0)
    out = []
    for k in (0, 1):
        o = 1 - k; along = np.maximum(0, np.maximum(lo[:, o] - 0.8, -0.8 - hi[:, o]))
        for c in (-0.8, 0.8): out.append(np.sqrt(far(lo[:, k], hi[:, k], c) ** 2 + along ** 2 + zed ** 2))
    return np.min(out, axis=0)

def tree(dim, finest, block, flat=False):
    """Cells of a tree whose leaves are blocks of block^dim cells; flat: divided sideways only, full depth at one fineness."""
    size = COARSE * block; axes = [np.arange(-3.2, 3.2 - 1e-9, size)] * (dim - 1) + [np.arange(0, 3.2 - 1e-9, size) if not flat else np.array([0.0])]
    lo = np.stack(np.meshgrid(*axes, indexing='ij'), -1).reshape(-1, dim); cell = COARSE; total = 0; boxes = 0
    while len(lo):
        hi = lo + size
        if flat: hi[:, -1] = 3.2
        want = np.clip(SHARE * edge(lo, hi, dim), finest, COARSE); split = cell > want * (1 + 1e-9); keep = (~split).sum(); boxes += keep
        total += keep * (block ** dim if not flat else block ** (dim - 1) * round(3.2 / cell)); lo = lo[split]; size /= 2; cell /= 2
        ways = dim - 1 if flat else dim; shift = np.stack(np.meshgrid(*[[0, size]] * ways, indexing='ij'), -1).reshape(-1, ways)
        if flat: shift = np.c_[shift, np.zeros(len(shift))]
        lo = (lo[:, None] + shift[None]).reshape(-1, dim)
    return total, boxes

def lines(dim, finest):
    """Uneven grid lines running right through, as in the limit studies."""
    def grid(a, b, marks):
        x, n = a, 0
        while x < b - 1e-9: x += np.clip(SHARE * min(abs(x - m) for m in marks), finest, COARSE); n += 1
        return n
    return grid(-3.2, 3.2, (-0.8, 0.8)) ** (dim - 1) * grid(0, 3.2, (0,))

if __name__ == '__main__':
    for dim in (2, 3):
        print(f"\n{dim} dimensions, finest cell, mm" + ''.join(f"{f * 1e3:>16g}" for f in (0.05, 0.025, 0.0125)))
        rows = [('even cells', lambda f: (round(6.4 / f) ** (dim - 1) * round(3.2 / f), 0)), ('uneven lines', lambda f: (lines(dim, f), 0)), ('sideways tree, full depth, 8', lambda f: tree(dim, f, 8, True)),
                *[(f"tree, blocks of {b}^{dim}", lambda f, b=b: tree(dim, f, b)) for b in (1, 2, 4, 8)]]
        for name, fn in rows: print(f"{name:<30}" + ''.join(f"{fn(f)[0]:>16,}" for f in (0.05, 0.025, 0.0125)))

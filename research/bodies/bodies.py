"""Who the matter is, apart from how it moves.

Two ways to keep loose ground in columns, with the same laws (hydrostatic pressure, Coulomb friction at every contact, exact
amounts):

  slots   one moving layer for each material, in a fixed order: today's engine, without its law for uneven loads
  levels  a fixed number of moving layers, whatever they are made of. Their contents are carried along as amounts. Where two of
          them differ in friction their boundary stays on that interface; where they are alike it slides to even thickness

    py -3 bodies.py names [from:to] | grid | order | nearly | tilt

All lengths m, times s. Friction between two layers is that of the weaker one. Friction of a mixture is the mean by amount,
which is an assumption, not a law.
"""
import sys
import numpy as np

G = 9.81
SAME = 0.02       # frictions closer than this make no interface worth keeping; the error is of that size

def ahead(a, axis):  return np.roll(a, -1, axis)
def behind(a, axis): return np.roll(a, 1, axis)

class Ground:
    """`a[layer, material, y, x]` is depth. `mu` and `rho` belong to the materials. Walls all round unless `tilt` is given:
    then the ground is endless and gravity leans by that slope in x."""
    def __init__(self, a, mu, rho, dx=0.25, dt=1 / 120, levels=True, tilt=None, fitted=True):
        self.fitted = fitted
        self.a = a.astype(float); self.mu = np.array(mu); self.rho = np.array(rho); self.dx = dx; self.dt = dt; self.levels = levels; self.tilt = tilt
        self.u = np.zeros((2,) + a.shape[:1] + a.shape[2:])          # u[axis]: along y (0) and x (1), at the face ahead
        self.open = np.ones((2,) + a.shape[2:])
        if tilt is None: self.open[0, -1] = 0; self.open[1, :, -1] = 0
        if levels: self.level()

    def level(self):
        """Moves the boundaries, and gives each layer what now lies in it. Amounts and momentum go where their height says."""
        n = len(self.a); h = self.a.sum(1); z = np.concatenate([np.zeros((1,) + h.shape[1:]), np.cumsum(h, 0)]); top = z[-1]; new = np.zeros_like(self.a); to = z.copy()
        mu = np.einsum('lcyx,c->lyx', self.a, self.mu) / np.maximum(h, 1e-30)
        for i in range(1, n):
            alike = np.where((h[i] < 1e-6) | (h[i - 1] < 1e-6), 1.0, np.clip(2 - abs(mu[i] - mu[i - 1]) / SAME, 0, 1)) if self.fitted else 1.0
            to[i] = z[i] + alike * (top * i / n - z[i])
        to = np.maximum.accumulate(to, 0)
        for i in range(n):
            for j in range(n):
                new[i] += self.a[j] * (np.clip(np.minimum(z[j + 1], to[i + 1]) - np.maximum(z[j], to[i]), 0, None) / np.maximum(h[j], 1e-30))
        u = np.zeros_like(self.u)
        for ax in (0, 1):
            y = 0.5 * (z + ahead(z, ax + 1)); t = 0.5 * (to + ahead(to, ax + 1))
            for i in range(n):
                p = m = 0.0
                for j in range(n): w = np.clip(np.minimum(y[j + 1], t[i + 1]) - np.maximum(y[j], t[i]), 0, None); p = p + w * self.u[ax, j]; m = m + w
                u[ax, i] = np.where(m > 1e-12, p / np.maximum(m, 1e-300), 0)
        # Rounding of the overlaps must not touch the amounts.
        self.a = new * np.where(new.sum(0) > 0, self.a.sum(0) / np.maximum(new.sum(0), 1e-300), 0); self.u = u

    def step(self):
        a, u, dt, dx = self.a, self.u, self.dt, self.dx; n = len(a); h = a.sum(1); mass = np.einsum('lcyx,c->lyx', a, self.rho)
        mu = np.einsum('lcyx,c->lyx', a, self.mu) / np.maximum(h, 1e-30); z = np.cumsum(h, 0); over = np.cumsum(mass[::-1], 0)[::-1]
        free = np.zeros_like(u); lean = [0.0, self.tilt or 0.0]
        for ax in (0, 1):
            s = ax + 1; m = 0.5 * (mass + ahead(mass, s)); d = 0.5 * (h + ahead(h, s))
            push = d * (ahead(over - mass, s) - (over - mass)) + m * (ahead(z, s) - z)
            c = u[ax]; other = u[1 - ax]; o = 2 - ax
            v = 0.25 * (other + ahead(other, s) + behind(other, o) + ahead(behind(other, o), s))
            slope = np.where(c > 0, c - behind(c, s), ahead(c, s) - c) * c + np.where(v > 0, c - behind(c, o), ahead(c, o) - c) * v
            free[ax] = np.where(m > 1e-9, c - dt * (G * push / np.maximum(m, 1e-9) / dx + slope / dx - G * lean[ax]), 0) * self.open[ax]
        new = np.zeros_like(u)
        for ax in (0, 1):
            s = ax + 1; o = 2 - ax; other = free[1 - ax]; m = np.maximum(0.5 * (mass + ahead(mass, s)), 0)
            v = np.stack([free[ax], 0.25 * (other + ahead(other, s) + behind(other, o) + ahead(behind(other, o), s))])
            grip = np.where(h + ahead(h, s) > 0, (mu * h + ahead(mu * h, s)) / np.maximum(h + ahead(h, s), 1e-30), 9.0)
            load = 0.5 * (over + ahead(over, s)) * G * dt; there = m > 1e-9
            on = there.any(0); new[ax][:, on] = self.rub(v[:, :, on], m[:, on], grip[:, on], load[:, on], there[:, on])[0]; new[ax] *= self.open[ax]
        # How much may leave each layer of each column.
        out = np.zeros_like(h)
        for ax in (0, 1): out += np.maximum(new[ax], 0) + np.maximum(-behind(new[ax], ax + 1), 0)
        keep = np.minimum(1, 0.999 / np.maximum(out * dt / dx, 1e-30)); b = a.copy()
        for ax in (0, 1):
            s = ax + 1; go = np.maximum(new[ax], 0) * dt / dx * keep; come = np.maximum(-new[ax], 0) * dt / dx * ahead(keep, s)
            f = a * go[:, None] - ahead(a, s + 1) * come[:, None]; b += behind(f, s + 1) - f
        self.a = b; self.u = new
        if self.levels and n > 1: self.level()

    @staticmethod
    def rub(v, m, grip, load, there):
        """Impulses at the contacts of a stack, from the ground up: each at most friction times load, and what it takes to stop
        the slip if that is less. Empty layers pass everything on."""
        n = len(m); jet = np.zeros((2, n) + m.shape[1:]); v = v.copy(); w = np.where(there, 1 / np.maximum(m, 1e-9), 0)
        for sweep in range(1 if n == 1 else 60 * n):
            old = v[0].copy()
            for l in (range(n) if sweep % 2 == 0 else reversed(range(n))):
                # The next layer below that is there.
                below = np.full(m.shape[1:], -1); g = grip[l].copy()
                for k in range(l): below = np.where(there[k], k, below)
                idx = np.maximum(below, 0)[None]; has = below >= 0
                g = np.where(has, np.minimum(g, np.take_along_axis(grip, idx, 0)[0]), g); wb = np.where(has, np.take_along_axis(w, idx, 0)[0], 0)
                vb = np.where(has, np.stack([np.take_along_axis(v[c], idx, 0)[0] for c in (0, 1)]), 0)
                want = jet[:, l] - (v[:, l] - vb) / np.maximum(w[l] + wb, 1e-30); size = np.hypot(*want); want = want * np.minimum(1, g * load[l] / np.maximum(size, 1e-30)) * there[l]
                d = want - jet[:, l]; jet[:, l] = want; v[:, l] += d * w[l]
                for c in (0, 1): np.put_along_axis(v[c], idx, np.take_along_axis(v[c], idx, 0) - (d[c] * wb)[None], 0)
            if abs(v[0] - old).max(initial=0) < 1e-7: break
        return v

    def top(self): return self.a.sum((0, 1))

def block(n=64, half=8, deep=2.0):
    y, x = np.mgrid[0:n, 0:n]; return x, y, np.where((abs(x - n / 2 + .5) < half) & (abs(y - n / 2 + .5) < half), deep, 0.0)

def fall(a, mu, levels, steps=600, rho=None):
    g = Ground(a, mu, rho or [1600.0] * a.shape[1], levels=levels); before = a.sum((0, 2, 3))
    for _ in range(steps): g.step()
    assert np.allclose(g.a.sum((0, 2, 3)), before, rtol=1e-11), "an amount changed"; assert g.a.min() > -1e-12
    return g

def lay(first, h, kind, n):
    """One column of `h`, of which the share `first` is the first material: in a layer each, or in `n` even layers."""
    two = np.stack([first * h, (1 - first) * h])
    if kind == "slots": a = np.zeros((2, 2) + h.shape); a[0, 0] = two[0]; a[1, 1] = two[1]; return a
    return np.repeat(two[None] / n, n, 0)

def stacked(low, high, h, n):
    """`low` metres-share of the first material under the second, cut into n even layers."""
    a = np.zeros((n, 2) + h.shape)
    for i in range(n): part = np.clip(low * n - i, 0, 1); a[i, 0] = h / n * part; a[i, 1] = h / n * (1 - part)
    return a

def fit(shares, mu, n):
    """Cuts a column, given as even slices from the ground up, into n layers that differ least within themselves."""
    from itertools import combinations
    shares = np.array(shares, float); f = shares @ np.array(mu); k = len(f)
    def bad(c): e = (0,) + c + (k,); return sum(((f[a:b] - f[a:b].mean()) ** 2).sum() + 1e-6 * (b - a) ** 2 for a, b in zip(e, e[1:]))
    e = (0,) + min(combinations(range(1, k), n - 1), key=bad) + (k,); return np.array([shares[a:b].sum(0) / k for a, b in zip(e, e[1:])])

def apart(a, b): return 50 * abs(a - b).sum() / b.sum()
def reach(h):
    n = len(h); y, x = np.mgrid[0:n, 0:n]; return (np.hypot(x - n / 2 + .5, y - n / 2 + .5)[h > 0.02]).max() * 0.25

def names(which=None):
    """The amounts, the heights and the speeds must be those of one sand, whatever the two parts are called and wherever they lie."""
    x, y, h = block(48, deep=2.0); rng = np.random.default_rng(1); up = lambda share: np.array(share, float)[:, None, None]
    ways = {"side by side": x < 24, "stripes 4 wide": x // 4 % 2, "stripes 2 wide": x // 2 % 2, "stripes 1 wide": x % 2, "slanted stripes": (x + y) // 2 % 2, "chequered 4": (x // 4 + y // 4) % 2, "chequered 2": (x // 2 + y // 2) % 2, "chequered 1": (x + y) % 2, "at random": rng.integers(0, 2, h.shape),
        "a trace, 1 in 1000": np.full(h.shape, .001), "one on the other": up([1, .5, 0]), "in turns, A B A": up([1, 0, 1]), "in turns, by column": np.stack([(x + y + l) % 2 for l in range(3)])}
    keys = list(ways)[slice(*map(int, which.split(":")))] if which else list(ways)
    if not which or which.startswith("0"): print("One sand under two names, 5 s. Share of it that lies elsewhere than as one sand, %%, and largest difference in speed, m/s:\n%-22s %16s %20s %20s" % ("", "slots", "1 level", "3 levels"))
    one = {n: fall(np.repeat(h[None, None] / n, n, 0), [0.6], True) for n in (1, 3)}
    def told(g, o): return "%8.1e %8.1e" % (apart(g.top(), o.top()), abs(g.u - o.u).max())
    for name in keys:
        w = np.broadcast_to(np.asarray(ways[name], float), (3,) + h.shape); flat = np.asarray(ways[name]).ndim == 2; r = ["     cannot say", "     cannot say"]
        if flat or name == "one on the other":
            m = w.mean(0); s = np.zeros((2, 2) + h.shape); s[0, 0] = m * h; s[1, 1] = (1 - m) * h; r[0] = "%16.2f" % apart(fall(s, [.6, .6], False).top(), one[1].top())
        r[1] = told(fall(lay(w.mean(0), h, "levels", 1), [.6, .6], True), one[1])
        print("%-22s %16s %20s %20s" % (name, *r, told(fall(np.stack([w, 1 - w], 1) * h / 3, [.6, .6], True), one[3])), flush=True)

def grid():
    print("One sand, more and more levels:"); x, y, h = block(48); last = None
    for n in (1, 2, 3, 4, 6, 8):
        t = fall(np.repeat(h[None, None] / n, n, 0), [0.6], True, 600).top(); print("  %d: reach %.2f m, top %.3f m%s" % (n, reach(t), t.max(), "" if last is None else ", %.2f%% elsewhere than with fewer" % apart(t, last)), flush=True); last = t

def order(least=1, most=4):
    print("Sand of friction 0.6 and slippery grains of 0.3, half each. Reach and height, m:"); x, y, h = block(48)
    for name, mu in (("slippery below", [0.3, 0.6]), ("slippery on top", [0.6, 0.3])):
        s = np.zeros((2, 2) + h.shape); s[0, 0] = h / 2; s[1, 1] = h / 2; sharp = fall(s, mu, False, 600).top(); print("  %-16s slots, exact order   %.2f %.3f" % (name, reach(sharp), sharp.max()))
        for n in range(int(least), int(most) + 1):
            for fitted in ((True, False) if n > 1 else (True,)):
                g = Ground(fit([[1, 0]] * 6 + [[0, 1]] * 6, mu, n)[..., None, None] * h if fitted else stacked(.5, 0, h, n), mu, [1600.0] * 2, fitted=fitted)
                for _ in range(600): g.step()
                t = g.top(); print("  %-16s %d levels %-9s  %.2f %.3f  %.1f%% elsewhere than exact" % (name, n, "fitted" if fitted else "even", reach(t), t.max(), apart(t, sharp)), flush=True)

def nearly():
    """The answer must follow the properties smoothly: almost the same sand is almost one sand."""
    x, y, h = block(48); way = ((x + y) % 2).astype(float); one = fall(h[None, None], [0.6], True, 600).top(); three = fall(np.repeat(h[None, None] / 3, 3, 0), [0.6], True, 600).top()
    print("Chequered, second friction a little less than 0.6. % that lies elsewhere than in one sand of 0.6: slots, 1 level, 3 levels")
    for d in (0.0, 0.001, 0.01, 0.05, 0.1): print("  %.3f less: %6.2f %8.3f %8.3f" % (d, apart(fall(lay(way, h, "slots", 0), [.6, .6 - d], False, 600).top(), one), apart(fall(lay(way, h, "levels", 1), [.6, .6 - d], True, 600).top(), one), apart(fall(lay(way, h, "levels", 3), [.6, .6 - d], True, 600).top(), three)), flush=True)

def tilt():
    """An endless slope has an exact answer: matter slides over the lowest contact whose friction is less than the slope."""
    slope = 0.45; A, B, W = [1, 0], [0, 1], [0, 1]; print("Endless slope of 0.45, 2 m deep, after 0.5 s. Speed at the bottom and at the top, m/s:")
    for name, mu, col in (("0.6 under 0.3", [.6, .3], [A] * 6 + [B] * 6), ("0.3 under 0.6", [.3, .6], [A] * 6 + [B] * 6), ("thin weak seam in the middle", [.6, .2], [A] * 6 + [W] + [A] * 5), ("weak seams at 1/4, 1/2, 3/4", [.6, .2], [A, A, W] * 4)):
        low = np.array(col) @ np.array(mu); slip = np.flatnonzero(low < slope); up = 0.5 * G * (slope - low[slip].min()); print("  %-29s exact %.2f %.2f" % (name, up if slip[0] == 0 else 0, up), end="")
        for n in (1, 2, 3, 4):
            g = Ground(fit(col, mu, n)[..., None, None] * np.full((2, 4), 2.0), mu, [1600.0] * 2, tilt=slope)
            for _ in range(60): g.step()
            u = g.u[1, :, 0, 0]; print(" | %d: %.2f %.2f" % (n, u[0], u[-1]), end="")
        print()

if __name__ == "__main__": {f.__name__: f for f in (names, grid, order, nearly, tilt)}[sys.argv[1]](*sys.argv[2:])

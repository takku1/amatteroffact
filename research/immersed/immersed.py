"""One law for all matter, with a body inside it: material points on a grid (MLS-MPM, APIC), 2-D, 1 m thick.

Every point keeps its mass, place, velocity, how much it is compressed, and its shear stress. Nothing asks what a material is
called: density, stiffness, strength, friction and viscosity are numbers, and water is what is left when three of them are 0.
The body has its own field of speeds on the grid. Where the two meet they may not run into each other; what one gains the other loses.

  py -3 immersed.py float | trapped | bury | all
"""
import sys, time
import numpy as np

DX, G = 0.1, 9.81
SOUND = 40.0                                   # m/s. Softer than nature, so that steps can be longer. Compression stays under 2%
#            density strength friction viscosity shear stiffness / bulk
MATTER = dict(water=(1000., 0., 0., 1e-3, 0.3), mercury=(13534., 0., 0., 1.5e-3, 0.3), oil=(900., 0., 0., 0.1, 0.3), honey=(1400., 0., 0., 10., 0.3),
              mud=(1800., 200., 0., 50., 0.3), clay=(1800., 5000., 0., 50., 0.3), sand=(1600., 0., 0.6, 0., 0.3))

class World:
    def __init__(s, wide=4.0, high=4.0):
        s.nx, s.ny = int(wide / DX) + 7, int(high / DX) + 7; s.org = 3 * DX; s.wide = wide   # three cells of margin
        s.x = np.zeros((0, 2)); s.v = np.zeros((0, 2)); s.C = np.zeros((0, 2, 2)); s.J = np.zeros(0); s.S = np.zeros((0, 3)); s.num = np.zeros((0, 5))
        s.m = np.zeros(0); s.body = None; s.t = 0.0; s.dt = 0.25 * DX / SOUND
    def fill(s, name, x0, x1, y0, y1, but=None):
        h = DX / 2; a, b = np.meshgrid(np.arange(x0 + h / 2, x1, h), np.arange(y0 + h / 2, y1, h)); x = np.c_[a.ravel(), b.ravel()]
        if but is not None: x = x[~((x[:, 0] > but[0]) & (x[:, 0] < but[1]) & (x[:, 1] > but[2]) & (x[:, 1] < but[3]))]
        n = len(x); rho = MATTER[name][0]; J = 1 - rho * G * (y1 - x[:, 1]) / (rho * SOUND**2)       # pressed by what lies above
        for k, new in dict(x=x, v=np.zeros((n, 2)), C=np.zeros((n, 2, 2)), J=J, S=np.zeros((n, 3)), num=np.tile(MATTER[name], (n, 1)), m=np.full(n, rho * h * h)).items(): setattr(s, k, np.concatenate([getattr(s, k), new]))
    def put(s, x0, x1, y0, y1, rho):
        h = DX / 2; a, b = np.meshgrid(np.arange(x0 + h / 2, x1, h), np.arange(y0 + h / 2, y1, h)); r = np.c_[a.ravel(), b.ravel()]; c = r.mean(0); r = r - c
        M = rho * (x1 - x0) * (y1 - y0); s.body = dict(c=c, r=r, m=M / len(r), M=M, I=M * ((x1 - x0)**2 + (y1 - y0)**2) / 12, v=np.zeros(2), w=0.0, a=0.0, high=y1 - y0, wide=x1 - x0, mu=0.5, push=np.zeros(2))
    def spread(s, x):
        g = (x + s.org) / DX; i = np.floor(g - 0.5).astype(int); f = g - i; w = np.stack([0.5 * (1.5 - f)**2, 0.75 - (f - 1)**2, 0.5 * (f - 0.5)**2], 1)
        a, b = np.meshgrid(range(3), range(3), indexing='ij'); a, b = a.ravel(), b.ravel()
        W = w[:, a, 0] * w[:, b, 1]; I = (i[:, :1] + a) * s.ny + i[:, 1:] + b; D = np.stack([(a - f[:, :1]) * DX, (b - f[:, 1:]) * DX], 2)
        return W, I, D
    def step(s):
        dt, N = s.dt, s.nx * s.ny; rho, c, mu, eta, sg = s.num.T; K = rho * SOUND**2; Gs = sg * K; vol = s.m / rho * s.J
        # --- the law: pressure from compression; shear is elastic up to strength + friction x pressure, and beyond that runs at its viscosity
        E = 0.5 * (s.C + s.C.transpose(0, 2, 1)); spin = 0.5 * (s.C[:, 0, 1] - s.C[:, 1, 0]); tr = E[:, 0, 0] + E[:, 1, 1]
        s.J *= 1 + dt * tr; P = np.maximum(K * (1 / s.J - 1), 0.0)
        a, b, d = s.S.T; xx = a + dt * (2 * Gs * (E[:, 0, 0] - tr / 3) + 2 * spin * d); yy = b + dt * (2 * Gs * (E[:, 1, 1] - tr / 3) - 2 * spin * d); xy = d + dt * (2 * Gs * E[:, 0, 1] + spin * (b - a))
        size = np.sqrt(0.5 * (xx**2 + yy**2 + (xx + yy)**2) + xy**2); most = c + mu * P; over = np.maximum(size - most, 0)
        k = np.where(size > 1e-12, (np.minimum(size, most) + over * eta / (eta + Gs * dt)) / np.maximum(size, 1e-12), 0.0); s.S = np.c_[xx, yy, xy] * k[:, None]
        # --- matter to grid
        W, I, D = s.spread(s.x); f = -vol * 4 / DX**2 * dt; T = np.empty((len(P), 2, 2)); T[:, 0, 0] = s.S[:, 0] - P; T[:, 1, 1] = s.S[:, 1] - P; T[:, 0, 1] = T[:, 1, 0] = s.S[:, 2]
        A = f[:, None, None] * T + s.m[:, None, None] * s.C; J = I.ravel(); mW = s.m[:, None] * W
        gm = np.bincount(J, mW.ravel(), N); mom = mW[:, :, None] * s.v[:, None] + W[:, :, None] * np.einsum('pij,pnj->pni', A, D)
        gv = np.stack([np.bincount(J, mom[:, :, i].ravel(), N) for i in (0, 1)], 1); on = gm > 1e-9; gv[on] /= gm[on, None]; gv[:, 1] -= dt * G * on
        ix, iy = np.divmod(np.arange(N), s.ny); left, right, low = ix <= 3, ix >= s.nx - 4, iy <= 3
        # --- the body, as a field of its own
        q = s.body
        if q:
            q['v'] = q['v'] + dt * (np.array([0, -G]) + q['push'] / q['M']); co, si = np.cos(q['a']), np.sin(q['a']); r = q['r'] @ np.array([[co, si], [-si, co]]); bx = q['c'] + r
            BW, BI, BD = s.spread(bx); BJ = BI.ravel(); bm = np.bincount(BJ, (q['m'] * BW).ravel(), N)
            node = np.c_[ix * DX - s.org, iy * DX - s.org] - q['c']; n = np.stack([np.bincount(BJ, (BW * BD[:, :, i]).ravel(), N) for i in (0, 1)], 1); n = n / np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]   # out of the body
            both = np.flatnonzero((bm > 1e-3 * q['m']) & on)
            for _ in range(4):                                      # a few rounds, because the body is one piece
                bv = q['v'] + q['w'] * np.c_[-node[both, 1], node[both, 0]]; rel = gv[both] - bv; un = (rel * n[both]).sum(1); hit = un < 0; e = both[hit]
                if not len(e): break
                nn = n[e]; arm = node[e]; mb = bm[e]; mg = gm[e]; red = mb * mg / (mb + mg); jn = -red * un[hit]; tang = rel[hit] - un[hit, None] * nn; ts = np.linalg.norm(tang, axis=1); wall = q['mu'] * rough[e] if (rough := s.rough(I, W, N)) is not None else 0
                jt = -tang / np.maximum(ts, 1e-12)[:, None] * np.minimum(red * ts, wall * jn)[:, None]; imp = jn[:, None] * nn + jt
                gv[e] += imp / mg[:, None]; tot = -imp.sum(0); q['v'] = q['v'] + tot / q['M']; q['w'] -= (arm[:, 0] * imp[:, 1] - arm[:, 1] * imp[:, 0]).sum() / q['I']
        gv[left & (gv[:, 0] < 0), 0] = 0; gv[right & (gv[:, 0] > 0), 0] = 0; gv[low & (gv[:, 1] < 0), 1] = 0
        rub = s.rough(I, W, N); gv[low, 0] *= 1 - np.minimum(rub[low], 1)      # matter with friction or strength holds the floor
        # --- grid to matter
        V = gv[I]; s.v = (W[:, :, None] * V).sum(1); s.C = 4 / DX**2 * np.einsum('pn,pni,pnj->pij', W, V, D); s.x = s.x + dt * s.v
        s.x[:, 0] = np.clip(s.x[:, 0], 1e-3, s.wide - 1e-3); s.x[:, 1] = np.maximum(s.x[:, 1], 1e-3)
        if q:
            q['c'] = q['c'] + dt * q['v']; q['a'] += dt * q['w']; low_by = (q['r'] @ np.array([[co, si], [-si, co]]))[:, 1].min() + q['c'][1] - DX / 4
            if low_by < 0: q['c'][1] -= low_by; q['v'][1] = max(q['v'][1], 0)
        s.t += dt
    def rough(s, I, W, N):
        g = (s.num[:, 1] > 0) | (s.num[:, 2] > 0); return np.bincount(I.ravel(), (W * g[:, None]).ravel(), N) / np.maximum(np.bincount(I.ravel(), W.ravel(), N), 1e-12)
    def run(s, secs):
        for _ in range(int(round(secs / s.dt))): s.step()

def drafts():
    print('A block 0.8 m wide and 0.6 m high set on 2 m of matter. How deep its underside ends, against Archimedes\n  matter    body kg/m3   ends at m   exact m   tilt')
    for name, rho in (('water', 500), ('water', 900), ('oil', 500), ('mercury', 5000), ('mercury', 7850), ('honey', 700), ('mud', 900), ('clay', 900), ('sand', 900), ('sand', 2600), ('water', 2600)):
        w = World(); w.fill(name, 0, 4, 0, 2); w.put(1.6, 2.4, 2.0, 2.6, rho); w.run(6); d = []
        for _ in range(20): w.run(0.1); d.append(2.0 - (w.body['c'][1] - 0.3))
        r = MATTER[name][0]; sub = min(rho / r, 1) * 0.6; want = f'{sub - 0.8 * sub / 4:8.3f}' if MATTER[name][1] == MATTER[name][2] == 0 and rho < r else '       -'
        print(f'  {name:9} {rho:8}  {np.mean(d):9.3f}  {want}  {w.body["a"]:6.2f}', flush=True)
def trapped():
    print('The same light block (500 kg/m3) with its middle 1.2 m deep in 2 m of matter, let go. Height of its middle, m\n  matter     0 s    1 s    2 s    4 s    6 s')
    for name in ('water', 'mercury', 'oil', 'honey', 'mud', 'clay', 'sand'):
        w = World(); w.fill(name, 0, 4, 0, 2, (1.7, 2.3, 0.5, 1.1)); w.put(1.7, 2.3, 0.5, 1.1, 500); row = [0.8]
        for t in (1, 1, 2, 2): w.run(t); row.append(w.body['c'][1])
        print(f'  {name:8}' + ''.join(f'{v:7.2f}' for v in row), flush=True)
def bury():
    print('A block (1000 kg/m3) lies on 0.5 m of matter; a pile of the same matter 2 m high beside it is let go. After 5 s:\n  matter   block moved m   its middle m   matter over it m   then pulled up with twice its weight for 1 s: rises m')
    for name in ('water', 'mud', 'sand'):
        w = World(); w.fill(name, 0, 4, 0, 0.5); w.fill(name, 0, 1.7, 0.5, 2.8); w.put(1.8, 2.4, 0.5, 0.9, 1000); w.run(5); q = w.body; c = q['c'].copy()
        over = w.x[(abs(w.x[:, 0] - c[0]) < 0.25) & (w.x[:, 1] > c[1])]; top = over[:, 1].max() - c[1] - 0.2 if len(over) else 0.0
        q['push'] = np.array([0, 2 * q['M'] * G]); w.run(1); print(f'  {name:6} {c[0] - 2.1:12.2f} {c[1]:14.2f} {max(top, 0):16.2f} {w.body["c"][1] - c[1]:26.2f}', flush=True)
if __name__ == '__main__':
    what = sys.argv[1] if len(sys.argv) > 1 else 'all'; t = time.time()
    for k, f in dict(float=drafts, trapped=trapped, bury=bury).items():
        if what in (k, 'all'): f()
    print(f'({time.time() - t:.0f} s)')

"""Does strength that grows with the speed of shearing make the sand law sound, and at what size does that help?

Ground yields as in ground.py, but shear beyond the strength drives lasting strain at a finite speed: excess = eta x rate. For
sand eta follows from the friction law of Jop, Forterre and Pouliquen (2006): mu(I) = m1 + (m2 - m1) / (I0 / I + 1), with
I = 2 d rate / sqrt(p / rho_grain); glass beads: m1 = tan 20.9, m2 = tan 32.76, I0 = 0.279. Small waves on ground that yields
grow at the rate found here, for each wavelength, in the worst direction. No widening.      usage: py -3 rate.py
"""
import numpy as np
K, G, RHO, MU, GRAIN = 1e7, 4e6, 1600.0, 0.6, 2500.0
back = np.array([[1, 1, 0], [1, -1, 0], [0, 0, 1.0]]); M = np.array([[1, 1, 0], [1, -1, 0], [0, 0, 1.0]]); E = np.diag([K, G, G])
s = MU / np.hypot(1, MU); n = np.array([-s, 1, 0.0]); m = np.array([0, 1, 0.0])
def eta(p, d, rate):
    m1, m2, I0 = np.tan(np.radians(20.9)), np.tan(np.radians(32.76)), 0.279; a = 2 * d / np.sqrt(p / GRAIN); I = a * rate; return p * (m2 - m1) * I0 / (I0 + I) ** 2 * a
def growth(length, visc):
    """Fastest growth, 1/s. Unknown: speeds (2) and stresses p, d, t. Stress rate = E (strain rate - m n.stress / visc)."""
    k = 2 * np.pi / length; best = 0
    for a in np.radians(np.arange(0, 180, 1.0)):
        c, z = np.cos(a), np.sin(a); B = 1j * k * np.array([[c, 0], [0, z], [z, c]]); D = 1j * k * np.array([[c, 0, z], [0, z, c]]) @ back
        A = np.block([[np.zeros((2, 2)), D / RHO], [E @ M @ B, -np.outer(E @ m, n) / visc]])
        best = max(best, np.linalg.eigvals(A).real.max())
    return best
if __name__ == '__main__':
    print("grains 1 mm. Fastest growth of a wave, 1/s, by its length\n"); L = (1.0, 0.1, 0.01, 1e-3, 1e-4)
    print(f"{'':<44}" + ''.join(f"{l * 1e3:>10g} mm" for l in L)); print(f"{'no rate in the law':<44}" + ''.join(f"{growth(l, 1e-6):>13.3g}" for l in L))
    for p in (1e4, 1e5):
        for rate in (0.01, 1.0, 100.0): v = eta(p, 1e-3, rate); print(f"{f'{p / 1e3:g} kPa, {rate:g}/s: eta {v:.3g} Pa s, width {v / np.sqrt(G * RHO) * 1e3:.2g} mm':<44}" + ''.join(f"{growth(l, v):>13.3g}" for l in L))
    for v in (1e3, 1e4, 1e5): print(f"{f'eta {v:g} Pa s, chosen: width {v / np.sqrt(G * RHO) * 1e3:.3g} mm':<44}" + ''.join(f"{growth(l, v):>13.3g}" for l in L))

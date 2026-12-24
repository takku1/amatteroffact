"""Do small waves in ground that is yielding stay small? For each direction of a plane wave the two wave speeds squared are the
eigenvalues of the acoustic matrix of the law, divided by density. Real and positive: waves travel. Negative: a shear band
grows. Complex: waves grow while they swing (flutter, a word of Rice, 1977). usage: py -3 waves.py
"""
import numpy as np
def look(mu, widen, K=1e7, G=4e6, rho=1600):
    s, w = mu / np.hypot(1, mu), widen / np.hypot(1, widen); band = growth = share = 0; E = np.diag([K, G, G]); M = [1, 1, 0], [1, -1, 0], [0, 0, 1]; M = np.array(M, float)     # (p, d, t) from strains (x, z, shear)
    n = np.array([-s, 1, 0.0]); m = np.array([-w, 1, 0.0]); D = E - np.outer(E @ m, n @ E) / (n @ E @ m); back = np.array([[1, 1, 0], [1, -1, 0], [0, 0, 1.0]]); C = back @ D @ M          # stress x, z, shear; push along x
    worst = 0; low = 1e9; swing = 0; A = np.radians(np.arange(0, 180, 0.25))
    for a in A:
        k = np.array([[np.cos(a), 0, np.sin(a)], [0, np.sin(a), np.cos(a)]]); e = np.linalg.eigvals(k @ C @ k.T) / rho; low = min(low, e.real.min()); c = np.sqrt(e.astype(complex)); worst = max(worst, abs(c.imag).max()); swing += abs(e.imag).max() > 1e-6 * abs(e).max()
    return low / (G / rho), worst / np.sqrt(G / rho), swing / len(A)
if __name__ == '__main__':
    print("friction, widening | least wave speed squared, of shear waves | growth: e-folds per wavelength/2pi at shear speed | share of directions that swing and grow")
    for mu in (0.0, 0.6):
        for w in (0.0, 0.1, 0.2, 0.3, 0.45, 0.6):
            if w <= mu: a, b, c = look(mu, w); print(f"{mu:.1f}  {w:.2f} | {a:7.3f} | {b:7.4f} | {100 * c:4.0f} %")

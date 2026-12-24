import sys, numpy as np, immersed as m
k = sys.argv[1]
if k == 'sand':
    w = m.World(); w.fill('sand', 0, 4, 0, 2, (1.7, 2.3, 0.5, 1.1)); w.put(1.7, 2.3, 0.5, 1.1, 500); row = [0.8]
    for t in (1, 1, 2, 2): w.run(t); row.append(w.body['c'][1])
    print('  sand    ' + ''.join(f'{v:7.2f}' for v in row))
else:
    name, rho, m.DX = sys.argv[2], float(sys.argv[3]), float(sys.argv[4]); w = m.World(); w.fill(name, 0, 4, 0, 2); w.put(1.6, 2.4, 2.0, 2.6, rho); w.run(4 if m.DX < 0.1 else 6); d = []
    for _ in range(10): w.run(0.1); d.append(2.0 - (w.body['c'][1] - 0.3))
    r = m.MATTER[name][0]; sub = min(rho / r, 1) * 0.6; print(f'  {name:9} {rho:6.0f} cell {m.DX:5.3f}  ends {np.mean(d):6.3f}  exact {sub * 0.8 if rho < r and m.MATTER[name][1] == m.MATTER[name][2] == 0 else float("nan"):6.3f}')

# Verification (25 Dec 2026)

`cargo test` in `Z:\matterbaby`: 67 passed (atlas 3 + campaignA 4 + conservation 5 + contract 10 + cross_oracle 4 + fixes 11 + full3d 2 + generalized_rules 1 + honesty 5 + mpm_promoted 1 + oracle3d 5 + oracle_check 2 + research_fixtures 5 + research_fixtures_legacy 5 + trajectory 4), 0 failed. Full 3D.

Validation cycle: receiving-mass fluid reaction (all cells, Δv=-wJ/m_i), submerged-depth buoyancy (actual overlap), penalty-only floor (no snap), correct Coulomb cone (min(t, μλ/m)), angular impulse without extra dt, phase from Edit, arbitrary gravity vector. Campaign A: analytical free fall, zero-g momentum, rotated gravity, friction cone.

PROMOTION red rows still honest (F1-F5 mechanisms missing). Branches: archive-gpu-engine preserved; GPU 93 + atlas 73 stay read-only, not re-run.

```
test result: ok. 67 passed; 0 failed
```

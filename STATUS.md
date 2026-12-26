# Current status

The CPU reference advances persistent matter points and derives spatial queries. Explicit rigid-plane contact and grid-aligned liquid boxes are separate boundary models. The narrow equilibrium result is recorded in [verification](VERIFICATION.md). Read [promotion decisions](PROMOTION.md) before using historical claims.

## Unresolved work

- Point and material-handle conservation checks cover selected trajectories. No elemental chemistry or complete energy and boundary-work budget exists.
- Projection assumes full liquid cells. Point scatter and resampling dissipate motion. Dynamic interfaces, deformation-aware geometry, dynamic fluid traction beyond Archimedes buoyancy, arbitrary contact and full angular conservation need further work.
- Elastic and plastic parameters remain proxies. Hardening, granular fluidity, fracture, damage, poromechanics, compressible gases, phase change and reactive transport lack validated production coupling.
- Watch3D, GPU equivalence, million-element performance and the full [experiment catalog](ledger/catalog.md) remain open. The new hydro runner writes quantitative records without rendering.

The next priority is a moving-interface transfer test with independent boundary and energy budgets, followed by conservative local traction. Environmental scenes belong in validation.

# Assertion audit of 9d4b384

Integration tests in source order within each file. Each comma-separated entry describes one test. The label describes the strongest evidence available from its assertions, independent of execution. No group establishes comprehensive physical validation. No throughput benchmark was found here.

| File | Evidence in declaration order |
|---|---|
| atlas (3) | inventory tolerance only (no dam front), capability flags, input ledger |
| audit_fixes (5) | negative node and x momentum, verdict logic, occupancy proxy, body count only, rotated mass only |
| campaignA (4) | one-step gravity velocity, zero-g push direction, gravity signs, horizontal speed bound |
| campaignBG (3) | dam mass, heat ledger, speed bound |
| campaignBG2 (2) | two decreasing heights, temperature rise |
| conservation (5) | aggregate mass only, rate ledger and loose sink cap, continuation bytes, three bad inputs, spin presence |
| constitutive_gates (6) | pose ordering, assumed surface draft band, early free fall and floor band, relative speeds, finite deformation and mass, stress sign and plastic update unit |
| constitutive_units (1) | reference-state scalars |
| contract (10) | advance and body count, handle checks, buffered edit counts, event draining, codec bytes and backend ID, legacy ledger, mixture formula units, database values, declared support, crystal metadata |
| cross_oracle (4) | oracle cone and body creation only, snapshot bytes, pose ordering, database friction |
| cycle (3) | F and scatter momentum, 8000-step mass and finite velocity, pose ordering |
| demand (4) | gravity sign and mass, upward velocity, impulse sign only, finite height range |
| demand2 (9) | overlap inventory, occupancy only, constant velocity only, linear momentum only, one compression entry, one shear entry, positive mass only, mass and empty initial count, extra manual MPM step and finite positions |
| fixtures_quant (2) | speed bound only, fluid vs vacuum height |
| fixes (11) | database metadata, empty projection, ledger only, repeatability, remove ledger, flags codec, sample and heat ledger, body count, budget flag, GPU flags, step and occupancy |
| full3d (2) | query occupancy, legacy query occupancy |
| g2p_roundtrip (1) | constant x and y velocity |
| gates2 (3) | 200-step speed bound, pose ordering, occupied cell count |
| generalized_rules (1) | database property lookup |
| honesty (5) | query mass only, query mass drift, heat ledger, zero force and sample presence, body count |
| hydro_buoy (2) | speed band, pose ordering |
| mpm_promoted (1) | partition of unity |
| oracle3d (5) | addition and removal ledger, positive heat ledger, unchanged addition ledger, ledger and snapshot bytes, added mass only |
| oracle_check (2) | oracle residual and motion bound, two-body oracle residual |
| particles_p2g (1) | scatter momentum |
| red_gates (4) | speed band and non-strict pressure order, speed comparison and mass, declining velocity difference and mass, mass only |
| red_transport (1) | neighbor density only |
| research_fixtures (5) | mass sweep, speed bound, body count and event, occupancy, body count |
| research_fixtures_legacy (5) | mass sweep, speed bound, body count and event, occupancy, body count |
| runs_writer (1) | files exist and synthetic verdict |
| trajectory (4) | fall and floor height, free-flight events, pose ordering, velocity sign and bound |
| validation (4) | fabricated divergence and empty projection, unsupported flag, unequal-time comparison, occupancy and tautology |

## Changes following the audit

The new checks distinguish free fall in unbounded matter from a supported column. The 8000-step test measures unconfined position and velocity. It cannot establish hydrostatic equilibrium. A supported experiment still needs explicit walls, pressure samples versus depth, force residuals and drift. Other new checks cover nodal affine interpolation, angular momentum at scatter only, equal-time rigid free fall refinement, independent material masses, subcell displacement, diagonal mass centers and deformation kinematics.

Classify the remaining counts, ordering, signs, finite values and ledger checks as component regressions or stability checks. The two research fixture groups overlap. Equilibrium buoyancy needs actual displaced volume and late-time velocity. Granular rheology needs a controlled ablation, runout and final geometry. Elastic recovery needs stress and recoverable work. A cantilever requires a clamp and a bending solution. Communicating vessels need connected walls and level time series. Treat those physical claims as unsupported until the required comparisons exist.

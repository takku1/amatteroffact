# MatterBaby architecture

The host stages edits on World and advances a bounded interval. World splits time at dt_max, reports unprocessed time and queues observations. An addition or removal executes once. A rate, heat or acceleration command applies to all simulated substeps in that call. Further calls require fresh commands. A body push persists until changed.

## Ownership

| Quantity | Persistent owner | Derived or transient |
|---|---|---|
| Continuum inventory | Point stock by material handle and matching mass | Per-material totals, mixture samples and density per query volume |
| Motion | Point position and velocity | Momentum, orbital angular momentum, kinetic and gravitational energy |
| Solid mechanics | F, Fp and accumulated plastic strain | Elastic distortion, stress, quadrature volume and nodal impulses |
| Thermal and composition | Point temperature, specified liquid fraction, porosity and material identity | Water-reference sensible energy and mass-weighted sample fields |
| Rigid motion | Body pose, size, mass, velocity, rotation, angular velocity, friction and push | Contact impulse on an optional static plane |
| Geometry and time | Explicit liquid box, rigid plane, gravity, configuration, clock, debt and pending commands | Rebuilt cell index, transient nodes, faces and linear system |

A point represents material integrated over a volume. Samples bin point centers. Current query geometry does not reconstruct the deformed material surface. Damage, chemical inventories, latent energy and independent spin are absent.

## Integration

The CPU backend applies source and sink transfers, distributes heat by selected mass and adds external velocity increments. The shared material-point solve transfers momentum, predicts velocity gradients and solid stress, applies internal impulses and interpolates motion back. Fully liquid points then undergo [staggered projection](ledger/pressure.md). Every point moves once. Queries aggregate the result. No query cell evolves separately. Bodies integrate with an optional rigid plane and receive conservative Archimedes buoyancy from the fluid aggregate (displaced-mass integral applied at the displaced-mass centroid, with the equal/opposite reaction distributed to the fluid particles). Dynamic surface traction remains unsupported.

World snapshot format 6 and behavior version 4 use the MBP6 backend payload. Earlier formats are rejected. The payload includes last pressure samples and projection diagnostics for immediate observation. They never seed the next solve. World configuration, material version and pending edits surround the backend payload. A failed backend decode leaves the live backend unchanged. Past events are cleared on successful restore.

The historical column adapter delegates to the volumetric backend. It is not an independent numerical reference. See the [implementation ledger](ledger/consolidation.md).

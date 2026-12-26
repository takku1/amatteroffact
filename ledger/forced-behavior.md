# Forced behavior register

Scope is the production path at the start of the consolidation, HEAD 9d4b384 plus the pre-existing edits to particles.rs and backends/volumetric.rs. The edits already attempted point ownership, particle heat, rates and derived occupancy. The entries below describe that baseline. Recheck the named operation before applying a finding to later revisions. Consequences below are deductions from code unless a run is linked. No calibration range or empirical error bound has been established for the proxies.

## Confirmed defects

| ID | Operation | Evidence and consequence |
|---|---|---|
| D01 | apply_edit addition | Dividing by ceil(extent / h) but iterating ceil(max / h) minus floor(min / h) duplicates mass for unaligned regions. Along one axis [0.75h,1.25h] gets twice the request. |
| D02 | initialization and removal | Two point creation paths differ in stock and temperature. Empty point set doubles as an initialization flag. Taking max of removed cache mass and removed point mass masks disagreement. |
| D03 | step input | First point at the region center cell receives all heat, even outside the region. Empty targets still book heat. The first nonmatching stock can block withdrawal from later points. Merging inflow at current velocity adds unbooked momentum. |
| D04 | step synchronization | Assigning one cell velocity to all points destroys relative motion before transfer. Equal masses m at opposite speeds v lose m v² joules. Projected cache velocities after advection are overwritten on rebuild. |
| D05 | step solids | Relaxation by 0.1 per step toward a neighborhood mean has no strain dependence or elastic energy store. A fixed target leaves 0.9^N of the original difference after N updates. stress_trace is discarded. |
| D06 | step granular | Grain diameter h/10, pressure max(1 Pa, ρgh), friction endpoints 0.6 and 1.2 times nominal friction, I₀=0.3, rounded radius 1–2 cells and smoothing min(0.2, clamp(0.1+0.3μ,0.05,0.5)) impose scale and time dependence. No fluidity PDE or measured cooperativity. |
| D07 | step_mpm | Each point contributes h³ regardless of reference mass or det F. Two co-located half-mass points double the stress force for the same stress. Sampling velocity at ±h with empty support returning zero can deform translating matter. |
| D08 | project_with | Zero missing velocities and mirrored pressure do not define compatible boundary fluxes. The pressure update scales divergence by 1/ρ instead of assembling face inverse density in the operator. No gauge or compatibility treatment per closed component. Post-solve divergence discarded by step. |
| D09 | step walls | Gravity-relative half-space deletes velocity with no supplied geometry. A liquid in free fall can lose momentum to an absent wall. |
| D10 | step bodies | A 3×3×2 neighborhood, height below 0.5 m and penetration imply support. Adding mgΔt to incoming momentum can double count gravity. The spring term 0.001 max(m,1 kg) penetration / Δt² has force units but is summed as impulse. An outgoing velocity component is deleted. |
| D11 | step buoyancy | Axis-aligned overlap times ρg assumes hydrostatic equilibrium even in free fall. The point reaction repeats the full impulse for each match while cache shares use mass weights. Neither footprint nor reaction set follows the actual pressure surface. |
| D12 | step rotation | Scalar m(x²+y²)/12 applies only to a box about its local z axis. Half-size lever, horizontal friction, z-only impulse events and a 10⁻⁶ m/s horizontal stuck threshold ignore contact frame and rotation. contact_body computes a zero placeholder. |
| D13 | runs::write_run | Hard-coded zero energy and momentum rows and arbitrary note as inventory cannot support conservation verdicts. A preset Experiment verdict bypasses judge. |
| D14 | persistence | Ignoring serialized spacing and clearing time debt can change the next tick. Compare continuation including buffered edits, inputs and nonzero debt. |

## Temporary implementation limitations

| ID | Operation | Purpose, assumptions and missing evidence |
|---|---|---|
| L01 | materials::earth_db and step_mpm | Sample properties lack a calibrated transform from friction to shear modulus max(10³,10⁶ friction) Pa. λ=μ/2 and H=0.2μ are proxies. Liquid fraction above 0.5 still receives 0.001 Pa shear modulus. This cannot represent viscosity in Pa s. |
| L02 | thermal state | Uniform c=4186 J/(kg K) in ΔT=Q/(mc) approximates water-like sensible heating only. Defaults of 20 °C, liquid fraction one and zero porosity ignore material state. Enthalpy helper alone cannot change phase. |
| L03 | transfer | Linear PIC averaging loses kinetic energy and angular momentum for unresolved relative motion. A 10⁻¹² kg nodal cutoff, renormalization and zero fallback bias light matter. Omitting zero-weight nodes can omit nonzero one-sided gradients at knots. |
| L04 | rebuild | Mass-weighted intensive variables and a first material label hide distinct phases. Cell mass / h³ measures bulk occupancy density. A 10⁻¹⁵ kg omission and 10⁻¹² denominator floors distort very small values. |
| L05 | viscosity | Reference density floor 1 kg/m³, viscosity floor 0.001 Pa s, bulk viscosity μ/2 and 200 substeps cap are unverified. The 0.5ρh²/μ time estimate alone gives no 3D stability guarantee. |
| L06 | constitutive::return_mapping_mult_h | Singular Fp yields zero stress. Stretch and Jacobian floors 10⁻¹² can mask inversion. Log-strain projection with threshold Y/(3μ), lagged hardening and neo-Hookean stress needs consistency and dissipation checks. The polar stretch result is discarded. |
| L07 | project_with | Jacobi weight 0.9, 200 iterations and absolute tolerance 10⁻⁶ offer no resolution-independent accuracy guarantee. Density floor 1 kg/m³ changes low-density dynamics. |
| L08 | World and diagnostics | A 10⁻¹² s remainder threshold, 8 substeps and default 1/120 s limit are scheduling choices. Zero wall-time reports and static legacy limit names do not measure cost or corrections. |

## Justified operations and missing mechanisms

* **Physically justified.** Δm = rate × Δt in kg and Q = power × Δt in J for constant inputs active for that interval. Withdrawal bounded by available inventory prevents negative stock. Check duration splitting and actual deposition separately.
* **Numerically justified.** Tensor-product linear basis functions partition unity on complete support. The weak internal impulse −Δt V σ∇w has units N s for current volume in m³ and Cauchy stress in Pa. This justification requires consistent gradients and volume. Forward Euler F update has first-order global time accuracy for smooth prescribed gradients, with no general inversion protection.
* **Unsupported mechanism.** Explicit arbitrary boundary geometry, general traction and rigid contact, calibrated nonlocal granular flow, fracture, reactive species, latent heat evolution, gas EOS, capillarity, coupled pore pressure and GPU equivalence lack verified production implementations. See [catalog](catalog.md).

For closure, record the replacement revision and compare enabled and disabled responses at equal physical duration. Include independent momentum and energy differences, h and Δt refinement, and links to actual runs. Retain the original finding for regression review.

## Disposition at 622eb45

Removed cell gravity and transport, independent cell stress, reseeding, whole-cell removal estimates, guessed ground, volume buoyancy, footprint reactions, spawn impulses, artificial hardening and synthetic energy and momentum CSV rows. Geometry now requires explicit boundaries. Pressure acts on liquid motion. See [the solver record](pressure.md) for retained approximations. The earlier duplicate-state findings describe intake only.

Remaining implementation limitations include universal water heat capacity, friction-derived stiffness, unregistered-volume fallback, pure-liquid default when phase is omitted, binary full-liquid projection, dissipation from velocity averaging, single-feature contact, approximate rotation and lack of a complete work budget. The one-million-intersection limit per insertion bounds a single allocation request. It is a numerical resource limit with no material meaning.

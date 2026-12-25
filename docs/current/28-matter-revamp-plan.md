# 28 Matter revamp plan: from audit to architecture

Built from [reviewspec](../reviewspec.md) (the audit + master prompt),
checked against today's repo (volumetric bench f0–f4 green, contact as one
static traction law, docs 20–27, watch3d lab with 91 cataloged experiments),
and extended with 2024–2025 research the audit predates. This is the plan
layer on top of the audit: what changes, in what order, with what math,
proved by what instrument.

## 0. Constraints the plan does not renegotiate

These are decided ([STATUS](../../STATUS.md)) and the plan routes around them:

- **No tolerance edits to green a fix.** Tests validate defects, not matter;
  every change needs physical or numerical justification.
- **No method replaces the columns without a measured gain.** A challenger
  ships with a benchmark, not a promise.
- **Two tracks: research, and engine work that does not wait.** The other
  agent currently owns `research/volumetric/mpm` (f4 green); this plan
  coordinates with that track, never duplicates it.
- **2 ms physics at 120 FPS** stays the budget; regimes that cannot meet it
  report cost honestly instead of silently degrading.
- **MatterBaby is Gaia's versioned kernel**, not a port source; laws live
  here once.

## 1. The five layers as work streams

The audit's five conceptual layers become five work streams with owners'
questions. Streams run concurrently where dependencies permit; the
sequencing in §5 is by dependency, not by importance.

| Stream | Responsibility | Deciding question |
| --- | --- | --- |
| S1 Matter | composition, inventories, phases, history | what exists, in what units |
| S2 Physics | constitutive laws, thermo, forces | what the matter does |
| S3 Numerics | discretization, solvers, constraints | what the answer costs and its error |
| S4 Execution | scheduling, storage, adaptivity | where the 2 ms goes |
| S5 Interface | queries, diagnostics, validation | how we know it worked |

## 2. Phase map

| Phase | Target | Depends on | Proves itself with |
| --- | --- | --- | --- |
| P0 pressure | projection instead of stiff EOS | — | hydrostatic tank, acoustic response, wall convergence |
| P0 contact | one constraint-based interface law | P0 pressure (shared solver) | draft benchmark, torque, no-teleport burial |
| P0 books | ledger for energy + open systems | — | M_final = M_init + M_in − M_out per scene |
| P1 granular | NGF + critical state beside μ(I) | P0 contact | repose angle, size effects, partition invariance |
| P1 constitutive | library behind one interface, J-indexed | P0 books (work accounting) | return-map tests, objectivity, Cam-Clay path |
| P1 thermo | enthalpy method + table compiler v0 | S1 state split | Stefan problem, melt/freeze loop closure |
| P2 multiphase | Biot + Darcy + FV-MPM pilot | P0 pressure, P1 granular | consolidation, infiltration vs watch3d rain |
| P2 interfaces | balanced-force tension | P2 multiphase | Laplace droplet 72 Pa, no spurious currents |
| P2 fracture | phase-field pilot on volumetric | P1 constitutive | Griffith crack, no scalar-threshold shatter |
| P3 adaptive | validity-gated AMR/sparse | S4 measurements | same answer, fewer active tiles |
| P3 inverse | neural constitutive *discovery* rig | P1 constitutive library | recover a hidden law from trajectories |

P3-inverse is deliberately last and deliberately a rig, not a runtime:
networks discover candidate laws offline; only closed-form, auditable laws
ship in the kernel. That order keeps the "no invented properties" rule
(doc 14) intact while using the strongest 2024–2025 tooling (NCLaw,
UniPhy, PC-NCLaws, PNAS neural elastoplasticity) as a model finder.

## 3. P0: pressure, contact, books

### P0-a: kill the stiff EOS with a projection

Replace penalty-stiffness pressure in compressible/near-incompressible
regimes with a mixed pressure–velocity solve:

\\[ \nabla\cdot\left(\frac{1}{\rho}\nabla p\right)=\frac{\nabla\cdot\mathbf v^\*}{\Delta t},
\qquad
\mathbf v^{n+1}=\mathbf v^\*-\frac{\Delta t}{\rho}\nabla p \\]

with **compatible operators**: the discrete divergence must be the
negative adjoint of the discrete gradient, or the projection manufactures
the oscillations it was built to cure. New since the audit: the Jan-2024
subdivision-stabilized B-spline mixed MPM (two-field u–p, beats volumetric
locking) and the MIT stabilized mixed MPM for incompressible Newtonian
fluids (irreducible vs stabilized-u–p compared head to head) — both are
closer templates than the 2016–2017 projection papers alone, because they
handle the particle-grid transfer path MatterBaby actually uses.

Concretely: prototype Chorin projection on the volumetric bench's f1
(hydrostatic tank) before touching the jacket; keep Tait/stiffened-gas EOS
only where compression is physically significant, chosen by regime, not by
solver convenience. The acoustic-CFL table in the audit (§3) becomes the
regression: substeps-per-frame must fall as stiffness stops doing the
incompressibility work.

Exit: f1 wall convergence without ghost-node dependence, acoustic response
within tolerance, step budget recorded — not asserted — per regime.

### P0-b: one contact law with a friction cone, torqued

Retire the remaining trio (projection + traction + penalty) into a single
constraint interface built on the Signorini–Coulomb pair:

\\[ g_n\ge0,\;\lambda_n\ge0,\;g_n\lambda_n=0,
\qquad
\|\boldsymbol{\lambda}_t\|\le\mu\lambda_n \\]

solved with the pressure system where the bodies are immersed (variational
coupling, Batty et al.), so fluid and solid meet one matrix. Torques are
not a second system: \\( \mathbf F=\int\sigma\mathbf n\\,dA \\) and
\\( \boldsymbol{\mathcal T}=\int(\mathbf x-\mathbf{x}_c)\times
(\sigma\mathbf n)\\,dA \\) over the same interface.

New since the audit, and it cuts both ways: **StiffGIPC (TOG 2025)** puts
barrier-based IPC fully on GPU with ~10× speedups on stiff materials —
the reference if the kernel can afford implicit contact inside 2 ms; the
**Implicit Contact Model (2025)** claims IPC-comparable accuracy with
faster convergence via implicit penalties — the fallback if barriers prove
too dear. Against both, the **No Free Slide (2023)** caveat: IPC's
barrier friction carries spurious sliding forces, so the friction cone
above gets validated against analytic slide/roll cases, not against IPC
itself. Watch3d already owns the instruments: the 0.16 m crate-draft
benchmark (doc 21, confirmed in doc 27's density ladder), a submerged
rotating wheel (cataloged, currently held for StagedForce), and the burial
ejection case (doc 27) as the must-pass no-teleport gate.

Exit: draft within tolerance, torque without prescription, buried crate
stays buried, `bears` semantics documented (0 N while floating is correct).

### P0-c: books that close on open systems

Extend the exact mass/heat ledger to energy and to in/out accounting, so
every scene reports \\(M_\text{final}=M_\text{init}+M_\text{in}
-M_\text{out}\\) with all four terms logged (doc 21 §3 showed the current
mass metric is a tautology wherever feeds exist). This is S1+S5 work that
unblocks all validation downstream: no phase may claim conservation it
cannot itemize. Add the `held` heat means and `limits.txt` pattern from
the watch3d lab as the kernel-side API, not a viewer hack.

## 4. P1: granular, constitutive, thermo

### P1-a: granular with a length scale

The audit's headline stands — Drucker–Prager alone is not the answer —
and 2024 sharpened the replacement set. The Annual Review of Fluid
Mechanics **Advances in Modeling Dense Granular Media (Kamrin, Hill,
Goldman & Andrade, 2024)** consolidates 15 years: local μ(I) as baseline,
NGF for cooperativity, segregation models as the open flank. Two results
matter for the plan:

1. **NGF validated, with limits.** NMR measurements in an annular Couette
   cell (Physics of Fluids, 2024) confirm the velocity-decay profile but
   flag quantitative misses near the inner wall — so the kernel's NGF
   track carries a wall-treatment work item from day one, not as a later
   surprise.
2. **Segregation couples to NGF** (Henann et al., JFM 2024): pressure- and
   shear-rate-gradient driven segregation rides the same fluidity field.
   Implement them together or inherit a second integration later.

Math to implement, in the volumetric bench first (track-B owns it; kernel
adopts on green):

\\[ I=\frac{\dot\gamma d}{\sqrt{p/\rho_s}}, \qquad
\dot g = A d^2\nabla^2 g - \frac{(g-g_{loc}(\mu))}{t_0} \\]

with \\(g\\) the granular fluidity, \\(g_{loc}\\) its local-rheology value,
cooperativity length \\(\xi\\) inside \\(A\\), plus critical-state void
tracking for packing/dilatancy. STATUS's open sand fault (waves grow; needs
a length) is exactly what \\(\xi\\) supplies — the plan's first kernel
test is that fault, not a new scene.

Exit: repose angle measured (watch3d heap + grid rotation), μ(I)→NGF
size-effect split demonstrated, partition invariance held.

### P1-b: constitutive library, J-indexed, auditable

One interface, many closures: linear/Hookean, neo-Hookean, Mooney–Rivlin,
Ogden, von Mises, Drucker–Prager, Mohr–Coulomb, Modified Cam-Clay,
Perzyna, Maxwell/Kelvin–Voigt — selected by state, composition and
validity range, never by phase name. Objective stress update with
\\(\mathbf F=\mathbf F_e\mathbf F_p\\) decomposition, return mapping with
consistent tangents, thermodynamic admissibility checked, not hoped for.
The bench's J-indexed dispatch (STATUS 25 Dec) is the pattern; the library
extends it. Relaxation is state (Deborah number \\(De=\lambda/
t_\text{obs}\\)) so the frozen-gradient-history fault dies by construction.

### P1-c: thermo that closes loops

Enthalpy method with latent bookkeeping,
\\(h(T,f)=h_\text{ref}+\int c_p + fL\\), implicit diffusion, Stefan
moving boundaries — and the **table compiler v0**: offline pipeline from
NIST/Cantera/CoolProp-line data to validated GPU tables with provenance,
units and validity ranges baked in (doc 14's materials-from-a-file grows
teeth). First loop to close: watch3d freezing-lake/melting-ice, whose
`warm` column already exists — success is a measured freeze front, not a
whiter render (doc 27 proved the renderer cannot show ice).

## 5. P2: multiphase, interfaces, fracture

### P2-a: porous coupling before porous features

Biot effective stress \\(\boldsymbol{\sigma}'=\boldsymbol{\sigma}
-\alpha p\mathbf I\\) plus Darcy flux
\\(\mathbf q=-(k/\mu)(\nabla p-\rho\mathbf g)\\), implemented as one
two-velocity (skeleton + fluid) system — not as soak, seep, liquefy,
drain as separate knobs. The audit's FV-MPM coupling paper is the
structural bet: finite volumes carry the conservative pore fluxes, MPM
carries the deforming skeleton, and the exchange terms are explicit and
booked. Watch3d rain/meander/coastal become the regression set (infiltration
vs runoff partition is already the open question in doc 27), and STATUS
open problem 8 (groundwater ignoring overburden, 7× too slow) is the first
fault this phase must kill.

### P2-b: interfaces with a balance sheet

Geometric VOF/PLIC for transport, level sets for curvature, balanced-force
discretization so equilibrium interfaces stay in equilibrium. Gate: the
Laplace droplet (2 mm, 0.072 N/m → 72 Pa) with spurious currents measured,
not eyeballed — a new watch3d scene with a pressure readout, since the
renderer cannot show Pascals. Marangoni, wetting angles and coalescence
follow the same interface object; foam and boiling stay held until the gas
phase exists (catalog already says so).

### P2-c: fracture as energy, not renaming

Phase-field pilot on the volumetric bench: crack driven by
\\(G\ge G_c\\) with the crack field degrading stiffness, benchmarked
against the Griffith analytic crack — never "sand past scalar X becomes
rubble". CPIC enters only to represent the discontinuity once the physics
says it opens (the audit's separation of *when* from *how*). First kernel
candidate: lake-ice cracking under load, which the watch3d catalog holds
today for exactly this phase.

## 6. P3: adaptive execution, inverse discovery

### P3-a: adaptivity that must preserve, not just skip

Block-structured AMR / sparse bricks with conservative prolongation,
restriction and refluxing (AMReX as technique reference), refinement
driven by error estimators (wavelet or adjoint-flavored), multirate
stepping where the stability books differ by region. The gate is brutal on
purpose and comes from the audit: a transition that cannot preserve
mass, momentum, energy, stress history, phase fractions and composition
within tolerance is *refused*, and the refusal is logged like any other
limit. STATUS already records that coarse-everywhere beats adaptive-nowhere
(open problem 3) — this phase must overturn that measurement or die.

### P3-b: the discovery rig (offline, auditable)

A differentiable MPM sandbox (JAX-MPM lineage) + trajectory data from
watch3d scenes + NCLaw/UniPhy/PC-NCLaws-style priors (rotation
equivariance, undeformed equilibrium baked into the architecture) to
propose closures for the gaps P1 leaves — starting with the sand law, the
oldest open fault in the book. Output is a *candidate* fitted law with
uncertainty; promotion to the kernel requires closed form, validity
range, and beating the incumbent on the bench. Neural nets never ship in
the runtime. The 2025 PNAS result (elastoplasticity from displacement
fields alone) is the existence proof that this pipeline can work.

## 7. Validation instruments (already owned)

Every phase above names its gate in terms of instruments that exist:

| Gate | Instrument | Lives in |
| --- | --- | --- |
| hydrostatic + acoustics | f1 tank, wall convergence | volumetric bench |
| draft 0.16 m, torque, burial | density ladder, wheel (held), buried-extract | watch3d runs + `things.csv` |
| open-system books | four-term mass/energy per scene | `record.json` + ledger API |
| repose, size effects | heap + grid rotation, penetration | watch3d + new scene |
| freeze front | `warm` column | watch3d thermal scenes |
| Laplace 72 Pa | new droplet scene with readout | watch3d (to add) |
| Griffith crack | analytic comparison | volumetric bench |
| adaptivity honesty | same answer, fewer tiles, refusals logged | step budget ledger |

Rule carried over from doc 21: a metric that cannot fail proves nothing.
Each new telemetry column must be able to go red.

## 8. Sequencing, ownership, non-goals

Order: P0-c (books) can start today — no dependency. P0-a and P0-b share
the solver and one owner. P1-a's bench work belongs to the volumetric
track (other agent); kernel adoption waits for green. P1-c's compiler v0
starts with one substance (water: IAPWS + Tait) to prove the pipeline
before the database grows. P2-b waits for P2-a's two-velocity frame.
Nothing in P3 starts before its gate instrument exists.

Non-goals for this plan: new gameplay behaviors, prettier renders, gas
phase beyond the catalog holds, plasma/MHD past architecture hooks,
chemistry past the compiler's provenance schema, and any dependency —
wgsparkl, Rapier, Cantera, AMReX, PETSc — adopted without the benchmark
the audit demands. Reference implementations are read and cited, then
earned against.

## 9. New research since the audit (integrated above)

- Subdivision-stabilized B-spline mixed MPM, CMAME Jan 2024 — u–p locking
  cure on the particle-grid path (§3 P0-a).
- Stabilized mixed MPM for incompressible fluids, MIT — irreducible vs
  mixed compared (§3 P0-a).
- Kamrin/Hill/Goldman/Andrade, Annu. Rev. Fluid Mech. 2024 — 15-year
  dense-granular consolidation (§4 P1-a).
- NMR Couette validation of NGF, Physics of Fluids 2024 — profile
  confirmed, inner-wall miss flagged (§4 P1-a).
- Henann et al., JFM 2024 — segregation coupled to NGF (§4 P1-a).
- StiffGIPC, TOG 2025 — GPU barrier contact at stiffness (§3 P0-b).
- Implicit Contact Model, APS 2025 — faster-converging penalty alternative
  (§3 P0-b).
- No Free Slide, 2023 — IPC friction caveat, validate cones analytically
  (§3 P0-b).
- NCLaw / UniPhy (CVPR 2025) / PC-NCLaws (PG 2025) / PNAS neural
  elastoplasticity 2025 — discovery rig (§6 P3-b).
- JAX-MPM lineage — differentiable sandbox (§6 P3-b).

The audit's own starting-point list (implicit MPM, integration-error
mitigation, GIMP boundaries, variational coupling, hyperelastic NGF,
FV-MPM, phase-field MPM, balanced surface tension, cut cells, CALPHAD
acceleration, Gibbs minimization) stands unchanged as the literature
backbone; the items above are the delta this plan adds.

## 10. Definition of done

The revamp is done when: every supported capability has a gate
instrument with a tolerance; every held capability names its missing
mechanism in the catalog; the ledger closes on open systems; sand has a
length scale; contact is one law; pressure is a constraint where physics
says incompressible; the material pipeline ships one substance end to
end; and no scene, test, or render can pass while the physics it claims
is absent. Everything else is schedule.

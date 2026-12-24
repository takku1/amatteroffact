# 25 Provisional physical contract

24 Dec 2026. The bar every solver — column, volumetric, external — is
measured against. Provisional: refine as experiments report. Solver-,
structure-, renderer- and host-independent.

## 1. What matter is (identity, independent axes)

- **Chemical identity**: elements, species, compounds, mixtures, constituent
  amounts and mass. Survives every phase change that is not a reaction.
- **Thermodynamic state**: temperature, pressure, density, internal energy /
  enthalpy (one authoritative, the other derived — never two independently
  evolved energies), entropy where tracked, chemical potentials,
  constituent concentrations, phase fractions.
- **Phase identity**: crystalline/amorphous solid, liquid, gas, plasma,
  supercritical, polymorphs, coexisting and metastable phases. A
  thermodynamic phase, not a material name and not a microstructure.
- **Microstructure**: grains, suspensions, emulsions, foams, gels, porous
  skeletons, composites. Sand is an aggregate, not a phase.
- **Constitutive state**: which laws currently govern response, their
  parameters, internal variables (damage, hardening, fabric), and the
  validity range each law is used inside.
- **Mechanical state**: velocity, momentum, stress, deformation.
- **History**: what the solver must retain (plastic strain, broken bonds,
  thermal path) to continue correctly.
- **Occupancy**: where matter is, in a representation-independent query form
  (the `ask.rs` `Option` convention: `None` means unmodeled, never zero).

No axis may be derived from a material name. Two samples sharing chemistry
but differing in phase, microstructure or history are different physical
inputs and must be allowed different outcomes.

## 2. What is conserved, and what that claim means

Constituent mass, elemental inventories, linear and angular momentum,
internal + kinetic + stored mechanical energy, boundary exchanges. Three
separate statements per quantity: **accounting** (ledger balances exactly),
**physics** (the evolution law conserves it in the continuum limit),
**numerics** (measured residual + convergence rate at stated resolution).
An exact ledger never certifies the physics.

## 3. What solvers exchange (two-way or it did not happen)

Contact, pressure, viscous and interfacial forces; friction; displacement;
momentum and torque; mechanical work; stored deformation energy; heat;
constituents; volume. Every exchange is booked on both sides with equal and
opposite sign inside one step. Counted once. Transitions that lose stress,
deformation, history, topology or composition are rejected or explicitly
downgraded with the loss stated.

## 4. What a body is entitled to

Bodies are volumetric occupants with mass, shape, inertia, surface
properties and actuation intent — never surface-only riders. Matter moves
around, above and below them. Support, penetration, immersion, burial and
release follow the same contact and fluid mechanisms as everything else.
Locomotion intent (target velocity) is input; traction, buoyancy and drag
decide what happens. No mode flags, no name checks.

## 5. Validity and uncertainty are part of the interface

Every mechanism declares required state, applicable properties, and the
range it is valid inside — plus what it reports where it does not apply
(`None`, never fabricated). Regimes outside all implemented mechanisms are
named as unsupported, with the blocking quantity stated (e.g. "no gas-phase
viscosity above X K").

## 6. How candidates are judged

Reproduce-first checklist, same fixtures for every solver: hydrostatic
equilibrium; density-dependent buoyancy; full/partial immersion;
displacement; granular penetration and burial; elastic deformation; plastic
yield; viscous resistance; yield stress; fracture; contact engage/release
(including the filed breakthrough-teleport regression); layered/mixed
arrangements; partition invariance; rotation/gravity-orientation invariance;
transport; thermal evolution; supported phase change. Parameter sweeps, not
material demos: each outcome must move correctly as density, moduli, yield,
viscosity, cohesion, friction, porosity, grain size, compressibility,
temperature, pressure, phase fraction, geometry, mass, force and duration
vary independently.

Conservation residuals, determinism, convergence (space and time), memory,
p50/p99/worst-case cost — measured, not asserted. Classification per
capability: researched → implemented → reproduced → numerically verified →
physically validated → integrated → unsupported. No parallel permanent
architectures without explicit justification; superseded mechanisms go on a
retirement ledger, not in a second engine.

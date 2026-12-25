I want to approach this as a **computational physics and numerical methods audit of MatterBaby**, rather than simply looking for more features to implement.

For each major engine component, we should investigate whether the governing equations are appropriate, whether the numerical approximation is introducing artificial behavior, whether a better established technique exists, and whether that technique is practical for GPU execution.

Based on our latest repository review at `947cc76`, there are four particularly important architectural principles:

- **Universal physical state, not a universal solver.** Different physical regimes can require different numerical methods while sharing the same conservation and material-state framework.
- **Composition is independent of phase.** Material identity survives melting, freezing, vaporization and other nonchemical transformations.
- **Interactions follow physical laws.** Buoyancy, penetration, support, burial and displacement should be outcomes of mechanics, not independently programmed behaviors.
- **Numerical representations are replaceable.** Columns, particles, sparse grids and meshes are computational tools, not definitions of matter.

I'll use those principles to evaluate the alternatives, including techniques that could replace parts of our experimental MLS-MPM implementation.

# **1. The foundational mathematics**

Before selecting individual algorithms, MatterBaby should establish a common mathematical foundation for all supported physical regimes.

| Physical quantity         | Governing framework                             |
| ------------------------- | ----------------------------------------------- |
| Matter and composition    | Constituent conservation equations              |
| Motion                    | Conservation of linear and angular momentum     |
| Deformation               | Continuum kinematics                            |
| Mechanical response       | Constitutive stress relationships               |
| Temperature and phase     | Thermodynamics and energy conservation          |
| Chemical transformation   | Stoichiometry, chemical potential and kinetics  |
| Interfaces                | Stress jumps and interfacial thermodynamics     |
| Environmental interaction | Boundary conditions, external forces and fluxes |

The general continuum momentum equation is:

\\[ \rho\frac{D\mathbf v}{Dt} =\nabla\cdot\boldsymbol{\sigma}+\rho\mathbf b \\]

The constitutive stress can be decomposed as:

\\[ \boldsymbol{\sigma}=-p\mathbf I+\boldsymbol{\tau} \\]

Pressure, shear stress, deformation history and material properties determine the resulting behavior.

This is the mathematical connection between solid deformation, fluid motion, granular flow and other continuum regimes. The conservation equations provide common ground; the constitutive closures provide the differences.

# **2. Spatial representation and numerical methods**

**Current approach:** GPU layered columns and an experimental CPU MLS-MPM solver.

**Recommendation:** Investigate a hybrid adaptive continuum architecture rather than replacing everything with MPM.

**Authoritative physical state**

Composition · Energy · Momentum · Phase · History

**Reduced-order columns**

Validated shallow or layered regimes

**MPM / particle-grid**

Large deformation and material history

**Finite-volume methods**

Conservative fluxes and compressible transport

**Mesh-based mechanics**

Structural deformation and reference solutions

**Conservative coupling and adaptive execution**

Shared ownership · Validity · Error estimates · GPU scheduling

There is already published research combining finite-volume methods with MPM for large-deformation porous materials, gas-sediment flows and liquid-sediment flows. This is particularly relevant to our architecture because it demonstrates that the methods can complement one another rather than compete.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.sciencedirect.com\&sz=32)

sciencedirect.com



## **MPM technique comparison**

| Technique    | Advantage                                   | MatterBaby recommendation                 |
| ------------ | ------------------------------------------- | ----------------------------------------- |
| PIC          | Simple and stable                           | Reference baseline                        |
| FLIP         | Reduced numerical dissipation               | Compare noise and energy                  |
| APIC         | Affine velocity transfer                    | Retain as candidate                       |
| MLS-MPM      | Efficient particle-grid formulation         | Continue prototype                        |
| CPIC         | Discontinuous motion and cutting            | Investigate for interfaces                |
| GIMP         | Improved spatial integration                | Benchmark                                 |
| CPDI         | Tracks deforming particle domains           | Benchmark for large strain                |
| TLMPM        | Reference-configuration formulation         | Investigate for appropriate solid regimes |
| Implicit MPM | Larger stable steps for some stiff problems | High priority                             |

Research identifies cell-crossing errors, integration errors, pressure oscillations and incompressibility locking as important MPM limitations. GIMP, smoother basis functions and improved integration techniques address different aspects of these problems.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://onlinelibrary.wiley.com\&sz=32)

onlinelibrary.wiley.com+2



**My recommendation:** Keep MLS-MPM as a leading candidate, not a binding architectural decision.

# **3. Pressure, compressibility and the jacket problem**

This is the most immediate opportunity to improve the experimental solver.

The current prototype is attempting to generate pressure from volumetric compression using a relatively soft equation of state. Increasing stiffness has already exposed pressure noise.

For an explicit compressible formulation, the acoustic speed approximately follows:

\\[ c=\sqrt{\frac{K}{\rho}} \\]

Where \\(K\\) is the bulk modulus.

The stable time step is constrained approximately by:

\\[ \Delta t\lesssim C\_{\mathrm{CFL}} \frac{\Delta x}{|\mathbf v|+c} \\]

Increasing the bulk modulus therefore makes explicit integration increasingly expensive.

### **Bulk stiffness versus explicit solver cost**

Illustrative acoustic CFL estimate at density 1,000 kg/m³, zero bulk flow and CFL factor 0.25

Bulk modulus

**0.200 MPa**

0.1 MPa

10 MPa

2.24 GPa

Grid spacing

**4 cm**

Acoustic speed

# **14.1 m/s**

Estimated maximum step

# **0.7079 ms**

Substeps per 120 FPS frame

# **12**

Steps per simulated second

# **1,413**

Try near-water stiffnessActual stability also depends on viscosity, elasticity, contact, transport and the integration scheme.

### **Better technique: mixed pressure–velocity formulation**

Instead of trying to approximate incompressibility entirely through extreme stiffness, solve a pressure constraint.

A representative projection formulation is:

\\[ \nabla\cdot\left(\frac{1}{\rho}\nabla p\right) =\frac{\nabla\cdot\mathbf v^\*}{\Delta t} \\]

Then correct velocity:

\\[ \mathbf v^{n+1} =\mathbf v^\*-\frac{\Delta t}{\rho}\nabla p \\]

This is not just a fluid graphics trick. Published implicit MPM research specifically investigates projection methods to address near-incompressibility and pressure oscillations.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.sciencedirect.com\&sz=32)

sciencedirect.com



MatterBaby should compare:

- Pressure projection for appropriate incompressible regimes.
- Mixed displacement-pressure or velocity-pressure methods.
- B-bar and F-bar approaches for nearly incompressible solids.
- Implicit or semi-implicit integration.
- Physically compressible equations of state where compression is significant.

**Priority: P0.** I would investigate this before spending more time increasing penalty stiffness or adding fictitious mass around bodies.

# **4. Generalized contact and body–matter interaction**

**Current problem:** Three overlapping mechanisms, grid projection, traction and penalty contact, are trying to transmit forces across the same physical boundary.

The production solver also retains the hidden-sag breakthrough fault.

**Better approach:** Investigate constraint-based and variational coupling with consistent interface discretization.

A particularly relevant paper is [A Fast Variational Framework for Accurate Solid-Fluid Coupling](https://www.cs.ubc.ca/labs/imager/tr/2007/Batty_VariationalFluids/?utm_source=chatgpt.com) by Batty, Bertails and Bridson. It reformulates pressure projection through a variational principle and supports simultaneous coupling with immersed solids.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://uwspace.uwaterloo.ca\&sz=32)

uwspace.uwaterloo.ca



The generalized contact problem includes:

\\[ g_n\geq0,\qquad \lambda_n\geq0,\qquad g_n\lambda_n=0 \\]

Where \\(g_n\\) is the contact gap and \\(\lambda_n\\) is the compressive contact reaction.

Frictional contact can additionally impose:

\\[ \\|\boldsymbol{\lambda}\_t\\|\leq\mu\lambda_n \\]

These relationships express unilateral nonpenetration and Coulomb friction for appropriate nonadhesive contact regimes.

## **Techniques to investigate**

| Technique                      | Purpose                                     |
| ------------------------------ | ------------------------------------------- |
| Variational coupling           | Simultaneous body and continuum response    |
| Complementarity constraints    | Nonpenetration and separation               |
| Augmented Lagrangian           | Accurate constraint enforcement             |
| Mortar contact                 | Consistent force transfer across interfaces |
| CPIC                           | Discontinuous particle-grid motion          |
| Embedded boundaries            | Arbitrary body geometry                     |
| Incremental Potential Contact  | Robust deformable contact                   |
| Continuous collision detection | Prevent tunneling                           |
| XPBD                           | Compliant constraints where appropriate     |

The generalized mechanical interface should account for both force and torque:

\\[ \mathbf F=\int\_{\partial B}\boldsymbol{\sigma}\mathbf n\\,dA \\]

\\[ \boldsymbol{\mathcal T} =\int\_{\partial B} (\mathbf x-\mathbf x_c)\times (\boldsymbol{\sigma}\mathbf n)\\,dA \\]

This is how floating, sinking, rotation, support, resistance and displacement should emerge.

**Do not implement separate buoyancy, swimming, burial or standing systems when those effects are already represented by the physical interaction.**

# **5. Elasticity, plasticity and deformation**

The existing engine needs to move beyond scalar strength and hidden support displacement toward tensor-based material mechanics.

The deformation gradient is:

\\[ \mathbf F=\frac{\partial\mathbf x}{\partial\mathbf X} \\]

Its evolution follows:

\\[ \frac{D\mathbf F}{Dt}=(\nabla\mathbf v)\mathbf F \\]

For finite-strain elastoplasticity, investigate the decomposition:

\\[ \mathbf F=\mathbf F_e\mathbf F_p \\]

This separates recoverable elastic deformation from permanent plastic deformation.

### **Different responses to mechanical loading**

Conceptual stress–strain responses. Actual curves depend on composition, microstructure, loading conditions and history.

| Constitutive model      | Appropriate application                |
| ----------------------- | -------------------------------------- |
| Linear elasticity       | Small recoverable deformation          |
| Neo-Hookean             | Large elastic deformation              |
| Mooney–Rivlin           | Rubber-like materials                  |
| Ogden                   | Nonlinear hyperelasticity              |
| Von Mises plasticity    | Many ductile metals                    |
| Drucker–Prager          | Pressure-dependent yielding            |
| Mohr–Coulomb            | Frictional geomaterials                |
| Modified Cam-Clay       | Appropriate soil consolidation regimes |
| Perzyna viscoplasticity | Rate-dependent plastic deformation     |
| Maxwell / Kelvin–Voigt  | Time-dependent viscoelastic response   |

MatterBaby should support a library of constitutive relationships rather than a separate mechanical implementation for every substance.

The model selection should depend on experimentally supported material behavior and validity ranges, not simply whether the substance is currently solid or liquid.

# **6. Granular mechanics**

**Current approach:** Layered friction, bearing, compaction and experimental mechanical levels.

**Better approach:** Investigate nonlocal continuum granular mechanics, with discrete element methods as a reference.

This is one area where I found particularly relevant research: [Three-dimensional granular flow continuum modeling via MPM with hyperelastic nonlocal granular fluidity](https://doi.org/10.1016/j.cma.2022.114904?utm_source=chatgpt.com).

The researchers implemented nonlocal granular fluidity in 3D MPM and evaluated excavation, shear flow and soil interaction problems.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.sciencedirect.com\&sz=32)

sciencedirect.com



A common starting point for dense granular rheology is the inertial number:

\\[ I=\frac{\dot\gamma d}{\sqrt{p/\rho_s}} \\]

Where:

- \\(\dot\gamma\\) is shear rate.
- \\(d\\) is characteristic grain diameter.
- \\(p\\) is confining pressure.
- \\(\rho_s\\) is grain density.

The inertial number helps characterize different granular flow regimes.

Quasi-static

Dense flow

Collisional

Granular matter can occupy different collective mechanical regimes without changing the thermodynamic phase of its grains.

The research program should compare:

| Model                      | Purpose                             |
| -------------------------- | ----------------------------------- |
| Local μ(I) rheology        | Dense granular flow baseline        |
| Nonlocal granular fluidity | Cooperative flow and size effects   |
| Critical-state mechanics   | Packing, yielding and dilatancy     |
| Hypoplasticity             | History-dependent granular response |
| DEM                        | Grain-scale reference experiments   |
| Cohesive granular models   | Bonded particles and aggregation    |
| Kinetic granular theory    | Dilute collisional regimes          |

Nonlocality is particularly important because purely local granular laws can miss size-dependent and cooperative effects. Research also demonstrates finite-volume implementations of nonlocal granular fluidity, providing another candidate besides MPM.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.sciencedirect.com\&sz=32)

sciencedirect.com



**Recommendation:** NGF and critical-state models should be high-priority research tracks. Do not treat Drucker–Prager alone as the final answer for all granular matter.

# **7. Fracture, fragmentation and damage**

Fracture should emerge from material stress, energy, flaws and applicable failure mechanisms.

A simple fracture-energy criterion is:

\\[ G\geq G_c \\]

Where \\(G\\) is the energy release rate and \\(G_c\\) is the critical fracture energy.

Initial flaw

Damage propagation

Separation

Investigate:

- Phase-field fracture.
- Cohesive-zone models.
- Peridynamics.
- Continuum damage mechanics.
- CPIC for representing discontinuous motion.
- Bonded-particle methods.
- Ductile damage and plastic failure.

Phase-field fracture has already been combined with MPM in published research and compared with finite-element and experimental results.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://onlinelibrary.wiley.com\&sz=32)

onlinelibrary.wiley.com



This could provide a more scientifically meaningful route toward cracking, rock fragmentation, ice failure and material breakup than converting a material into rubble after crossing a scalar strength threshold.

CPIC and fracture models serve different purposes: CPIC can represent discontinuities, while fracture mechanics determines when and how those discontinuities develop.

# **8. Viscosity, rheology and time-dependent behavior**

Viscosity should not be a universal measure of how freely matter moves.

Different constitutive models describe fundamentally different mechanical responses.

### **Rheology comparison laboratory**

Illustrative constitutive relationships using synthetic parameters

Shear rate

**3.0 s⁻¹**

Illustrative consistency parameter

**2.0**

Newtonian

6.00 Pa

Shear thinning

3.66 Pa

Shear thickening

6.13 Pa

Bingham plastic

11.00 Pa

Model coefficients have different units depending on the constitutive equation. These are demonstrations, not measured substance properties.

The engine should investigate Newtonian, power-law, Herschel–Bulkley, Bingham, Maxwell, Oldroyd-B and thixotropic models.

It should also account for the relationship between material relaxation time and the timescale of observation:

\\[ De=\frac{\lambda}{t\_{\mathrm{observation}}} \\]

The Deborah number helps explain why the same material can appear solid-like over one timescale and fluid-like over another.

This directly supports our goal of avoiding rigid categories for material behavior.

# **9. Porosity, saturation and multiphase mechanics**

**Current approach:** Specialized soaking, groundwater and wet-material interactions.

**Better approach:** Generalized porous-media and multiphase continuum mechanics.

A representative effective-stress relationship, using compression-positive notation, is:

\\[ \boldsymbol{\sigma}'= \boldsymbol{\sigma}-\alpha p\mathbf I \\]

Darcy flow is represented by:

\\[ \mathbf q=-\frac{k}{\mu} (\nabla p-\rho\mathbf g) \\]

Solid skeleton

Pore fluid

Investigate Biot poromechanics, Richards' equation, unsaturated effective stress, capillary pressure relationships, permeability evolution and two-phase momentum exchange.

The published FV-MPM research mentioned earlier is especially valuable here because it addresses coupled pore-fluid and deformable granular behavior in both gas and liquid environments.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.sciencedirect.com\&sz=32)

sciencedirect.com



These mechanisms could generalize infiltration, drainage, liquefaction, consolidation, filtration, erosion and material separation without requiring an independent system for each outcome.

# **10. Interfaces and surface tension**

**Current limitation:** Material boundaries are still substantially constrained by the underlying representation and reconstruction methods.

**Better approach:** Establish an explicit physical interface architecture.

| Technique              | Strength                                            |
| ---------------------- | --------------------------------------------------- |
| Geometric VOF / PLIC   | Conservative volume transport                       |
| Level sets             | Smooth geometry and curvature                       |
| CLSVOF                 | Combines volume conservation and interface geometry |
| Ghost-fluid methods    | Sharp interfacial jumps                             |
| Cut cells              | Embedded interface geometry                         |
| Phase-field methods    | Diffuse interfaces and topology changes             |
| Front tracking         | Explicit interface representation                   |
| Balanced-force methods | Reduce spurious capillary motion                    |

The Young–Laplace relationship provides a fundamental equilibrium test:

\\[ \Delta p=\gamma\left(\frac1{R_1}+\frac1{R_2}\right) \\]

For a spherical droplet:

\\[ \Delta p=\frac{2\gamma}{R} \\]

### **Interfacial pressure experiment**

Radius

**2.0 mm**

Surface tension

**0.072 N/m**

Equilibrium pressure difference

# **72.0 Pa**

Research on conservative, well-balanced surface tension methods is directly relevant. These formulations seek to preserve momentum and avoid artificial currents around equilibrium interfaces.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.sciencedirect.com\&sz=32)

sciencedirect.com



There is also research combining VOF, adaptive mesh cutting, surface tension and contact-angle models in three-dimensional multiphase flows.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.sciencedirect.com\&sz=32)

sciencedirect.com



For MatterBaby, the priority should be **physically consistent interfacial forces**, not merely smoother-looking surfaces.

# **11. Thermodynamics and universal material identity**

This is probably the most important architectural expansion after mechanics.

Instead of:

```plaintext
Water → water solver
Snow  → snow solver
Lava  → lava solver
Rock  → rock solver
```

We should move toward:

```plaintext
Chemical composition
    + conserved constituent amounts
    + internal energy
    + volume
    + thermodynamic model
    + internal state and history
        ↓
Phase distribution
Temperature and pressure
State-dependent properties
Applicable constitutive laws
```

## **Equations of state**

| EOS or framework     | Appropriate research target               |
| -------------------- | ----------------------------------------- |
| Ideal gas            | Dilute gas baseline                       |
| Tait                 | Weakly compressible liquids               |
| Stiffened gas        | Selected compressible condensed materials |
| Peng–Robinson        | Nonideal fluids                           |
| Helmholtz-energy EOS | High-accuracy thermodynamic properties    |
| Mie–Grüneisen        | Selected high-pressure condensed matter   |
| Birch–Murnaghan      | Compressed solids and planetary minerals  |
| CALPHAD              | Multicomponent phase equilibrium          |
| Tabulated EOS        | Efficient evaluation of complex models    |

For equilibrium at fixed temperature, pressure and elemental inventory, investigate:

\\[ \min\_{\mathbf n\geq0}G(T,p,\mathbf n) \\]

Subject to:

\\[ \mathbf A\mathbf n=\mathbf b \\]

Here, \\(\mathbf A\\) describes the elemental composition of species, and \\(\mathbf b\\) is the conserved elemental inventory.

Published research demonstrates generalized Gibbs-energy minimization for multiphase chemical equilibrium and reactive transport, including warm-start acceleration.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.sciencedirect.com\&sz=32)

sciencedirect.com



## **Efficient implementation**

We absolutely do not want to solve a large chemical-equilibrium optimization problem for every GPU particle every frame.

Research into accelerated equilibrium calculations identifies property tables, piecewise approximations, sparse phase-diagram discretization and on-demand caching as promising approaches.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.sciencedirect.com\&sz=32)

A review



My proposed implementation pipeline:

**Scientific reference models**

Measured data and thermodynamic databases

**Offline property compiler**

Evaluate, fit and validate thermodynamic relationships

**Adaptive property tables**

Preserve phase boundaries and uncertainty

**GPU property evaluation**

Fast interpolation and constitutive parameters

**Validity and fallback**

Refine, evaluate reference model or report unsupported

This could become a separate **material compiler** within the MatterBaby project.

Not a giant runtime catalog of hardcoded materials, but a pipeline that turns scientific material descriptions into validated computational models.

# **12. Heat transfer and phase transformations**

The existing thermal passes should evolve toward generalized energy transport.

For conduction:

\\[ \mathbf q=-k\nabla T \\]

For a simplified phase-changing substance, enthalpy can be expressed as:

\\[ h(T,f)=h\_{\mathrm{ref}}+ \int\_{T\_{\mathrm{ref}}}^{T}c_p(\theta)\\,d\theta+fL \\]

Where \\(f\\) is the transformed phase fraction and \\(L\\) is latent heat.

The engine should compare:

| Mechanism                    | Candidate numerical method                   |
| ---------------------------- | -------------------------------------------- |
| Heat conduction              | Conservative finite volume                   |
| Thermal diffusion            | Implicit integration                         |
| Advective heat transport     | Conservative energy fluxes                   |
| Melting and freezing         | Enthalpy methods                             |
| Moving phase boundaries      | Stefan problem formulations                  |
| Evaporation and condensation | Interfacial mass-energy fluxes               |
| Thermal radiation            | Appropriate radiative-transfer approximation |
| Thermal expansion            | Thermoelastic constitutive coupling          |
| Mechanical heating           | Stress-work and dissipation accounting       |

All supported phases should participate in these mechanisms.

For example, heating a metallic solid, melting a geological mixture and evaporating a volatile liquid should all use the same energy accounting framework, even though their thermodynamic models differ.

# **13. Chemistry and constituent transport**

The generalized constituent equation is:

\\[ \frac{\partial\rho_i}{\partial t} +\nabla\cdot(\rho_i\mathbf v+\mathbf J_i) =R_i \\]

This separates bulk transport, relative diffusion and chemical production or consumption.

Chemical reaction rates can be represented through stoichiometry:

\\[ R_i=M_i\sum_r\nu\_{ir}\dot\xi_r \\]

Where \\(M_i\\) is molar mass, \\(\nu\_{ir}\\) is the stoichiometric coefficient and \\(\dot\xi_r\\) is the volumetric molar reaction rate.

## **Techniques worth investigating**

| Mechanism                 | Technique                                     |
| ------------------------- | --------------------------------------------- |
| Dilute diffusion          | Fickian diffusion                             |
| Multicomponent diffusion  | Maxwell–Stefan transport                      |
| Porous gas transport      | Dusty-gas models                              |
| Reaction kinetics         | Arrhenius and appropriate reaction mechanisms |
| Chemical equilibrium      | Gibbs minimization                            |
| Stiff reactions           | BDF or Rosenbrock integration                 |
| Reactive transport        | Conservative operator splitting               |
| Electrochemical transport | Nernst–Planck formulations                    |
| Microstructure evolution  | Phase-field or population-balance models      |

[Cantera](https://www.cantera.org/?utm_source=chatgpt.com) is particularly relevant as a reference implementation. Its phase models combine thermodynamic, kinetic and transport properties and can describe gas mixtures, liquid solutions and solid solutions.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://www.cantera.org\&sz=32)

Cantera+1



Other candidates worth evaluating include Reaktoro, PHREEQC, pycalphad and OpenCalphad.

I would use these primarily as scientific references and offline model-generation tools before considering direct runtime dependencies.

# **14. Gas dynamics, compressible matter and additional physical regimes**

MatterBaby must not assume that its environment is empty space or passive air.

Gases are physical matter with mass, momentum, energy, composition, pressure and transport properties.

| Physical regime             | Candidate formulation               |
| --------------------------- | ----------------------------------- |
| Low-speed gas motion        | Low-Mach continuum methods          |
| Compressible flow           | Conservative Euler/Navier–Stokes    |
| Shock propagation           | Godunov-type finite volume          |
| Turbulent flow              | LES or appropriate subgrid closures |
| Rarefied gases              | DSMC or kinetic methods             |
| Ionized matter              | Plasma or MHD formulations          |
| Charged constituents        | Electromagnetic transport coupling  |
| Radiation-dominated regimes | Radiation hydrodynamics             |

For compressible flow, investigate HLL, HLLC and other Riemann solvers, MUSCL reconstruction, WENO and positivity-preserving integration.

The architecture should be extensible to plasma and electromagnetic interactions without pretending those capabilities already exist.

These are research candidates, not recommendations to implement all of them immediately.

# **15. Adaptive resolution and conservative execution**

This is where the existing column engine could retain substantial value.

We don't need to simulate every cubic centimeter of matter at maximum resolution. We need to resolve the physical mechanisms that matter for the requested accuracy.

Illustrative adaptive discretization. Actual refinement should depend on physical and numerical error indicators.

Investigate:

- Block-structured adaptive mesh refinement.
- Sparse GPU bricks.
- Conservative prolongation and restriction.
- Flux refluxing.
- Multirate integration.
- Wavelet-based error estimation.
- Particle splitting and merging.
- Hierarchical spatial indexing.
- Matrix-free multigrid.

[AMReX](https://amrex-codes.github.io/?utm_source=chatgpt.com) provides useful reference techniques for embedded boundaries and conservative adaptive finite-volume execution. Its documented coarse/fine synchronization methods include refluxing to reconcile fluxes across different resolutions.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://amrex-codes.github.io\&sz=32)

amrex 26.01-dev documentation+1



This is the sort of mathematical infrastructure we should investigate for Gaia-scale interoperability.

Refinement must preserve more than mass. Depending on the regime, it must preserve or adequately reconstruct momentum, energy, stress history, phase fractions, interface geometry and material composition.

If a transition cannot preserve the required information within tolerance, the engine should refuse that transition.

# **16. GPU optimization techniques**

The existing MatterBaby GPU performance is one of its strongest assets. We should carry the engineering principles forward without assuming the existing storage layout is optimal for every new solver.

| Component                  | Techniques to investigate                                  |
| -------------------------- | ---------------------------------------------------------- |
| Particle storage           | Structure of arrays, AoSoA, compact active pools           |
| Spatial indexing           | Morton ordering, spatial hashing, sparse bricks            |
| P2G transfers              | Workgroup-local accumulation, particle binning             |
| G2P transfers              | Fused kernels, coherent grid access                        |
| Pressure solving           | Matrix-free PCG, geometric multigrid                       |
| Constitutive evaluation    | Model batching, specialized kernels                        |
| Thermodynamic evaluation   | Adaptive tables, polynomial approximations                 |
| Reaction integration       | Batched stiff integration                                  |
| Sparse activation          | Error-based activity and dirty-region tracking             |
| Conservation               | Deterministic reductions, bounded fixed-point accumulation |
| Rendering interoperability | Shared GPU buffers and indirect dispatch                   |
| Scheduling                 | Multirate stepping, asynchronous queues where justified    |

The 2 ms physics target at 120 FPS should remain an engineering objective, but we should measure which physical regimes can actually achieve it at specified resolutions and accuracy.

A highly accurate stiff continuum problem and a shallow granular-flow problem cannot reasonably be expected to have identical computational costs.

# **17. Scientific validation architecture**

I would also improve the way MatterBaby determines whether a technique is better.

A green test alone isn't enough.

Every substantial numerical mechanism should be evaluated against six independent criteria:

**Consistency**

Does the discretization approximate the intended equations?

**Conservation**

Are physical inventories and exchanges accounted for?

**Convergence**

Does refinement improve accuracy?

**Stability**

Does the solution remain physically and numerically bounded?

**Validation**

Does it agree with experiments or analytical references?

**Performance**

What does the required accuracy cost?

Recommended validation methods include manufactured solutions, analytical benchmarks, grid-convergence studies, Richardson extrapolation, parameter sensitivity, energy audits, rotational invariance, material partition invariance and comparisons with independent reference implementations.

# **18. External scientific software worth investigating**

These are candidate reference implementations and research resources. I would not automatically integrate all of them.

| Resource                                                                          | What to learn from it                              |
| --------------------------------------------------------------------------------- | -------------------------------------------------- |
| [wgsparkl](https://github.com/dimforge/wgsparkl?utm_source=chatgpt.com)           | GPU MPM and sparse particle-grid transfers         |
| [Nexus](https://nexus.dimforge.com/?utm_source=chatgpt.com)                       | Multiphysics architecture                          |
| [Rapier](https://rapier.rs/?utm_source=chatgpt.com)                               | Rigid mechanics and constraints                    |
| [Basilisk](https://basilisk.fr/?utm_source=chatgpt.com)                           | Adaptive multiphase flow and interfaces            |
| [AMReX](https://amrex-codes.github.io/?utm_source=chatgpt.com)                    | Conservative adaptive execution                    |
| [OpenFOAM](https://www.openfoam.com/?utm_source=chatgpt.com)                      | CFD, transport and turbulence                      |
| [MOOSE](https://mooseframework.inl.gov/?utm_source=chatgpt.com)                   | Coupled multiphysics and phase-field models        |
| [MFEM](https://mfem.org/?utm_source=chatgpt.com)                                  | High-order finite elements and GPU operators       |
| [PETSc](https://petsc.org/?utm_source=chatgpt.com)                                | Nonlinear and linear solver infrastructure         |
| [LAMMPS](https://www.lammps.org/?utm_source=chatgpt.com)                          | Molecular and particle-scale reference experiments |
| [Project Chrono](https://projectchrono.org/?utm_source=chatgpt.com)               | Contact, granular and mechanical coupling          |
| [Cantera](https://www.cantera.org/?utm_source=chatgpt.com)                        | Thermodynamics, kinetics and transport             |
| [Reaktoro](https://reaktoro.org/?utm_source=chatgpt.com)                          | Reactive thermodynamic systems                     |
| [CoolProp](https://coolprop.org/?utm_source=chatgpt.com)                          | Fluid thermophysical properties                    |
| [pycalphad](https://pycalphad.org/?utm_source=chatgpt.com)                        | Multicomponent phase equilibrium                   |
| [PHREEQC](https://www.usgs.gov/software/phreeqc-version-3?utm_source=chatgpt.com) | Geochemical equilibrium and reactive transport     |
| [SUNDIALS](https://computing.llnl.gov/projects/sundials?utm_source=chatgpt.com)   | Stiff time integration                             |

Some of these are much too heavyweight for direct game-engine integration. Their algorithms, validation cases and scientific formulations can still be extremely valuable.

# **19. Recommended implementation priorities**

P0

Pressure and contact formulation

10/10

P0

Generalized physical-state implementation

10/10

P0

Conservation and energy consistency

10/10

P1

Volumetric constitutive mechanics

9.5/10

P1

Nonlocal granular mechanics

9/10

P1

Thermodynamics and material compiler

9/10

P1

Multiphase and porous coupling

9/10

P1

Interface mechanics

8.5/10

P2

Adaptive GPU volumetric execution

8/10

P2

Generalized chemical transformations

7.5/10

P2

Fracture and microstructure evolution

7.5/10

P3

Additional extreme physical regimes

4/10

My proposed research priorities based on architectural dependencies, current defects and potential engineering leverage.

# **20. Master research and implementation prompt**

This is what I would give the coding agent now, incorporating the research above.

# MatterBaby: Comprehensive Computational Physics, Numerical Methods and Engine Architecture Improvement Program

## Objective

Conduct a comprehensive scientific and engineering audit of MatterBaby.

For every physical mechanism, numerical operator, engine component, data representation and coupling mechanism, investigate whether a more accurate, robust, generalizable or computationally efficient technique exists.

The objective is not to expand the number of named material behaviors. It is to establish a generalized computational matter kernel capable of representing arbitrary supported substances, physical phases, compositions, microstructures and material interactions.

Research established mathematics, physics, chemistry, computational science, numerical analysis and GPU engineering.

Use primary literature, scientific reference implementations, analytical solutions and experimental data.

Proceed with executable research, implementation and validation rather than stopping at documentation.

## 1. Establish the complete component inventory

Audit the current repository, including production code, GPU shaders, CPU experiments, material definitions, contact mechanisms, conservation ledgers, spatial representations, external solver research, play3d and watch3d.

For every component identify:

- Physical quantity or mechanism represented.
- Governing equations.
- Constitutive assumptions.
- Numerical discretization.
- Boundary and initial conditions.
- State variables and history requirements.
- Conservation guarantees.
- Known defects.
- Validity range.
- Computational complexity.
- GPU execution cost.
- Dependencies and coupling relationships.
- Alternative scientific techniques.
- Replacement or consolidation opportunities.

Distinguish fundamental physical mechanisms from numerical approximations, diagnostics, compatibility layers and forced behavior.

Maintain a comprehensive mechanism inventory and evidence-based replacement ledger.

## 2. Establish a common mathematical foundation

Organize the engine around constituent conservation, momentum conservation, angular momentum, energy conservation, thermodynamics, constitutive stress, interfacial mechanics and external forcing.

Investigate appropriate continuum balance laws, finite-strain kinematics, thermodynamic consistency and entropy production.

Establish coherent conventions for stress, pressure, energy, reference configurations, coordinate frames, fluxes and units.

Do not require every physical regime to use identical governing equations or numerical discretizations.

## 3. Investigate spatial and numerical representations

Compare:

- Existing reduced-order columns.
- Sparse volumetric grids.
- Finite-volume methods.
- Finite-element methods.
- MLS-MPM.
- APIC and FLIP.
- GIMP.
- CPDI.
- CPIC.
- Total Lagrangian MPM.
- Implicit MPM.
- SPH.
- DEM.
- Embedded-boundary methods.
- Adaptive and hybrid representations.

Investigate cell-crossing errors, quadrature errors, particle distribution, interpolation consistency, numerical diffusion, locking, boundary consistency, discontinuities and large deformation.

Evaluate coupled finite-volume and MPM methods for multiphase and porous-media applications.

Preserve reduced-order representations where justified by physical validity and measured error.

Do not commit the entire engine to a single numerical method prematurely.

## 4. Resolve pressure and incompressibility

Prioritize the current volumetric jacket problem, artificial pressure deficit, contact overdamping and stiff-EOS pressure noise.

Research:

- Mixed pressure–velocity formulations.
- Chorin projection.
- Variational pressure projection.
- Pressure-stabilized MPM.
- B-bar and F-bar methods.
- Mixed finite-element formulations.
- Implicit and semi-implicit integration.
- Compatible gradient and divergence operators.
- Ghost-fluid and embedded-boundary techniques.
- Cut-cell discretizations.
- Pressure multigrid and preconditioning.

Investigate the distinction between physically compressible, weakly compressible, nearly incompressible and incompressible regimes.

Do not attempt to solve all pressure problems by increasing penalty stiffness or bulk modulus.

Validate hydrostatic equilibrium, pressure transmission, acoustic response, compression, convergence and dynamic coupling.

## 5. Generalize mechanical contact

Research variational solid-fluid coupling, complementarity contact, augmented Lagrangian methods, mortar contact, CPIC, Incremental Potential Contact, continuous collision detection and appropriate compliant constraints.

Consolidate overlapping grid projection, traction and penalty mechanisms.

Establish consistent transmission of normal and tangential forces, torque, momentum and work.

Separate physical deformation from numerical penetration correction.

Resolve hidden-sag, breakthrough teleport, artificial support and nonphysical displacement mechanisms.

Treat body interaction as generalized interface mechanics.

Do not implement independent buoyancy, swimming, sinking, burial, standing or penetration modes where the applicable mechanics already produce those outcomes.

Validate arbitrary geometry, orientation, rotation, inertia, separation, friction, adhesion where supported, and contact energy consistency.

## 6. Generalize constitutive mechanics

Research and compare:

- Linear elasticity.
- Hyperelasticity.
- Neo-Hookean, Mooney–Rivlin and Ogden models.
- Finite-strain elastoplasticity.
- Von Mises plasticity.
- Drucker–Prager.
- Mohr–Coulomb.
- Modified Cam-Clay.
- Critical-state mechanics.
- Hypoplasticity.
- Viscoelasticity.
- Viscoplasticity.
- Creep.
- Damage.
- Anisotropy.
- Rate-dependent constitutive relationships.

Investigate objective stress evolution, multiplicative deformation decomposition, return mapping, consistent tangents and thermodynamic admissibility.

Implement a generalized constitutive interface independent of named materials.

Constitutive selection must depend on physical state, composition, microstructure, history, applicable conditions and model validity.

## 7. Generalize granular mechanics

Investigate local inertial rheology, nonlocal granular fluidity, critical-state mechanics, hypoplasticity, gradient regularization, cohesive granular mechanics and discrete element references.

Study packing, jamming, confinement, force transmission, dilatancy, compaction, segregation, grain crushing, bearing and granular penetration.

Evaluate the published hyperelastic nonlocal granular fluidity formulation implemented in three-dimensional MPM.

Do not use artificially enlarged grain sizes or arbitrary damping to conceal continuum instability.

Validate granular collapse, shear cells, excavation, penetration, bearing, size effects, unloading, reloading and material partition invariance.

## 8. Generalize fracture and material damage

Research phase-field fracture, cohesive-zone methods, peridynamics, continuum damage mechanics, bonded particles and ductile failure.

Separate fracture initiation and propagation from the numerical representation of discontinuities.

Investigate fracture energy, damage history, stress concentration, crack propagation, fragmentation and resulting changes in transport and mechanical properties.

Use CPIC or other suitable methods where discontinuous motion requires explicit representation.

Do not reduce fracture to arbitrary material replacement after a scalar strength threshold.

## 9. Generalize rheology and relaxation

Research Newtonian and non-Newtonian flow, power-law rheology, Bingham and Herschel–Bulkley models, Maxwell and Kelvin–Voigt models, Oldroyd-type models, thixotropy and rate-dependent response.

Investigate Deborah, Weissenberg, Reynolds and other relevant dimensionless numbers.

Represent time-dependent material behavior through appropriate internal state and constitutive evolution.

Resolve frozen deformation-gradient history and missing relaxation in the volumetric prototype.

Do not use a universal viscosity, rigidity or molecular-freedom slider.

## 10. Generalize multiphase and porous-media mechanics

Research Biot poromechanics, Darcy and non-Darcy transport, Richards' equation, unsaturated effective stress, capillary pressure, permeability evolution, two-phase momentum exchange and multiphase continuum models.

Evaluate finite-volume/material-point coupling for gas–solid and liquid–solid mixtures.

Represent phase-specific velocities and relative transport where physically necessary.

Investigate consolidation, filtration, infiltration, drainage, liquefaction, sedimentation, entrainment and separation as outcomes of shared mechanisms.

Do not implement these outcomes as isolated material-specific features.

## 11. Generalize interfacial mechanics

Research geometric VOF, PLIC, level sets, CLSVOF, ghost-fluid methods, cut cells, front tracking, phase-field interfaces and conservative balanced-force formulations.

Investigate surface tension, curvature, contact angles, wetting, adhesion, capillary pressure, Marangoni stresses, interface breakup, coalescence and interfacial mass-energy transfer.

Distinguish physical interfaces from rendering surfaces.

Validate Laplace pressure, static droplets, capillary rise, contact angles, droplet oscillation, interface transport and spurious-current suppression.

## 12. Implement phase-independent material identity

Implement the generalized physical contract.

Separate:

- Chemical identity.
- Elemental inventory.
- Species composition.
- Constituent amounts.
- Thermodynamic state.
- Phase identity and fractions.
- Microstructure.
- Constitutive state.
- Mechanical history.
- Spatial occupancy.
- Numerical representation.

Do not treat solids, liquids, gases, plasma, granular aggregates, molten substances or porous mixtures as fundamentally separate material identities.

Distinguish thermodynamic phases from microstructural and mechanical regimes.

Support coexistence and state-dependent material behavior.

## 13. Generalize equations of state and thermodynamics

Research ideal and nonideal gases, Tait and stiffened-gas models, Peng–Robinson, Helmholtz-energy formulations, Mie–Grüneisen, Birch–Murnaghan, CALPHAD and tabulated equations of state.

Investigate thermodynamic potential minimization, chemical potential, phase equilibrium, metastability, nucleation and transformation kinetics.

Establish authoritative energy and composition variables with thermodynamically consistent derived properties.

Do not independently evolve incompatible temperature, pressure, volume and energy variables.

Investigate phase boundaries, polymorphism, critical points, solidus and liquidus relationships, pressure-dependent transitions and chemical decomposition.

## 14. Develop a scientific material compiler

Investigate an offline and on-demand pipeline that converts scientific material descriptions into validated computational property models.

Evaluate NIST data, Cantera, CoolProp, REFPROP, IAPWS, CALPHAD databases, pycalphad, OpenCalphad, Reaktoro, PHREEQC and relevant mineral thermodynamic databases.

Investigate:

- Adaptive property tables.
- Thermodynamically consistent interpolation.
- Piecewise polynomial approximation.
- Sparse phase-diagram representation.
- Warm-start equilibrium calculations.
- On-demand caching.
- GPU-compatible property evaluation.
- Uncertainty propagation.
- Validity-range enforcement.

Preserve scientific provenance, units, reference states, assumptions and uncertainty.

Do not invent missing physical properties or extrapolate beyond validated conditions without explicit reporting.

Do not require expensive full-equilibrium calculations for every material point on every time step.

## 15. Generalize energy transport and phase transformations

Research conservative heat conduction, advective energy transport, implicit diffusion, enthalpy methods, Stefan problems, radiative transfer, thermal expansion, latent heat, stress-work and mechanical dissipation.

Support transformations across all validated substances and phases.

Do not privilege water, ice, steam or lava.

A physical transformation must preserve constituent identity unless a chemical reaction occurs.

Maintain consistent mass, energy and momentum accounting during transformations and interfacial exchanges.

## 16. Generalize chemistry and constituent transport

Research conservative species transport, Fickian diffusion, Maxwell–Stefan diffusion, dusty-gas transport, chemical reaction kinetics, Gibbs minimization, reactive transport and appropriate stiff integration.

Investigate BDF, Rosenbrock and other suitable implicit methods.

Establish stoichiometric elemental conservation, nonnegative species amounts and consistent reaction-energy accounting.

Investigate dissolution, precipitation, oxidation, cementation, decomposition and other reactions as applications of shared chemical mechanisms.

Distinguish equilibrium chemistry from finite-rate reaction kinetics.

## 17. Investigate additional physical regimes

Research compressible and low-Mach continuum flow, shock-capturing finite-volume methods, HLL/HLLC solvers, MUSCL, WENO, positivity preservation, turbulence closures and rarefied-gas methods.

Investigate architecture requirements for ionized matter, electromagnetic interactions, plasma and radiation-dominated regimes.

Do not claim support merely because the state schema can describe these conditions.

Implement regimes according to demonstrated scientific need, available data, numerical validity and computational feasibility.

## 18. Generalize adaptive representations

Research block-structured AMR, sparse bricks, conservative prolongation and restriction, refluxing, wavelet error estimates, particle splitting and merging, adaptive integration and multirate coupling.

Separate physical ownership from numerical representation.

Preserve constituent inventories, momentum, energy, relevant stress history, microstructure, phase state and interface geometry across transitions.

Establish validity-gated representation selection.

Refuse transitions that cannot preserve required information within tolerance.

Investigate AMReX and other mature adaptive numerical frameworks as technique references.

## 19. Optimize GPU execution scientifically

Investigate sparse active blocks, Morton ordering, particle binning, workgroup-local accumulation, fused transfers, model batching, capability-dependent state layouts, matrix-free solvers, multigrid, asynchronous execution and GPU-resident rendering.

Evaluate fixed-point and floating-point accumulation, deterministic reductions, quantization, overflow limits and reproducibility.

Measure performance against active degrees of freedom, physical complexity, required accuracy and numerical stability.

Record memory usage, bandwidth, synchronization, readback, solver iterations, p50, p95, p99 and worst-case execution time.

Do not trade scientific correctness for undocumented performance shortcuts.

## 20. Evaluate external implementations

Inspect, build and benchmark appropriate components from wgsparkl, Nexus, Slosh, Rapier, Basilisk, AMReX, OpenFOAM, MOOSE, MFEM, PETSc, LAMMPS, Project Chrono, Cantera, Reaktoro, CoolProp, pycalphad, PHREEQC and SUNDIALS.

Discover additional relevant primary research and reference implementations.

Evaluate reuse, adaptation, direct integration and independent implementation.

Do not reject dependencies categorically.

Do not adopt heavyweight dependencies without evidence.

Record exact versions, licensing, implementation quality, scientific coverage, limitations and reproducible results.

## 21. Establish scientific validation gates

For every major mechanism evaluate:

- Mathematical consistency.
- Conservation.
- Spatial convergence.
- Temporal convergence.
- Numerical stability.
- Physical validation.
- Sensitivity.
- Determinism.
- Computational performance.

Use analytical solutions, manufactured solutions, experimental measurements and independently converged numerical references.

Establish quantitative tolerances.

Distinguish researched, implemented, reproduced, numerically verified, physically validated, integrated and unsupported capabilities.

Do not use visual plausibility or passing implementation-specific regression tests as substitutes for scientific validation.

## 22. Consolidate the architecture

Maintain one coherent physical-state, conservation and exchange framework.

Multiple numerical methods may coexist when their validity and efficiency justify them.

Multiple independent authorities for the same physical matter must not coexist.

Audit duplicated material laws, contact mechanisms, thermal systems, transformation counters, transport operators and environmental interactions.

Retire superseded implementations after validated migration.

Preserve useful reduced-order methods where they remain appropriate.

## 23. Execute the program

Prioritize foundational dependencies:

1. Pressure, contact and numerical correctness.
2. Generalized physical-state implementation.
3. Conservation and energy consistency.
4. Volumetric constitutive mechanics.
5. Thermodynamic and material-property integration.
6. Multiphase and interfacial mechanics.
7. Generalized transport and chemistry.
8. Adaptive GPU execution.
9. Production integration and consolidation.

Run independent research tracks concurrently where their dependencies permit.

Use play3d and watch3d as experimental and regression instruments.

Maintain reproducible benchmarks, source references, decision records and measurable implementation checkpoints.

Continue implementation without requiring approval after every research milestone.

## Primary research starting points

- Implicit formulation of material point method for analysis of incompressible materials: [https://doi.org/10.1016/j.cma.2016.10.013](https://doi.org/10.1016/j.cma.2016.10.013)
- Analysis and mitigation of spatial integration errors for MPM: [https://doi.org/10.1002/nme.7217](https://doi.org/10.1002/nme.7217)
- Inhomogeneous Neumann boundary conditions for MPM and GIMP: [https://doi.org/10.1016/j.compgeo.2024.106494](https://doi.org/10.1016/j.compgeo.2024.106494)
- Variational solid-fluid coupling: [https://www.cs.ubc.ca/labs/imager/tr/2007/Batty_VariationalFluids/](https://www.cs.ubc.ca/labs/imager/tr/2007/Batty_VariationalFluids/)
- Hyperelastic nonlocal granular fluidity in 3D MPM: [https://doi.org/10.1016/j.cma.2022.114904](https://doi.org/10.1016/j.cma.2022.114904)
- Coupled finite-volume and MPM two-phase simulation: [https://www.sciencedirect.com/science/article/pii/S0045782521002772](https://www.sciencedirect.com/science/article/pii/S0045782521002772)
- Phase-field MPM for brittle fracture: [https://doi.org/10.1002/nme.5580](https://doi.org/10.1002/nme.5580)
- Conservative and well-balanced surface tension: [https://doi.org/10.1016/j.jcp.2018.02.049](https://doi.org/10.1016/j.jcp.2018.02.049)
- Three-dimensional multiphase cut-cell methods: [https://doi.org/10.1016/j.jcp.2024.112846](https://doi.org/10.1016/j.jcp.2024.112846)
- Accelerating complex chemical equilibrium calculations: [https://doi.org/10.1016/j.calphad.2021.102380](https://doi.org/10.1016/j.calphad.2021.102380)
- Gibbs-energy minimization for reactive transport: [https://www.sciencedirect.com/science/article/abs/pii/S0309170815002961](https://www.sciencedirect.com/science/article/abs/pii/S0309170815002961)

Expand beyond these references. They are research starting points, not an exhaustive literature review.

## Definition of success

MatterBaby is a scientifically grounded, computationally efficient framework for the evolution and interaction of matter.

Physical identity is independent of phase, behavior and numerical representation.

Applicable mathematical laws determine motion, deformation, interaction, transport and transformation.

Different numerical techniques cooperate through consistent physical state and conservative exchanges.

Natural phenomena and gameplay behaviors emerge from these mechanisms rather than being independently programmed.

Every supported capability has explicit scientific validity, measurable numerical accuracy and documented computational cost.

# **My overall architectural recommendation**

I would start thinking about MatterBaby as having five fundamental architectural layers.

01

**Matter**

Composition, inventories, phases, state and history

02

**Physics**

Constitutive laws, thermodynamics, forces and interactions

03

**Numerics**

Discretization, integration, constraints and solvers

04

**Execution**

GPU scheduling, sparse storage and adaptive resolution

05

**Interface**

Host integration, physical queries, diagnostics and validation

These are conceptual responsibilities, not necessarily five crates or five runtime subsystems.

The greatest danger would be allowing the choice of numerical method to define what matter is capable of doing.

The greatest opportunity is making the numerical methods interchangeable where scientifically justified, while preserving a coherent physical model.

**Research limitations:** This is a broad first-pass literature and architecture review grounded in our inspected `947cc76` repository baseline. I examined published research on MPM, pressure coupling, granular mechanics, fracture, multiphase interfaces, chemical equilibrium and adaptive methods. Some additional techniques and software listed are established candidates that still require individual investigation. I have not benchmarked them, verified every implementation or established that any one technique will meet MatterBaby's GPU performance target.

The biggest immediate finding is that **pressure projection, variational coupling, FV-MPM hybrids, nonlocal granular fluidity and a scientific material compiler** deserve serious experimental attention.

Those five directions could fundamentally improve MatterBaby rather than merely patching its existing behavior.
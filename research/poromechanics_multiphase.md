# Poromechanics and multiphase transport: research note (N6, 2026-12-26)

Status: NOT implemented. This note records what a real
implementation requires, so the capability matrix can stay
honest (both report Unsupported) and the design work is not
redone from zero.

## Poromechanics (Biot / Darcy)

What it is: a porous solid skeleton saturated with pore fluid,
two coupled momentum problems. The skeleton carries effective
stress sigma' = sigma - alpha p I (Biot coefficient alpha);
the fluid moves relative to the skeleton by Darcy's law
q = -(k/mu_f) (grad p - rho_f g), and the coupling closes with
the storage equation (1/M) dp/dt + alpha div(v_s) + div(q) = 0.

What this engine already has that helps:
- per-particle porosity (porc) exists in the particle state and
  aggregates into voxels;
- a pressure projection for free liquid;
- per-species stock accounting that could carry a pore-fluid
  inventory per particle.

What is missing (the real work):
1. A pore-pressure field per particle (or per voxel) with its
   own evolution - the current pressure is a projection
   multiplier for free liquid, not a state variable.
2. An effective-stress split in the constitutive path: the
   return mapping would take sigma' and the total stress would
   add back alpha p. This changes the meaning of every existing
   stress gate; it must be opt-in per material (a Biot fact set)
   and default off.
3. A Darcy flux between neighboring particles/voxels with
   permeability facts (k in m^2) per material - none exist in
   the catalog yet; sand k ~ 1e-11..1e-12 m^2 would be the first
   entry, and it needs a sourced fact, not a placeholder.
4. Consolidation verification: Terzaghi's 1D consolidation
   solution is the gate (excess pore pressure decay vs the
   analytical series). Until a prototype passes that in a
   branch, poromechanics stays Unsupported.

Estimated scope: a multi-day design + implementation item,
comparable to the projection solver itself. It should NOT be
bolted onto the MPM stress loop as a drag term and called
Biot - a drag-only coupling (particles exchanging momentum
with a pore-velocity field) is a legitimate SMALLER step
(two-velocity mixture drag) and is the recommended first
increment when this is picked up.

## Multiphase transport

What it is: multiple immiscible fluids (or fluid + gas) sharing
pore/volume space with surface tension, contact angles, and
relative permeability - capillary pressure curves p_c(S),
fractional flow, phase trapping.

Current state: the engine tracks ONE liquid fraction per
particle (liq) and per-species stock, but phases do not have
independent velocities, pressures, or interfacial forces.
Surface tension reports Unsupported in the capability matrix
and there is no curvature/ Laplace-pressure machinery anywhere.

Honest increments, in order:
1. Two-velocity mixture drag (shared with poromechanics
   step 1): a second particle set (or a per-voxel fluid
   velocity) exchanging momentum with the first by a drag law.
2. Capillary pressure as a state function of saturation for
   voxel pairs, with a sourced p_c(S) curve per material pair.
3. Only then: relative permeability and fractional-flow
   transport.

Each step needs its own analytic gate (capillary rise height
for 2; Buckley-Leverett front for 3). None of this is stubbed:
the code contains no placeholder claiming any of it.

## Fracture model limitations (from the N6 damage increment)

The scalar damage shipped in N6 is intentionally the simplest
defensible model: isotropic (1 - dmg) degradation of both
moduli, driven by max principal Hencky strain, no crack
closure (a fully damaged particle carries no compressive
stress either - real cracks transmit compression when closed),
no damage healing, no length scale (softening is local, so
fracture energy is resolution-dependent - the classic
localization problem; a nonlocal or phase-field formulation
is the known cure and remains Unsupported as
fracture_phasefield in the capability matrix).

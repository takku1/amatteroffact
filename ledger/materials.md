# Material identity, properties and phase response

## Identity and ownership

Earth reference database 2 gives each material a stable text identifier and a fixed numeric wire alias. MaterialDb::handle resolves the text identifier. Registration order, historical layer index and display names have no role in production lookup. Duplicate identifiers and aliases are refused. An unknown handle or wrong generation cannot initialize matter. Transfer-only samples have no thermodynamic state. A production parcel requires material assignment.

Each parcel holds one mass and one material identity. Its constituent inventory is derived from that mass and the database composition. The query index aggregates colocated parcels without replacing the less abundant one. Chemical conversion, independent species transport within a parcel and changes to microstructure are unsupported. The formation, weathering and destruction of minerals cannot be inferred from a material label.

H2O and SiO2 formula weights use [CIAAW abridged atomic weights](https://ciaaw.org/abridged-atomic-weights.htm) H 1.0080, O 15.999 and Si 28.085. The all-record addition and source test measures 20 kg. Nominal H2O accounts for 4 kg, SiO2 for 14 kg, and clay for 2 kg. Elemental accounting explicitly leaves the clay unresolved. Actual rock mineralogy and isotopic variation are outside this data set.

## Initialization and applicability

A missing phase or temperature selects the record's reference value. Explicit overrides can describe metastable states. A temperature is not a phase decision. No conversion occurs unless the host enables a supported phase response. Unknown porosity still uses zero as a nonporous approximation. Named rock grades carry assumed historical strengths. None has enough data for validated elasticity or fracture. Missing mechanical data leaves only kinematics, shared transfers and external loading. MatterTotals reports this mass. Missing heat capacity refuses a regional heat edit in full and emits a refusal event. Thermal totals exclude that mass and identify it separately.

Liquid projection requires a fully mobile fraction and a record supporting the incompressible approximation. This covers only bulk water, melted snow and the nominal silicate melt. It omits viscosity, gas, partial-melt stress and a moving interface traction law. The liquid box cannot support a solidifying or mixed load. An equilibrium phase fraction does not by itself provide rheology.

The elastic branch requires zero melt fraction, density, Young's modulus E and Poisson ratio nu. It uses mu = E / (2 (1 + nu)) and lambda = 2 mu nu / (1 - 2 nu). The loose fine sand record uses 200 ksf (9.576 MPa) and 0.25 from the 160 to 240 ksf range in [FHWA NHI-14-007, table 4.3a](https://www.fhwa.dot.gov/engineering/geotech/pubs/nhi14007.pdf#page=122). This small-strain estimate cannot certify large deformation or granular flow. The two-point compression test checks peak strain and reversal at the predicted discrete frequency. Recovered kinetic energy must be within 1 percent of initial energy. The stress ablation gives 0.0992818021 versus 0.1 m/s. There is no validated plastic or fracture response.

## Thermal model

Specific heat of dry quartz near room temperature is approximated by 44.57 / 0.0600843 J/(kg K) from the 298 K row of [NIST SRD 69](https://webbook.nist.gov/cgi/cbook.cgi?ID=C14808607&Table=on&Type=JANAFS). The silicate melt record retains an uncalibrated historical 1200 J/(kg K). The two ice/water records supply cs = 2093 J/(kg K) and L = 333500 J/kg from [Physics of Glaciers I](https://topex.ucsd.edu/pub/class/geodynamics/HW4_papers/I_Cuffy_chapter6.pdf#page=3). Liquid heat capacity cl = 4186 J/(kg K) is a constant water approximation only.

At fixed reservoir pressure and fraction f, cp(f) = (1-f) cs + f cl. Specific enthalpy h = cp(f) (T - Tref) + L f. One step adds the sum of external heat per selected mass to h. The phase and temperature fields encode h without a second persistent energy field. Non-fusing substances use L = 0. There is no heat exchange between neighbors yet.

For enabled fusion experiments, Tm - Tref = slope (P - 100000 Pa). The pure ice slope is -7.42e-8 K/Pa from [Dynamics of Ice Sheets and Glaciers](https://ocw.hokudai.ac.jp/wp-content/uploads/2016/02/DynamicsOfIce-2005-Note-all.pdf#page=46). The supported experimental pressure interval of 0.1 to 10 MPa restricts the linearization to less than 0.74 K shift. Use near melting only. Absolute pressure is prescribed independently from projection gauge pressure. No compressive work or pressure feedback is implied.

Compute solid and liquid endpoint enthalpies hs and hl at Tm. The equilibrium fraction is zero below hs, one above hl and (h - hs)/(hl - hs) between them. Equilibrium is explicit opt-in. The alternative relaxation model integrates df/dt = (feq - f)/tau for a fixed target over each step. The host supplies tau in seconds. This is a phenomenological rate, not measured nucleation kinetics. Temperature follows from h and the new f. The distinction between conserved quantities and internal order parameters follows the [MOOSE phase-field overview](https://mooseframework.inl.gov/modules/phase_field/Phase_Field_Equations.html). No spatial phase-field solver, chemical potentials, reaction rates, hysteresis or general phase diagram is implemented.

Complete fusion resets the shear reference. Strain energy lost during that reset is not yet booked into heat. Snow has no calibrated stiffness, so deformation during melting is a kinematic history test only. Heating beyond the narrow range, vaporization, pressure-volume work and total energy closure remain unvalidated.

## Validation

- cargo test --test material_state checks the composition inventory, 2400 J deposited into two equal masses with different heat capacities and a 600 kg deformation, melting and refreezing sequence. The explicit equilibrium test reaches half melt at 0 C, full melt at 1 C and solid at -1 C, retains H2O, bounds thermal residual by 1e-5 J and verifies midpoint replay.
- cargo test --test phase_response checks order-independent identity, missing property refusal and distinct fractions at -1 C. The prescribed pressure experiment yields a -0.0742 K coexistence shift at equal enthalpy. The relaxation test supplies tau = 2 s and integrates 1 s using 1, 2, 10 and 100 steps. Fraction error is below 1e-12 and heat residual below 1e-7 J. These are formula checks, not measurements of natural rates.

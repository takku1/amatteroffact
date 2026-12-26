# Material and thermal checkpoint

## Data ownership

Earth data version earth.toml-2026-12-24+fusion1 retains the ten historical records. Handle indices identify registration order. An optional arrangement index describes historical layer ordering and is not a physical parameter. Point initialization and sources take liquid fraction and porosity from the selected definition. Explicit initial phase is respected when thermally consistent. Unknown indices still default to a liquid with zero porosity. Known materials without a fusion law keep their specified fraction. The default temperature is 20 C except that a freezable solid or mixture without supplied temperature starts at its melting temperature. These defaults do not certify a realistic temperature for molten silicate or geological interiors.

Independent constituent masses sum point stock times the registered composition fractions. Unknown stock is reported separately. Labels such as clay are coarse constituents. SiO2 is an assumed proxy for six solid records and molten silicate. Identical chemistry does not establish the same microstructure. The database does not yet supply calibrated rock stiffness, fracture toughness or mineral-equilibrium curves. Earth records inherit assumed facts from earth.toml unless explicitly annotated.

## Ambient pressure fusion

Water and snow records carry thermal parameters. The solver reads properties without branching on names. At the pure-water reference melting temperature Tm = 0 C use specific enthalpy h relative to solid at Tm. Below Tm use h = cs (T - Tm). Across the plateau h = L f. Above Tm use h = L + cl (T - Tm). Invert after adding Q / selected mass in J/kg. The heat edit supplies total power in watts distributed by mass. There is no second stored energy or temperature field.

- cs = 2093 J/(kg K) and L = 333500 J/kg from [Physics of Glaciers I, ice properties](https://topex.ucsd.edu/pub/class/geodynamics/HW4_papers/I_Cuffy_chapter6.pdf#page=3).
- cl = 4186 J/(kg K) is the inherited constant water approximation. Non-fusing material uses the supplied heat_capacity, including 1200 J/(kg K) for molten silicate. Missing heat capacities retain the water proxy and are uncalibrated.
- Near melting only. No salinity, pressure shift, boiling, nucleation, heat diffusion, expansion or phase-dependent volume calibration. At complete fusion the shear reference resets. Strain energy lost there is not yet transferred to heat. Partial melt uses the proxy solid branch. A liquid-only box cannot continue with frozen solids.

## Evidence

cargo test --test material_state. All ten initial records and sources produced 20 kg total with 14 kg nominal SiO2, 4 kg H2O and 2 kg clay. A 2400 J regional heat edit deposited 1200 J per kilogram into two 1 kg samples. Their temperature increases were 1 K and 1200/4186 K.

A two-point 600 kg sample deformed over 1 ms. Applying 168843 J/kg reached half melt at 0 C. Another 170936 J/kg reached liquid at 1 C. Removing 339779 J/kg returned solid at -1 C. Each stage took 1 ms. Heat residual below 1e-5 J, momentum change below 1e-8 kg m/s and 600 kg H2O retained. Mid-melt restore yielded identical continuation bytes. This verifies thermal bookkeeping through prescribed heating and cooling. A Stefan front and total coupled energy balance remain unverified.

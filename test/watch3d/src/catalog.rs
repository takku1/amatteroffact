//! The torture-lab catalog: every experiment Watch3D knows about, runnable or not.
//!
//! Rule: an entry prescribes initial conditions and external forces, never
//! the outcome. What the column backend cannot represent is declared
//! `Spec` with the missing capability — visible, never a fake green. When
//! the volumetric backend lands, entries flip by meeting the same gate.

/// One mechanism or representation power an experiment needs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cap {
    Hydrostatics, OpenWater, Granular, Slope, Silt, Soak, Heat, Phase,
    Contact, Buoyancy, Immiscible, Bond, GravMag, Feed,
    True3D, Cavity, Overhang, Gas, Elastic, Fracture, Compact, Wind,
    GravDir, Vacuum, PoreLiquefy, StagedForce, SlowCreep, OilMat,
}

/// What the production column solver provides today. Everything else is a
/// declared gap, not a silent substitution.
pub const COLUMN_CAPS: &[Cap] = &[
    Cap::Hydrostatics, Cap::OpenWater, Cap::Granular, Cap::Slope, Cap::Silt,
    Cap::Soak, Cap::Heat, Cap::Phase, Cap::Contact, Cap::Buoyancy,
    Cap::Immiscible, Cap::Bond, Cap::GravMag, Cap::Feed,
];

/// One experiment: what we set up, what it needs, how to run it here.
/// `watch` is the live-loop scene id when the column backend can run it;
/// `None` means specified-but-unsupported on every backend so far.
pub struct Spec {
    pub id: &'static str,
    pub name: &'static str,
    pub cat: &'static str,
    pub needs: &'static [Cap],
    pub watch: Option<&'static str>,
}

pub fn supported(s: &Spec) -> bool {
    s.needs.iter().all(|c| COLUMN_CAPS.contains(c))
}

pub fn missing(s: &Spec) -> Vec<Cap> {
    s.needs.iter().copied().filter(|c| !COLUMN_CAPS.contains(c)).collect()
}

pub const SPECS: &[Spec] = &[
    // ---- Water ----
    Spec { id: "dam", name: "Dam break over sand", cat: "Water", needs: &[Cap::OpenWater, Cap::Silt], watch: Some("dam") },
    Spec { id: "tsunami", name: "Long wave from a displaced mound", cat: "Water", needs: &[Cap::OpenWater], watch: Some("tsunami") },
    Spec { id: "waterfall", name: "Waterfall over a cliff edge", cat: "Water", needs: &[Cap::OpenWater, Cap::Feed], watch: Some("waterfall") },
    Spec { id: "drain-vortex", name: "Draining pool over a bottom outlet", cat: "Water", needs: &[Cap::OpenWater, Cap::Feed], watch: Some("drain-vortex") },
    Spec { id: "underwater-jet", name: "Submerged jet into still water", cat: "Water", needs: &[Cap::OpenWater, Cap::Feed], watch: Some("underwater-jet") },
    Spec { id: "hydraulic-jump", name: "Fast shallow flow into a deep pool", cat: "Water", needs: &[Cap::OpenWater, Cap::Slope], watch: Some("hydraulic-jump") },
    Spec { id: "breaking-waves", name: "Sustained breaking surf", cat: "Water", needs: &[Cap::OpenWater, Cap::StagedForce], watch: None },
    Spec { id: "siphon", name: "Siphon over a barrier", cat: "Water", needs: &[Cap::OpenWater, Cap::Cavity], watch: None },
    // ---- Granular ----
    Spec { id: "heap", name: "Poured cone slumps to rest", cat: "Granular", needs: &[Cap::Granular, Cap::Slope], watch: Some("heap") },
    Spec { id: "hourglass", name: "Hourglass through a narrow neck", cat: "Granular", needs: &[Cap::Granular], watch: Some("hourglass") },
    Spec { id: "sandcastle", name: "Bonded tower washed at its base", cat: "Granular", needs: &[Cap::Granular, Cap::Bond, Cap::OpenWater], watch: Some("sandcastle") },
    Spec { id: "buried-extract", name: "Crate buried in sand, pulled out", cat: "Granular", needs: &[Cap::Granular, Cap::Contact], watch: Some("buried-extract") },
    Spec { id: "quicksand", name: "Load on upward-seeping saturated sand", cat: "Granular", needs: &[Cap::Granular, Cap::PoreLiquefy], watch: None },
    Spec { id: "segregation", name: "Mixed grains shaken into layers", cat: "Granular", needs: &[Cap::Granular, Cap::StagedForce], watch: None },
    // ---- Geology ----
    Spec { id: "cliff-collapse", name: "Over-steepened cliff face", cat: "Geology", needs: &[Cap::Granular, Cap::Slope], watch: Some("cliff-collapse") },
    Spec { id: "landslide", name: "Steep mud slope under rain", cat: "Geology", needs: &[Cap::Slope, Cap::Soak, Cap::Feed], watch: Some("landslide") },
    Spec { id: "sinkhole", name: "Roof over an excavated void", cat: "Geology", needs: &[Cap::Slope, Cap::Feed], watch: Some("sinkhole") },
    Spec { id: "cave-formation", name: "Dissolution cavity growth", cat: "Geology", needs: &[Cap::Cavity, Cap::Soak], watch: None },
    Spec { id: "tunnel-collapse", name: "Tunnel under increasing load", cat: "Geology", needs: &[Cap::Cavity, Cap::True3D], watch: None },
    Spec { id: "rockfall", name: "Boulders down a talus slope", cat: "Geology", needs: &[Cap::Contact, Cap::Slope], watch: Some("rolling-boulder") },
    Spec { id: "sediment-fan", name: "Fan built by a laden inflow", cat: "Geology", needs: &[Cap::OpenWater, Cap::Silt], watch: Some("muddy-river") },
    // ---- Thermal ----
    Spec { id: "lava", name: "Lava tongue into water", cat: "Thermal", needs: &[Cap::Heat, Cap::Phase, Cap::Feed], watch: Some("lava") },
    Spec { id: "freezing-lake", name: "Still lake under a cold snap", cat: "Thermal", needs: &[Cap::OpenWater, Cap::Phase], watch: Some("freezing-lake") },
    Spec { id: "melting-ice", name: "Ice cover under warm air", cat: "Thermal", needs: &[Cap::Phase, Cap::Heat], watch: Some("melting-ice") },
    Spec { id: "thermal-shock", name: "Hot rock quenched, fracture check", cat: "Thermal", needs: &[Cap::Heat, Cap::Fracture], watch: None },
    Spec { id: "magma-intrusion", name: "Magma fed beneath rock cover", cat: "Thermal", needs: &[Cap::Heat, Cap::True3D], watch: None },
    Spec { id: "rain", name: "Storm film soaks a slope", cat: "Thermal", needs: &[Cap::Soak, Cap::Feed], watch: Some("rain") },
    // ---- Rigid bodies ----
    Spec { id: "seiche", name: "Seiche plus a floating crate", cat: "Rigid", needs: &[Cap::Hydrostatics, Cap::Buoyancy, Cap::Contact], watch: Some("seiche") },
    Spec { id: "density-sweep", name: "Five crates, one water, five fates", cat: "Rigid", needs: &[Cap::Buoyancy, Cap::Contact], watch: Some("density-sweep") },
    Spec { id: "sinking-ship", name: "Overloaded hull goes down", cat: "Rigid", needs: &[Cap::Buoyancy, Cap::Contact], watch: Some("sinking-ship") },
    Spec { id: "rolling-boulder", name: "Dense crate down a rock slope", cat: "Rigid", needs: &[Cap::Contact, Cap::Slope], watch: Some("rolling-boulder") },
    Spec { id: "rotating-wheel", name: "Submerged wheel under torque", cat: "Rigid", needs: &[Cap::Contact, Cap::StagedForce], watch: None },
    Spec { id: "stacked-blocks", name: "Dry-stone stack under load", cat: "Rigid", needs: &[Cap::Contact, Cap::True3D], watch: None },
    // ---- Elasticity (all specified, none runnable on columns) ----
    Spec { id: "bending-beam", name: "Beam under a midspan load", cat: "Elastic", needs: &[Cap::Elastic], watch: None },
    Spec { id: "bouncing-ball", name: "Ball dropped on rock", cat: "Elastic", needs: &[Cap::Elastic, Cap::Contact], watch: None },
    Spec { id: "compressed-spring", name: "Spring charged and released", cat: "Elastic", needs: &[Cap::Elastic, Cap::StagedForce], watch: None },
    Spec { id: "twisting-rod", name: "Rod torqued to failure", cat: "Elastic", needs: &[Cap::Elastic, Cap::Fracture], watch: None },
    Spec { id: "stretched-membrane", name: "Membrane pressed to burst", cat: "Elastic", needs: &[Cap::Elastic, Cap::True3D], watch: None },
    Spec { id: "buckling-column", name: "Slender column under axial load", cat: "Elastic", needs: &[Cap::Elastic], watch: None },
    // ---- Fracture (all specified) ----
    Spec { id: "shattering-glass", name: "Brittle sheet under impact", cat: "Fracture", needs: &[Cap::Fracture], watch: None },
    Spec { id: "cracking-ice", name: "Lake ice under a point load", cat: "Fracture", needs: &[Cap::Fracture, Cap::Phase], watch: None },
    Spec { id: "collapsing-bridge", name: "Bonded span past its load", cat: "Fracture", needs: &[Cap::Fracture, Cap::Bond, Cap::Overhang], watch: None },
    Spec { id: "rock-impact", name: "Brittle rock struck hard", cat: "Fracture", needs: &[Cap::Fracture, Cap::Contact], watch: None },
    Spec { id: "progressive-collapse", name: "One bent fails, then the next", cat: "Fracture", needs: &[Cap::Fracture, Cap::StagedForce], watch: None },
    // ---- Pressure (all specified) ----
    Spec { id: "deep-compression", name: "Water column under its own weight", cat: "Pressure", needs: &[Cap::Hydrostatics, Cap::Compact], watch: None },
    Spec { id: "bursting-vessel", name: "Sealed vessel past burst", cat: "Pressure", needs: &[Cap::Gas, Cap::Cavity], watch: None },
    Spec { id: "pressure-chamber", name: "Chamber held at working pressure", cat: "Pressure", needs: &[Cap::Gas, Cap::True3D], watch: None },
    Spec { id: "hydraulic-piston", name: "Piston driven by fluid pressure", cat: "Pressure", needs: &[Cap::Hydrostatics, Cap::True3D], watch: None },
    Spec { id: "implosion", name: "Void crushed by outside pressure", cat: "Pressure", needs: &[Cap::Cavity, Cap::Compact], watch: None },
    // ---- Gases (all specified: no gas phase in the engine) ----
    Spec { id: "hot-air-rise", name: "Hot air pocket in cold air", cat: "Gas", needs: &[Cap::Gas], watch: None },
    Spec { id: "smoke-plume", name: "Buoyant plume from a hot source", cat: "Gas", needs: &[Cap::Gas, Cap::Heat], watch: None },
    Spec { id: "expanding-gas", name: "Charged volume released", cat: "Gas", needs: &[Cap::Gas, Cap::Cavity], watch: None },
    Spec { id: "trapped-air", name: "Air pocket under a rapid fill", cat: "Gas", needs: &[Cap::Gas, Cap::OpenWater], watch: None },
    Spec { id: "underwater-bubbles", name: "Bubble stream through water", cat: "Gas", needs: &[Cap::Gas, Cap::Buoyancy], watch: None },
    Spec { id: "convection-cell", name: "Heated chamber overturning", cat: "Gas", needs: &[Cap::Gas, Cap::Heat], watch: None },
    // ---- Multiphase ----
    Spec { id: "oil-water", name: "Oil and water left to separate", cat: "Multiphase", needs: &[Cap::Immiscible, Cap::OilMat], watch: None },
    Spec { id: "muddy-river", name: "Laden inflow builds its fan", cat: "Multiphase", needs: &[Cap::OpenWater, Cap::Silt, Cap::Feed], watch: Some("muddy-river") },
    Spec { id: "wet-sand-drying", name: "Soaked sand under hard sun", cat: "Multiphase", needs: &[Cap::Soak, Cap::Heat], watch: Some("wet-sand-drying") },
    Spec { id: "thin-film", name: "Centimeter film running off a slab", cat: "Multiphase", needs: &[Cap::OpenWater, Cap::Slope], watch: Some("thin-film") },
    Spec { id: "foam", name: "Foam cap on agitated water", cat: "Multiphase", needs: &[Cap::Gas, Cap::OpenWater], watch: None },
    Spec { id: "boiling-pot", name: "Sustained boil over heat", cat: "Multiphase", needs: &[Cap::Phase, Cap::Gas], watch: None },
    // ---- Erosion ----
    Spec { id: "meander", name: "Rain-fed slope finds its channels", cat: "Erosion", needs: &[Cap::OpenWater, Cap::Silt, Cap::Soak, Cap::Feed], watch: Some("meander") },
    Spec { id: "coastal", name: "Slosh against a sand beach", cat: "Erosion", needs: &[Cap::OpenWater, Cap::Silt], watch: Some("coastal") },
    Spec { id: "waterfall-undercut", name: "Plunge pool eats the lip", cat: "Erosion", needs: &[Cap::OpenWater, Cap::Feed, Cap::Slope], watch: Some("waterfall") },
    Spec { id: "wind-dunes", name: "Dune field under steady wind", cat: "Erosion", needs: &[Cap::Granular, Cap::Wind], watch: None },
    Spec { id: "gully", name: "Gullies cut by a storm burst", cat: "Erosion", needs: &[Cap::Soak, Cap::Silt, Cap::Feed], watch: Some("rain") },
    // ---- Volumetric geometry (all specified: columns cannot hold them) ----
    Spec { id: "twin-tunnels", name: "Two intersecting tunnels", cat: "Volumetric", needs: &[Cap::Cavity, Cap::True3D], watch: None },
    Spec { id: "hollow-sphere", name: "Sealed hollow sphere under load", cat: "Volumetric", needs: &[Cap::Cavity, Cap::True3D], watch: None },
    Spec { id: "natural-arch", name: "Free-standing rock arch", cat: "Volumetric", needs: &[Cap::Overhang, Cap::True3D], watch: None },
    Spec { id: "porous-rock", name: "Flow through connected pores", cat: "Volumetric", needs: &[Cap::Soak, Cap::True3D], watch: None },
    Spec { id: "underground-lake", name: "Lake with a rock roof", cat: "Volumetric", needs: &[Cap::Cavity, Cap::OpenWater], watch: None },
    Spec { id: "suspended-drop", name: "Liquid held with no bed", cat: "Volumetric", needs: &[Cap::True3D, Cap::GravMag], watch: None },
    // ---- Extreme environments ----
    Spec { id: "zero-g", name: "Pond and heap with gravity off", cat: "Extreme", needs: &[Cap::GravMag], watch: Some("zero-g") },
    Spec { id: "lunar-g", name: "Same heap under lunar gravity", cat: "Extreme", needs: &[Cap::GravMag], watch: Some("lunar-g") },
    Spec { id: "sideways-g", name: "Hillside with tilted gravity", cat: "Extreme", needs: &[Cap::GravDir, Cap::Slope], watch: None },
    Spec { id: "centrifuge", name: "Chamber spun to high load", cat: "Extreme", needs: &[Cap::GravDir, Cap::StagedForce], watch: None },
    Spec { id: "vacuum", name: "Contact with no air to push", cat: "Extreme", needs: &[Cap::Vacuum, Cap::Contact], watch: None },
    // ---- Numerical stress ----
    Spec { id: "big-dam", name: "Dam break on a 128-wide world", cat: "Stress", needs: &[Cap::OpenWater, Cap::Silt], watch: Some("big-dam") },
    Spec { id: "impact-battery", name: "Repeated drops onto one bed", cat: "Stress", needs: &[Cap::Contact, Cap::StagedForce], watch: None },
    // ---- Long duration (all specified: need staged forcing or creep) ----
    Spec { id: "glacier", name: "Ice tongue creeping downhill", cat: "Long", needs: &[Cap::Phase, Cap::SlowCreep], watch: None },
    Spec { id: "freeze-thaw", name: "Repeated freeze-thaw of wet ground", cat: "Long", needs: &[Cap::Phase, Cap::StagedForce], watch: None },
    Spec { id: "seasonal-flood", name: "Flood, dry, flood again", cat: "Long", needs: &[Cap::OpenWater, Cap::StagedForce], watch: None },
    Spec { id: "compaction", name: "Sediment pressed over time", cat: "Long", needs: &[Cap::Granular, Cap::Compact], watch: None },
    // ---- Combined experiments (flagships; all specified until volumetric) ----
    Spec { id: "buried-ship", name: "The Buried Ship: sink, fill, bury, expose", cat: "Combined", needs: &[Cap::Buoyancy, Cap::Silt, Cap::True3D], watch: None },
    Spec { id: "hollow-mountain", name: "The Hollow Mountain: rain into caverns", cat: "Combined", needs: &[Cap::Soak, Cap::Cavity], watch: None },
    Spec { id: "volcano-island", name: "The Volcano Island: magma breaches sea", cat: "Combined", needs: &[Cap::Heat, Cap::Phase, Cap::True3D], watch: None },
    Spec { id: "breaking-glacier", name: "The Breaking Glacier: flow, calve, melt", cat: "Combined", needs: &[Cap::Phase, Cap::Fracture, Cap::Buoyancy], watch: None },
    Spec { id: "flooded-city", name: "The Flooded City: water, debris, air pockets", cat: "Combined", needs: &[Cap::OpenWater, Cap::Gas, Cap::True3D], watch: None },
    Spec { id: "blender", name: "The Material Blender: rotating mixed chamber", cat: "Combined", needs: &[Cap::Granular, Cap::StagedForce, Cap::True3D], watch: None },
    Spec { id: "zero-g-lab", name: "The Zero-G Lab: liquid meets grains meets solid", cat: "Combined", needs: &[Cap::GravMag, Cap::True3D], watch: None },
    Spec { id: "unstable-valley", name: "The Unstable Valley: everything at once", cat: "Combined", needs: &[Cap::Soak, Cap::Cavity, Cap::Slope, Cap::True3D], watch: None },
];

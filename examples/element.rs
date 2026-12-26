//! A world with one element, no Earth preset and no gravitational field.
use matterbaby::{Aabb,Advance,Edit,Vec3,World,WorldConfig,Snapshot,backends::volumetric::VolumetricSparse,materials::{MaterialDb,Fact,Basis,PhaseFrac}};
fn main()->matterbaby::foundation::Result<()>{
let mut db=MaterialDb::new("copper-calorimetry-1");
let cp=24.47/0.063546;
let copper=db.register_element("copper.sample",240,"Cu",24.85,
    PhaseFrac{solid:1.,liquid:0.,gas:0.},vec![Fact{
    name:"heat_capacity".into(),value:cp,unit:"J/(kg K)".into(),basis:Basis::Derived,
    source:Some("NIST SRD 69 copper, 298 K, 24.47 J/(mol K), 63.546 g/mol".into()),
    valid:Some("Room temperature, small heat increment".into()),uncertainty:None
}])?;
let build=||->matterbaby::foundation::Result<_>{
    Ok(World::new(VolumetricSparse::with_materials(1.,db.clone(),Vec3::ZERO)?,WorldConfig::default()))
};
let mut world=build()?;
let region=Aabb::new(Vec3::ZERO,Vec3::new(1.,1.,1.));
world.stage(Edit::AddMatter{region,material:copper,mass_kg:2.,phase:None,temp_c:None});
world.stage(Edit::Heat{region,watts:2000.});
world.advance(Advance{requested:0.01});
let snapshot=Snapshot::decode(&world.save().encode())?;
let mut replay=build()?;
replay.restore(&snapshot)?;
let t=replay.query_point(region.center()).unwrap().celsius.unwrap();
assert!((t-24.85-20./(2.*cp)).abs()<1e-10);
assert_eq!(replay.backend().matter_totals().element_kg["Cu"],2.);
println!("2 kg Cu, 20 J input, final temperature {t:.8} C");
Ok(())
}

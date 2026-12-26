use matterbaby::{Aabb,Advance,Edit,Vec3,World,WorldConfig,Snapshot,backends::volumetric::VolumetricSparse,materials::{MaterialDb,Fact,Basis,PhaseFrac}};
fn catalog(cp:f64)->MaterialDb{
let mut db=MaterialDb::new("isolated-calorimeter");
db.register_element("sample-a",4096,"X",15.,PhaseFrac{solid:1.,liquid:0.,gas:0.},vec![
 Fact{name:"heat_capacity".into(),unit:"J/(kg K)".into(),value:cp,basis:Basis::Assumed,valid:None,source:Some("manufactured calorimeter".into()),uncertainty:None}
]).unwrap();
db.register_element("sample-b",1,"Y",25.,PhaseFrac{solid:0.,liquid:1.,gas:0.},vec![]).unwrap();
db
}
#[test]
fn worlds_use_only_the_supplied_properties_and_restore_checks_contents(){
let make=|db| World::new(VolumetricSparse::with_materials(1.,db,Vec3::ZERO).unwrap(),WorldConfig::default());
let r=Aabb::new(Vec3::ZERO,Vec3::new(1.,1.,1.));
let mut a=make(catalog(100.));
let mut b=make(catalog(200.));
for (w,delta) in [(&mut a,1.),(&mut b,0.5)] {
let db=w.backend().materials();
assert_eq!(db.defs.len(),2);
assert!(db.handle("h2o.bulk").is_none());
let h=db.handle("sample-a").unwrap();
w.stage(Edit::AddMatter{region:r,material:h,mass_kg:2.,temp_c:None,phase:None});
w.stage(Edit::Heat{region:r,watts:20000.});
w.advance(Advance{requested:0.01});
let t=w.query_point(r.center()).unwrap().celsius.unwrap();
assert!((t-15.-delta).abs()<1e-10);
let totals=w.backend().matter_totals();
assert_eq!(totals.element_kg["X"],2.);
assert_eq!(totals.momentum,Vec3::ZERO);
}
let saved=Snapshot::decode(&a.save().encode()).unwrap();
assert_eq!(saved.header.material_db_version,"isolated-calorimeter");
let before=b.save().encode();
assert!(b.restore(&saved).is_err());
assert_eq!(before,b.save().encode());
let mut db=catalog(100.);
db.defs.reverse();
let mut c=make(db);
c.restore(&saved).unwrap();
assert_eq!(a.save().encode(),c.save().encode());
}
#[test]
fn invalid_properties_or_unknown_state_are_not_silently_replaced(){
for cp in [0.,-3.,f64::NAN]{
 assert!(VolumetricSparse::with_materials(1.,catalog(cp),Vec3::ZERO).is_err());
}
let mut db=catalog(1.);
db.defs[0].composition.phase=PhaseFrac::default();
assert!(VolumetricSparse::with_materials(1.,db,Vec3::ZERO).is_err());
let mut db=catalog(1.);
db.defs[0].facts[0].unit="J/mol".into();
assert!(VolumetricSparse::with_materials(1.,db,Vec3::ZERO).is_err());
}
#[test]
fn formulas_use_supplied_atomic_masses_and_counts(){
let mut db=MaterialDb::new("example");
db.define_formula("AX2",&[("A",1,12.),("X",2,4.)]).unwrap();
assert_eq!(db.formulae["AX2"],vec![("A".into(),0.6),("X".into(),0.4)]);
assert!(db.define_formula("AX2",&[("B",1,1.)]).is_err());
}

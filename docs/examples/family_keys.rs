//! A key of each family of groups, read from its symbol: the order of a point group, the number of
//! a group with translations.

use symcrys::crystal_classes::CrystalClass;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;

fn main() -> Result<(), symcrys::Error> {
    let line_point_group: LinePointGroup = "m".parse()?;
    let order = line_point_group.order();
    println!("point group of the line {line_point_group}: order {order}");
    let line_group: LineGroup = "pm".parse()?;
    println!("line group {line_group}: number {}", line_group.number());
    let plane_point_group: PlanePointGroup = "4mm".parse()?;
    let order = plane_point_group.order();
    println!("plane point group {plane_point_group}: order {order}");
    let frieze_group: FriezeGroup = "p2mg".parse()?;
    println!(
        "frieze group {frieze_group}: number {}",
        frieze_group.number()
    );
    let plane_group: PlaneGroup = "p4mm".parse()?;
    println!("plane group {plane_group}: number {}", plane_group.number());
    let crystal_class: CrystalClass = "m-3m".parse()?;
    println!(
        "crystal class {crystal_class}: order {}",
        crystal_class.order()
    );
    let magnetic: MagneticPointGroup = "4/m'm'm'".parse()?;
    println!(
        "magnetic point group {magnetic}: order {}",
        magnetic.order()
    );
    Ok(())
}

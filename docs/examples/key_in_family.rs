//! The family decides how a symbol is read: -1 on the line and in space, 32 as a crystal class and
//! as a magnetic point group.

use symcrys::crystal_classes::CrystalClass;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::MagneticPointGroup;

fn main() -> Result<(), symcrys::Error> {
    let line: LinePointGroup = "-1".parse()?;
    println!("-1 as a point group of the line: {line}");
    let space: CrystalClass = "-1".parse()?;
    println!("-1 as a crystal class: {space}");
    for text in ["32", "321'", "32'"] {
        let group: MagneticPointGroup = text.parse()?;
        let kind = match group {
            MagneticPointGroup::White(_) => "White",
            MagneticPointGroup::Grey(_) => "Grey",
            MagneticPointGroup::BlackWhite(_) => "BlackWhite",
        };
        let (class, order) = (group.crystal_class(), group.order());
        println!("{text} as a magnetic point group: {kind}, crystal class {class}, order {order}");
    }
    Ok(())
}

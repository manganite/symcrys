//! The point group of a list of point operations: those of -4m2, a setting of -42m; and three
//! generators of m-3m in a primitive basis of the lattice F, where the group has no setting.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{AffineGroup, AffineOp, Error};

/// The group that the operations of the triplets, separated by spaces, generate.
fn closed(text: &str) -> Result<AffineGroup<3>, Error> {
    let operations = text
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<Vec<AffineOp<3>>, _>>()?;
    AffineGroup::new(&operations)
}

fn main() -> Result<(), Error> {
    let group = closed("x,y,z -x,-y,z y,-x,-z -y,x,-z x,-y,z -x,y,z y,x,-z -y,-x,-z")?;
    let found = group.point_group()?;
    let setting = found.setting().expect("the axes are those of ITA");
    println!("{}, setting {setting}", found.key());
    let change = found.change_from_standard();
    println!("  change from the standard setting {change}");
    let class: CrystalClass = "-42m".parse()?;
    let standard = class.standard_setting().operations();
    let operations = group.point_group_map().operations();
    for (op, &k) in operations.iter().zip(found.correspondence()) {
        println!("  {op} from {}", standard[k]);
    }

    let found = closed("z,x,y x+y+z,-z,-x -x,-y,-z")?.point_group()?;
    let named = match found.setting() {
        None => "no setting".to_owned(),
        Some(setting) => format!("setting {setting}"),
    };
    println!("{}, {named}", found.key());
    let change = found.change_from_standard();
    println!("  change from the standard setting {change}");
    println!("  its inverse {}", change.inverse()?);
    Ok(())
}

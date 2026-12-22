//! The point group of the space group P3₁21 of quartz, given by its operations, and the
//! properties that this point group allows.

use symcrys::{AffineGroup, AffineOp};

fn main() -> Result<(), symcrys::Error> {
    let operations = [
        "x,y,z",
        "-y,x-y,z+1/3",
        "-x+y,-x,z+2/3",
        "y,x,-z",
        "x-y,-y,-z+2/3",
        "-x,-x+y,-z+1/3",
    ]
    .iter()
    .map(|text| text.parse::<AffineOp<3>>())
    .collect::<Result<Vec<_>, _>>()?;
    let point_group = AffineGroup::new(&operations)?.point_group()?;
    let class = point_group.key();
    let setting = point_group
        .setting()
        .expect("the linear parts are those of a setting of 32");
    println!("point group {class}, setting {setting}");
    for property in class.allowed_properties() {
        println!("  {property}");
    }
    Ok(())
}

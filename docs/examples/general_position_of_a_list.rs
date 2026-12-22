//! The general position of P4₂/mnm typed in from the printed tables, as a group: whether the list
//! is complete, and its point group; and the same list with one coordinate of (3) mistyped.

use symcrys::{AffineGroup, AffineOp};

const GENERAL_POSITION: &str = "
    x,y,z                  -x,-y,z                -y+1/2,x+1/2,z+1/2    y+1/2,-x+1/2,z+1/2
    -x+1/2,y+1/2,-z+1/2    x+1/2,-y+1/2,-z+1/2    y,x,-z                -y,-x,-z
    -x,-y,-z               x,y,-z                 y+1/2,-x+1/2,-z+1/2   -y+1/2,x+1/2,-z+1/2
    x+1/2,-y+1/2,z+1/2     -x+1/2,y+1/2,z+1/2     -y,-x,z               y,x,z
";

fn main() -> Result<(), symcrys::Error> {
    let mistyped = GENERAL_POSITION.replace("-y+1/2,x+1/2,z+1/2", "-y+1/2,x,z+1/2");
    for (name, text) in [("as printed", GENERAL_POSITION), ("mistyped", &mistyped)] {
        let operations = text
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<AffineOp<3>>, _>>()?;
        let group = AffineGroup::new(&operations)?;
        let complete = if group.is_complete() {
            "complete"
        } else {
            "not complete"
        };
        println!(
            "{name}: {} operations, {complete}",
            group.operations().len()
        );
        let elements = group.reduced_operations().len();
        println!("  {elements} operations modulo the lattice");
        let point_group = group.point_group()?;
        let setting = point_group.setting().expect("the axes are those of ITA");
        println!("  point group {}, setting {setting}", point_group.key());
    }
    Ok(())
}

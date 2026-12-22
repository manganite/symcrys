//! The change of coordinates from the standard setting to a setting: its basis vectors in the
//! basis of the standard setting, its origin, and the operations it carries over.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{Rational, Vector};

/// The components of a vector, separated by spaces.
fn joined(vector: Vector<Rational, 3>) -> String {
    let components = vector.components().map(|x| x.to_string());
    components.join(" ")
}

fn main() -> Result<(), symcrys::Error> {
    let d3: CrystalClass = "32".parse()?;
    for &setting in &d3.settings()[1..] {
        let change = setting.change_from_standard();
        let linear = change.linear_part();
        println!("{setting}:");
        for (name, j) in [("a'", 0), ("b'", 1), ("c'", 2)] {
            println!("  {name} = {}", joined(linear.column(j)));
        }
        println!("  origin {}", joined(*change.origin_shift()));
        let standard = d3.standard_setting().operations();
        let mut found = 0;
        for op in standard {
            if setting.operations().contains(&op.transformed(change)?) {
                found += 1;
            }
        }
        let count = standard.len();
        println!("  {found} of {count} operations of the standard setting carried over");
    }
    Ok(())
}

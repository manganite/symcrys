//! The operations of a setting in their order, numbered from 1 as in a general position, and the
//! numbers of its generators: of the crystal class -42m and of the plane group p4gm.

use std::fmt::Display;

use symcrys::crystal_classes::CrystalClass;
use symcrys::plane_groups::PlaneGroup;

/// Prints the operations with their numbers, and the numbers of the generators among them.
fn print<O: Display + PartialEq>(setting: impl Display, operations: &[O], generators: &[O]) {
    println!("{setting}");
    for (i, op) in operations.iter().enumerate() {
        println!("  ({}) {op}", i + 1);
    }
    for generator in generators {
        let place = operations.iter().position(|op| op == generator);
        let place = place.expect("a generator is an operation of the group");
        println!("  generator ({})", place + 1);
    }
}

fn main() -> Result<(), symcrys::Error> {
    let class = "-42m".parse::<CrystalClass>()?.standard_setting();
    print(class, class.operations(), class.generators());
    let plane = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    print(plane, plane.operations(), plane.generators());
    Ok(())
}

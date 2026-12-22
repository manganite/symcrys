//! The properties that groups allow: the crystal class of quartz, and its grey and its white group;
//! the magnetic groups of the class -3m; and the number of the magnetic point groups that allow
//! each time-odd property.

use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{CatalogueKey, MagneticTensorProperty, TimeParity};

/// The names of properties, or "none".
fn names<P: ToString>(properties: &[P]) -> String {
    if properties.is_empty() {
        return "none".to_string();
    }
    let names: Vec<String> = properties.iter().map(ToString::to_string).collect();
    names.join(", ")
}

fn main() -> Result<(), symcrys::Error> {
    let quartz: CrystalClass = "32".parse()?;
    println!(
        "crystal class {quartz}: {}",
        names(quartz.allowed_properties())
    );
    for symbol in ["321'", "32", "-3m1'", "-3m", "-3m'", "-3'm'", "-3'm"] {
        let group: MagneticPointGroup = symbol.parse()?;
        println!(
            "magnetic point group {group}: {}",
            names(group.allowed_properties())
        );
    }
    for property in MagneticTensorProperty::ALL {
        if property.spec().time_parity() == TimeParity::Even {
            continue;
        }
        let groups = MagneticPointGroup::ALL.iter();
        let count = groups
            .filter(|group| group.allows_property(property))
            .count();
        println!("{property}: {count} groups");
    }
    Ok(())
}

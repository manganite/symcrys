//! The keys of a family in their order, and what the operations of a group decide.

use symcrys::CatalogueKey;
use symcrys::crystal_classes::CrystalClass;

/// The symbols of the classes that have a property, separated by spaces.
fn those(property: fn(CrystalClass) -> bool) -> String {
    let classes = CrystalClass::ALL.iter().filter(|&&c| property(c));
    classes
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() -> Result<(), symcrys::Error> {
    let count = CrystalClass::ALL.len();
    println!("{count} crystal classes: {}", those(|_| true));
    println!(
        "centrosymmetric: {}",
        those(CrystalClass::is_centrosymmetric)
    );
    println!("polar: {}", those(CrystalClass::is_polar));
    println!("enantiomorphic: {}", those(CrystalClass::is_enantiomorphic));
    let c3v: CrystalClass = "3m".parse()?;
    let schoenflies = c3v.schoenflies_symbol();
    println!(
        "{c3v}: Schoenflies {schoenflies}, Laue class {}",
        c3v.laue_class()
    );
    Ok(())
}

//! The magnetic point groups of the crystal class -3m: the white, the grey and the three
//! black-and-white groups, each with its order, Schoenflies and Shubnikov symbol.

use symcrys::CatalogueKey;
use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::MagneticPointGroup;

fn main() -> Result<(), symcrys::Error> {
    let class: CrystalClass = "-3m".parse()?;
    for &group in MagneticPointGroup::ALL {
        if group.crystal_class() != class {
            continue;
        }
        let kind = match group {
            MagneticPointGroup::White(_) => "white",
            MagneticPointGroup::Grey(_) => "grey",
            MagneticPointGroup::BlackWhite(_) => "black-and-white",
        };
        println!(
            "{group}: {kind}, {} operations, {}, {}",
            group.order(),
            group.schoenflies_symbol(),
            group.shubnikov_symbol()
        );
    }
    Ok(())
}

//! The text of a setting, read back as the same setting: a qualifier only where the full symbol
//! alone names another setting.

use std::fmt::Display;
use std::str::FromStr;

use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{CatalogueKey, Error, Setting};

/// Whether each setting is read back from its text as the same setting.
fn read_back<K>(settings: &[Setting<K>]) -> Result<bool, Error>
where
    Setting<K>: FromStr<Err = Error> + Display + PartialEq,
{
    for setting in settings {
        if setting.to_string().parse::<Setting<K>>()? != *setting {
            return Ok(false);
        }
    }
    Ok(true)
}

fn main() -> Result<(), Error> {
    let texts = [
        "3 2, rhombohedral axes",
        "321",
        "-3 2/m",
        "\u{2212}3m, Rhombohedral  Axes",
    ];
    for text in texts {
        let setting: Setting<CrystalClass> = text.parse()?;
        let (number, key) = (setting.number(), setting.key());
        println!("{text}: setting {number} of {key}, written {setting}");
    }

    let classes: Vec<_> = CrystalClass::ALL
        .iter()
        .flat_map(|c| c.settings())
        .copied()
        .collect();
    assert!(read_back(&classes)?);
    println!(
        "{} settings of the crystal classes read back from their texts",
        classes.len()
    );
    let magnetic: Vec<_> = MagneticPointGroup::ALL
        .iter()
        .flat_map(|g| g.settings())
        .copied()
        .collect();
    assert!(read_back(&magnetic)?);
    let count = magnetic.len();
    println!("{count} settings of the magnetic point groups read back from their texts");
    Ok(())
}

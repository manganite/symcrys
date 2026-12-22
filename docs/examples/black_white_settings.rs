//! The settings of three black-and-white point groups: symbol, full symbol, and the change from
//! the standard setting.

use symcrys::magnetic_point_groups::MagneticPointGroup;

fn main() -> Result<(), symcrys::Error> {
    for symbol in ["2'm'm", "4'/mmm'", "-3'm'"] {
        let group: MagneticPointGroup = symbol.parse()?;
        println!("{group}");
        for setting in group.settings() {
            println!(
                "  {}: {}, {}; change {}",
                setting.number(),
                setting.symbol(),
                setting.full_symbol(),
                setting.change_from_standard()
            );
        }
    }
    Ok(())
}

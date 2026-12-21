//! The settings of a group in their order, the standard setting first: their numbers, their short
//! and full symbols, and the axes or the unique axis that tell them apart.

use symcrys::crystal_classes::CrystalClass;
use symcrys::plane_point_groups::PlanePointGroup;

fn main() -> Result<(), symcrys::Error> {
    for setting in "-3m".parse::<CrystalClass>()?.settings() {
        let axes = setting.axes().expect("a trigonal class has axes");
        let standard = if setting.is_standard() {
            " (standard)"
        } else {
            ""
        };
        let (symbol, full) = (setting.symbol(), setting.full_symbol());
        // The axes are printed by the name of their member until the axial system has a text form.
        let axes = format!("{axes:?}").to_lowercase();
        println!(
            "-3m, setting {}{standard}: {symbol}, full symbol {full}, {axes} axes",
            setting.number()
        );
    }
    for setting in "2/m".parse::<CrystalClass>()?.settings() {
        let axis = setting
            .unique_axis()
            .expect("a monoclinic class has a unique axis");
        let (symbol, full) = (setting.symbol(), setting.full_symbol());
        println!(
            "2/m, setting {}: {symbol}, full symbol {full}, unique axis {}",
            setting.number(),
            axis.letter()
        );
    }
    for plane in "3m".parse::<PlanePointGroup>()?.settings() {
        println!("plane 3m, setting {}: {}", plane.number(), plane.symbol());
    }
    Ok(())
}

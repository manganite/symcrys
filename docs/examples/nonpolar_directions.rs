//! The polar axes and the nonpolar directions of some crystal classes, equivalent sets together.

use symcrys::crystal_classes::CrystalClass;

/// A list of values as they are written, or a dash for none.
fn written<T: ToString>(values: &[T]) -> String {
    let texts: Vec<String> = values.iter().map(ToString::to_string).collect();
    if texts.is_empty() {
        "-".to_owned()
    } else {
        texts.join(" ")
    }
}

fn main() -> Result<(), symcrys::Error> {
    for symbol in ["32", "4mm", "-4", "23", "m", "4/mmm"] {
        let setting = symbol.parse::<CrystalClass>()?.standard_setting();
        println!("{setting}");
        println!("  polar axes: {}", written(&setting.polar_axes()));
        for equivalent in setting.nonpolar_directions() {
            println!("  nonpolar: {}", written(&equivalent));
        }
    }
    Ok(())
}

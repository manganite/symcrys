//! The operations of a setting of a point group in their order, and its generators, each written
//! as the coordinate triplet of the general position: the class 32 of quartz in its setting 321.

use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let setting = "32".parse::<CrystalClass>()?.standard_setting();
    println!("{setting}:");
    for (k, op) in setting.operations().iter().enumerate() {
        println!("  ({}) {op}", k + 1);
    }
    let generators: Vec<String> = setting
        .generators()
        .iter()
        .map(ToString::to_string)
        .collect();
    println!("generators: {}", generators.join(" "));
    Ok(())
}

//! The four classifications for the class -3m: its crystal system and crystal family, the lattice
//! systems on whose lattices it acts with their holohedries, and the axes of each of its settings.

use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let d3d: CrystalClass = "-3m".parse()?;
    let system = d3d.crystal_system();
    let family = system.crystal_family();
    println!("-3m: crystal system {system}, crystal family {family}");
    for lattice in d3d.lattice_systems() {
        let lattices: Vec<String> = lattice
            .bravais_lattices()
            .iter()
            .map(ToString::to_string)
            .collect();
        let holohedry = lattice.holohedry();
        println!(
            "  lattice system {lattice}: {}, holohedry {holohedry}",
            lattices.join(", ")
        );
    }
    for setting in d3d.settings() {
        let axes = setting.axes().expect("a setting of -3m has axes");
        let (number, full) = (setting.number(), setting.full_symbol());
        println!("  setting {number}, {full}: {axes}");
    }
    Ok(())
}

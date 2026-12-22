//! A group with translations built from its lattice, its centring translations and its selected
//! generators: the generators, the number of operations and the point group of their linear parts.

use symcrys::frieze_groups::FriezeGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::{AffineOp, Rational, Vector};

/// The operations, separated by semicolons.
fn listed(operations: &[AffineOp<2>]) -> String {
    let texts: Vec<String> = operations.iter().map(ToString::to_string).collect();
    texts.join("; ")
}

/// The coordinates of a translation, separated by commas.
fn point(translation: &Vector<Rational, 2>) -> String {
    let coordinates = translation.components().map(|x| x.to_string());
    coordinates.join(",")
}

fn main() -> Result<(), symcrys::Error> {
    for symbol in ["p4gm", "c2mm"] {
        let group: PlaneGroup = symbol.parse()?;
        let setting = group.standard_setting();
        let centring: Vec<String> = group.centring_translations().iter().map(point).collect();
        println!("{setting}, lattice {}:", group.bravais_lattice());
        if !centring.is_empty() {
            println!("  centring translations: {}", centring.join("; "));
        }
        println!("  generators: {}", listed(setting.generators()));
        println!(
            "  {} operations modulo the lattice",
            setting.operations().len()
        );
        println!("  point group {}", setting.point_group());
    }
    let p11g = "p11g".parse::<FriezeGroup>()?.standard_setting();
    println!("{p11g}:");
    println!("  generators: {}", listed(p11g.generators()));
    println!(
        "  {} operations modulo the lattice",
        p11g.operations().len()
    );
    println!("  point group {}", p11g.point_group());
    Ok(())
}

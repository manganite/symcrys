//! The Wyckoff positions of 321, positions of points, and the position, site symmetry and orbit of
//! one point.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{Rational, Vector};

/// The coordinates of a point, separated by spaces.
fn joined(point: &Vector<Rational, 3>) -> String {
    let coordinates = point.components().map(|x| x.to_string());
    coordinates.join(" ")
}

fn main() -> Result<(), symcrys::Error> {
    let setting = "32".parse::<CrystalClass>()?.standard_setting();
    for position in setting.wyckoff_positions() {
        let coordinates: Vec<String> = position
            .coordinates()
            .iter()
            .map(ToString::to_string)
            .collect();
        println!(
            "{}{} {}: {}",
            position.multiplicity(),
            position.letter(),
            position.site_symmetry_symbol(),
            coordinates.join(" ")
        );
    }
    let point = Vector::new([Rational::new(1, 2)?, Rational::ZERO, Rational::ZERO]);
    let position = setting.wyckoff_position(point)?;
    let site = setting.site_symmetry(point)?;
    let group: Vec<String> = site.group.iter().map(ToString::to_string).collect();
    println!(
        "{}: position {}, fixed by {}",
        joined(&point),
        position.letter(),
        group.join(" ")
    );
    let orbit: Vec<String> = setting
        .orbit(point)?
        .iter()
        .map(|e| joined(&e.image))
        .collect();
    println!("  orbit {}", orbit.join(", "));
    Ok(())
}

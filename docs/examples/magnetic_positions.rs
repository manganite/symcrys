//! The Wyckoff positions of -3'm' with the magnetic moments allowed at them: at each coordinate
//! the directions of the parameters u, v and w of the moment, written as lattice directions.

use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{Matrix, Uvw};

/// The columns of the matrix of a moment that are not zero, the directions of its parameters.
fn directions(moment: &Matrix<i64, 3>) -> String {
    let columns: Vec<String> = (0..3)
        .map(|j| moment.column(j))
        .filter(|column| !column.is_zero())
        .map(|column| Uvw(*column.components()).to_string())
        .collect();
    if columns.is_empty() {
        return "no moment".to_string();
    }
    columns.join(" ")
}

fn main() -> Result<(), symcrys::Error> {
    let setting = "-3'm'".parse::<MagneticPointGroup>()?.standard_setting();
    for position in setting.wyckoff_positions() {
        println!(
            "{}{} {}",
            position.multiplicity(),
            position.letter(),
            position.site_symmetry_symbol()
        );
        for (coordinates, moment) in position.coordinates().iter().zip(position.moments()) {
            println!("  {coordinates}: {}", directions(moment));
        }
    }
    Ok(())
}

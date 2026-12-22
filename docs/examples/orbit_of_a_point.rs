//! The orbit of an exact point under a plane group: its images modulo the lattice, each with the
//! operations that map the point onto it.

use symcrys::plane_groups::PlaneGroup;
use symcrys::{Rational, Vector};

/// The coordinates of a point, separated by commas.
fn point(x: &Vector<Rational, 2>) -> String {
    let coordinates = x.components().map(|c| c.to_string());
    coordinates.join(",")
}

fn main() -> Result<(), symcrys::Error> {
    let p4gm = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    let x = Vector::new([Rational::new(1, 4)?, Rational::new(3, 4)?]);
    for entry in p4gm.orbit(x)? {
        let operations: Vec<String> = entry
            .operations
            .iter()
            .map(|&g| p4gm.operations()[g].to_string())
            .collect();
        println!("{} by {}", point(&entry.image), operations.join("; "));
    }
    Ok(())
}

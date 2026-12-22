//! The symmetry elements of a plane group, once modulo the lattice: the kind and location of
//! each, with the n of a rotation point and the glide vector of a glide line; then the number of
//! each kind that meets the unit cell.

use symcrys::plane_groups::PlaneGroup;
use symcrys::{Rational, SymmetryElementKind, Vector};

fn main() -> Result<(), symcrys::Error> {
    let p4gm = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    for e in p4gm.symmetry_elements() {
        let element = if e.dimension() == 0 {
            format!("{} {} at {}", e.kind, e.n, e.location)
        } else {
            format!("{} at {}", e.kind, e.location)
        };
        let glide = e.intrinsic_translation.map_or(String::new(), |v| {
            format!(", glide vector {},{}", v[0], v[1])
        });
        println!("{element}{glide}");
    }
    let cell = p4gm.symmetry_elements_in(
        Vector::new([Rational::ZERO, Rational::ZERO]),
        Vector::new([Rational::ONE, Rational::ONE]),
    )?;
    println!("meeting the unit cell: {}", cell.len());
    for kind in SymmetryElementKind::ALL {
        let count = cell.iter().filter(|e| e.kind == kind).count();
        if count > 0 {
            println!("  {kind}: {count}");
        }
    }
    Ok(())
}

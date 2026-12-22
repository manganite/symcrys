//! The distance of an exact point to every Wyckoff position of a plane group, per coordinate, with
//! the point of each position nearest to it.

use symcrys::plane_groups::PlaneGroup;
use symcrys::{Rational, Vector};

/// The coordinates of a point, separated by commas.
fn point(x: &Vector<Rational, 2>) -> String {
    let coordinates = x.components().map(|c| c.to_string());
    coordinates.join(",")
}

fn main() -> Result<(), symcrys::Error> {
    let p4gm = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    let x = Vector::new([Rational::new(1, 10)?, Rational::new(1, 3)?]);
    for distance in p4gm.wyckoff_distances(x)? {
        println!(
            "{}: {} at {}",
            distance.position.letter(),
            distance.distance,
            point(&distance.point)
        );
    }
    Ok(())
}

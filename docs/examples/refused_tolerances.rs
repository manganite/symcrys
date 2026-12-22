//! Tolerances of points on both sides of what is taken: above 0 and below 1/2.

use symcrys::plane_groups::PlaneGroup;
use symcrys::{Error, Tolerance, Vector};

fn main() -> Result<(), Error> {
    let p3 = "p3".parse::<PlaneGroup>()?.standard_setting();
    for value in [0.49, 0.5, 0.0, -0.1] {
        match Tolerance::new(value) {
            Ok(tolerance) => {
                let position = p3.wyckoff_position_with(Vector::new([0.3, 0.6]), tolerance)?;
                println!("{value:.2}: position {}", position.letter());
            }
            Err(Error::InvalidTolerance {
                value, kind, bound, ..
            }) => println!("{value:.2}: refused, for {kind} above 0 and below {bound:.2}"),
            Err(other) => return Err(other),
        }
    }
    Ok(())
}

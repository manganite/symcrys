//! The symmetry element of the plane group cm to which an operation of it belongs: of the elements
//! through a point of the operation's location the one with the same normal.

use symcrys::plane_groups::PlaneGroup;
use symcrys::{AffineOp, Rational, Vector};

/// The components of a vector, separated by commas.
fn joined(vector: Vector<Rational, 2>) -> String {
    vector.components().map(|x| x.to_string()).join(",")
}

fn main() -> Result<(), symcrys::Error> {
    let cm = "cm".parse::<PlaneGroup>()?.standard_setting();
    for text in ["-x,y+1", "-x+1/2,y+1/2", "-x+1/2,y+3/2"] {
        let op: AffineOp<2> = text.parse()?;
        let d = op.describe()?;
        println!("{op}: by itself a {}", d.kind);
        if let Some(vector) = d.intrinsic_translation {
            println!("  with the vector {}", joined(vector));
        }
        if let Some(location) = d.location {
            let point = location.constant;
            for e in cm.symmetry_elements_in(point, point)? {
                if e.axis == d.linear.axis {
                    println!("  belongs to the {} at {}", e.kind, e.location);
                }
            }
        }
    }
    Ok(())
}

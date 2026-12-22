//! What operations with a translation part are: the kind, the Seitz symbol of the linear part, the
//! location of the symmetry element, and the screw or glide vector or the inversion point. The
//! operations are seven of the space group P4₂/mnm and a translation.

use symcrys::{AffineOp, Rational, Vector};

/// The components of a vector, separated by commas.
fn joined(vector: Vector<Rational, 3>) -> String {
    vector.components().map(|x| x.to_string()).join(",")
}

fn main() -> Result<(), symcrys::Error> {
    for text in [
        "-x,-y,z",
        "-y+1/2,x+1/2,z+1/2",
        "-x+1/2,y+1/2,-z+1/2",
        "-x,-y,-z",
        "y+1/2,-x+1/2,-z+1/2",
        "x+1/2,-y+1/2,z+1/2",
        "y,x,z",
        "x+1,y,z",
    ] {
        let op: AffineOp<3> = text.parse()?;
        let d = op.describe()?;
        println!("{op}: {}, linear part {}", d.kind, d.linear);
        if let Some(location) = d.location {
            println!("  at {location}");
        }
        if let Some(vector) = d.intrinsic_translation {
            println!("  screw or glide vector {}", joined(vector));
        }
        if let Some(point) = d.inversion_point {
            println!("  inversion point {}", joined(point));
        }
        if let Some(vector) = d.translation {
            println!("  translation vector {}", joined(vector));
        }
    }
    Ok(())
}

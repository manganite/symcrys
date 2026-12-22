//! Operations as another program writes them, integer matrices with translations in decimals: the
//! operations (2) and (4) of P3₁21 (ITA 2006 p. 511), read as fractions, and the group they generate.

use symcrys::{AffineGroup, AffineOp, CoordinateChange, Matrix, NonMagnetic, Vector};

/// The operations, separated by semicolons.
fn joined(operations: &[AffineOp<3>]) -> String {
    let texts: Vec<String> = operations.iter().map(ToString::to_string).collect();
    texts.join("; ")
}

fn main() -> Result<(), symcrys::Error> {
    let mut operations = Vec::new();
    for (linear, translation) in [
        (
            [[0, -1, 0], [1, -1, 0], [0, 0, 1]],
            [0.0, 0.0, 0.333_333_333_3],
        ),
        ([[0, 1, 0], [1, 0, 0], [0, 0, -1]], [0.0, 0.0, 0.0]),
    ] {
        // A shift of the origin is read as fractions, and any other number refused.
        let shift = CoordinateChange::read(Matrix::identity(), Vector::new(translation))?;
        operations.push(AffineOp::new(
            Matrix::new(linear),
            *shift.origin_shift(),
            NonMagnetic,
        )?);
    }
    let group = AffineGroup::new(&operations)?;
    println!("read: {}", joined(&operations));
    println!("generated: {}", joined(group.reduced_operations()));
    println!("point group {}", group.point_group()?.key());
    Ok(())
}

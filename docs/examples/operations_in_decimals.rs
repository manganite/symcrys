//! Operations from decimals: a threefold screw rotation from a text and from a matrix with a
//! translation in floating point, and a translation that no decimal gives.

use symcrys::{AffineOp, Error, Matrix, NonMagnetic, Vector};

fn main() -> Result<(), Error> {
    println!("{}", "-y,x-y,z+0.333".parse::<AffineOp<3>>()?);
    let linear = Matrix::new([[0, -1, 0], [1, -1, 0], [0, 0, 1]]);
    let read = |z: f64| AffineOp::read(linear, Vector::new([0.0, 0.0, z]), NonMagnetic);
    println!("{}", read(0.333_333_333_333_333_3)?);
    match read(0.1) {
        Err(Error::NotWrittenTranslation {
            component, value, ..
        }) => println!("component {component}: {value} is refused"),
        other => panic!("0.1 is no multiple of 1/24, not {other:?}"),
    }
    println!("{}", "-y,x-y,z+1/10".parse::<AffineOp<3>>()?);
    Ok(())
}

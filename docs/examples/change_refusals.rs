//! What is refused: a P whose columns are no basis, a cell whose lattice an operation does not
//! keep, and an origin shift of a point operation.

use symcrys::{AffineOp, CoordinateChange, Error, PointOp};

fn main() -> Result<(), Error> {
    match "a,b,a+b".parse::<CoordinateChange<3>>() {
        Err(Error::Singular { .. }) => println!("a,b,a+b: linearly dependent"),
        other => panic!("a, b and a+b are no basis, not {other:?}"),
    }
    let doubled: CoordinateChange<3> = "2a,b,c".parse()?;
    let four: AffineOp<3> = "-y,x,z".parse()?;
    match four.transformed(&doubled) {
        Err(Error::InvalidInput { .. }) => println!("{four}: no operation of the lattice 2a,b,c"),
        other => panic!("a fourfold rotation carries b onto -a, not {other:?}"),
    }
    let shift: CoordinateChange<3> = "a,b,c;1/2,0,0".parse()?;
    let two: PointOp<3> = "-x,-y,z".parse()?;
    match two.transformed(&shift) {
        Err(Error::NotChangeOfBasis { .. }) => println!("{two}: a point operation keeps 0,0,0"),
        other => panic!("a point operation keeps its origin, not {other:?}"),
    }
    let affine: AffineOp<3> = "-x,-y,z".parse()?;
    let moved = affine.transformed(&shift)?;
    println!("{affine} with a translation part: {moved}");
    Ok(())
}

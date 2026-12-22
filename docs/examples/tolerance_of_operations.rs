//! A threefold rotation written to three decimals: refused within the default tolerance, a group
//! within 10⁻³, whose directions are then compared within no less than the error of its matrices.

use symcrys::{CartesianGroup, CartesianOp, Error, NonMagnetic, Tolerance, Vector};

fn main() -> Result<(), Error> {
    let threefold = CartesianOp::new(
        [[-0.5, -0.866, 0.0], [0.866, -0.5, 0.0], [0.0, 0.0, 1.0]],
        NonMagnetic,
    )?;
    match CartesianGroup::new(&[threefold]) {
        Err(Error::NotOrthogonal { deviation, .. }) => {
            println!("default tolerance: not orthogonal, by {deviation:.6}");
        }
        other => panic!("three decimals are too few for the default tolerance, not {other:?}"),
    }
    let group = CartesianGroup::new_with(&[threefold], Tolerance::new(1e-3)?)?;
    let order = group.exact_operations().len();
    println!("tolerance 0.001: a group of {order} operations");
    let axis = Vector::new([0.0, 0.0, 1.0]);
    match group.site_symmetry(axis) {
        Err(Error::ToleranceBelowDeviation {
            operator_deviation, ..
        }) => println!("a direction within the default: refused below {operator_deviation:.6}"),
        other => panic!("the error of the matrix is above the default tolerance, not {other:?}"),
    }
    let site = group.site_symmetry_with(axis, Tolerance::new(1e-3)?)?;
    let kept = site.operations.len();
    println!("a direction within 0.001: kept by {kept} operations");
    Ok(())
}

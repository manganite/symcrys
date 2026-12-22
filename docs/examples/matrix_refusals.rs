//! Rotations of other orders than those of the crystals, and what is refused of matrices: a
//! fivefold rotation makes a group without a point group of the catalogue, a sevenfold one none;
//! three decimals are too few for the default tolerance; and two tolerances that cannot hold.

use std::f64::consts::TAU;

use symcrys::{CartesianGroup, CartesianOp, Error, NonMagnetic, Operations, Tolerance, Vector};

/// The rotation by 360°/n about z.
fn rotation(n: f64) -> Result<CartesianOp<3>, Error> {
    let (s, c) = (TAU / n).sin_cos();
    CartesianOp::new([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]], NonMagnetic)
}

/// The rotation by 120° about z, with the sine written as s.
fn threefold(s: f64) -> Result<CartesianOp<3>, Error> {
    CartesianOp::new(
        [[-0.5, -s, 0.0], [s, -0.5, 0.0], [0.0, 0.0, 1.0]],
        NonMagnetic,
    )
}

fn main() -> Result<(), Error> {
    let fivefold = CartesianGroup::new(&[rotation(5.0)?])?;
    let named = match fivefold.point_group() {
        None => "no point group of the catalogue",
        Some(_) => "a point group",
    };
    let order = fivefold.exact_operations().len();
    println!("360°/5: {order} operations, {named}");
    match CartesianGroup::new(&[rotation(7.0)?]) {
        Err(Error::NotCrystallographicOrder {
            index: Some(index), ..
        }) => println!("360°/7: operation {index} has none of the orders 1, 2, 3, 4, 5 and 6"),
        other => panic!("a sevenfold rotation is refused, not {other:?}"),
    }

    match CartesianGroup::new(&[threefold(0.866)?]) {
        Err(Error::NotOrthogonal { deviation, .. }) => {
            println!("0.866: not orthogonal by {deviation:.6}");
        }
        other => panic!("three decimals are too few for the default tolerance, not {other:?}"),
    }
    let within = CartesianGroup::new_with(&[threefold(0.866)?], Tolerance::new(0.001)?)?
        .point_group()
        .expect("the group is crystallographic");
    println!("0.866, tolerance 0.001: point group {}", within.key());
    match Tolerance::<Operations>::new(0.3) {
        Err(Error::InvalidTolerance { bound, .. }) => {
            println!("tolerance 0.3: not below {bound:.3}");
        }
        other => panic!("the tolerance does not tell two operations apart, not {other:?}"),
    }
    let group = CartesianGroup::new(&[threefold(0.866_025)?])?;
    let z = Vector::new([0.0, 0.0, 1.0]);
    match group.site_symmetry_with(z, Tolerance::new(1e-9)?) {
        Err(Error::ToleranceBelowDeviation {
            operator_deviation, ..
        }) => println!("0.866025, a direction within 1e-9: below {operator_deviation:.7}"),
        other => panic!("six decimals do not decide a direction within 1e-9, not {other:?}"),
    }
    Ok(())
}

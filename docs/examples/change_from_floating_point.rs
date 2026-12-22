//! A change of coordinates read from floating-point numbers, exact once it is read, and a matrix
//! whose entries are no fractions of such a change.

use symcrys::{CoordinateChange, Error, Matrix, Vector};

fn main() -> Result<(), Error> {
    // The primitive rhombohedral cell of a triple hexagonal cell, to six decimals,
    // and an origin shift of 1/3 along c, to nine.
    let linear = Matrix::new([
        [0.666_667, -0.333_333, -0.333_333],
        [0.333_333, 0.333_333, -0.666_667],
        [0.333_333, 0.333_333, 0.333_333],
    ]);
    let change = CoordinateChange::read(linear, Vector::new([0.0, 0.0, 0.333_333_333]))?;
    println!("{change}");
    // A rotation by 60° in Cartesian coordinates, with sin 60° as an entry.
    let rotation = Matrix::new([
        [0.5, -0.866_025, 0.0],
        [0.866_025, 0.5, 0.0],
        [0.0, 0.0, 1.0],
    ]);
    match CoordinateChange::read(rotation, Vector::new([0.0, 0.0, 0.0])) {
        Err(Error::NotRational {
            largest_denominator,
            ..
        }) => println!("refused: no fraction of a denominator up to {largest_denominator}"),
        other => panic!("sin 60° is no fraction, not {other:?}"),
    }
    Ok(())
}

//! Which floating-point numbers are read as fractions: origin shifts on the line, on both sides of
//! the distance 10⁻⁹ and of the denominator 1000, and a third rounded to three decimals.

use symcrys::{CoordinateChange, Error, Matrix, Vector};

fn main() -> Result<(), Error> {
    for (text, number) in [
        ("0.375", 0.375),
        ("0.333", 0.333),
        ("0.3", 0.3),
        ("0.333333333", 0.333_333_333),
        ("0.33333333", 0.333_333_33),
        ("0.001", 0.001),
        ("0.000999000999", 0.000_999_000_999),
    ] {
        match CoordinateChange::read(Matrix::identity(), Vector::new([number])) {
            Ok(change) => println!("{text} is {}", change.origin_shift()[0]),
            Err(Error::NotWrittenFraction { .. }) => println!("{text} is refused"),
            Err(other) => return Err(other),
        }
    }
    Ok(())
}

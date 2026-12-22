//! One call and its kinds of errors: the texts of operations are read, and the program reacts to
//! the kind of each error and to its fields, not to its text.

use symcrys::{AffineOp, Error};

fn main() -> Result<(), Error> {
    for text in ["x+1/2,-y", "x,w", "x,x", "x+1/99999999999999999999,-y"] {
        match text.parse::<AffineOp<2>>() {
            Ok(op) => println!("{text}: the operation {op}"),
            Err(Error::Parse { input, .. }) => println!("{input}: no operation"),
            Err(Error::NotUnimodular { determinant, .. }) => {
                println!("{text}: the determinant is {determinant}");
            }
            Err(Error::Overflow { .. }) => println!("{text}: a number does not fit"),
            Err(other) => return Err(other),
        }
    }
    Ok(())
}

//! Products of operations, the right one applied first, and the inverse of an operation: the
//! operations (3) and (5) of the space group P4₂/mnm.

use symcrys::AffineOp;

fn main() -> Result<(), symcrys::Error> {
    let four: AffineOp<3> = "-y+1/2,x+1/2,z+1/2".parse()?;
    let two: AffineOp<3> = "-x+1/2,y+1/2,-z+1/2".parse()?;
    println!("(3) {four}");
    println!("(5) {two}");
    println!("(3)(5): {}", four.compose(&two)?);
    println!("(5)(3): {}", two.compose(&four)?);
    println!("(3)(3): {}", four.compose(&four)?);
    let inverse = four.inverse()?;
    println!("the inverse of (3): {inverse}");
    println!("(3) and its inverse: {}", four.compose(&inverse)?);
    Ok(())
}

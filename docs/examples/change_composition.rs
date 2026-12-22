//! A change of coordinates composed of three steps, and its inverse: from the cubic cell of
//! germanium telluride at high temperature to the hexagonal axes of its ferroelectric phase.

use symcrys::CoordinateChange;

fn main() -> Result<(), symcrys::Error> {
    // The origin shift, given in the cubic axes.
    let shift: CoordinateChange<3> = "a,b,c;-1/4,-1/4,-1/4".parse()?;
    // The primitive cell of the F-centred cell.
    let primitive: CoordinateChange<3> = "1/2(b+c),1/2(a+c),1/2(a+b)".parse()?;
    // The triple hexagonal cell R₁ of the primitive rhombohedral cell.
    let hexagonal: CoordinateChange<3> = "a-b,b-c,a+b+c".parse()?;
    let change = shift.then(&primitive)?.then(&hexagonal)?;
    println!("cubic to hexagonal: {change}");
    let inverse = change.inverse()?;
    println!("hexagonal to cubic: {inverse}");
    println!("one, then the other: {}", change.then(&inverse)?);
    Ok(())
}

//! Operations in another coordinate system: two of P12₁/c1 become those of P112₁/a, with c as the
//! unique axis, and two of I4₁/amd in origin choice 1 become those in origin choice 2.

use symcrys::{AffineOp, CoordinateChange};

fn main() -> Result<(), symcrys::Error> {
    let axes: CoordinateChange<3> = "c,a,b".parse()?;
    println!("P12₁/c1 to P112₁/a, {axes}:");
    for text in ["-x,y+1/2,-z+1/2", "x,-y+1/2,z+1/2"] {
        let op: AffineOp<3> = text.parse()?;
        println!("  {op} becomes {}", op.transformed(&axes)?);
    }
    let origin: CoordinateChange<3> = "a,b,c;0,-1/4,1/8".parse()?;
    println!("I4₁/amd, origin choice 1 to 2, {origin}:");
    for text in ["-y,x+1/2,z+1/4", "-x,-y+1/2,-z+1/4"] {
        let op: AffineOp<3> = text.parse()?;
        println!("  {op} becomes {}", op.transformed(&origin)?);
    }
    Ok(())
}

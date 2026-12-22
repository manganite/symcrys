//! Operations of a magnetic space group read from the text that ITA prints, with and without time
//! reversal, a product of two of them, and a text that does not state the time reversal.

use symcrys::{AffineOp, Error, Magnetic};

fn main() -> Result<(), Error> {
    let screw: AffineOp<3, Magnetic> = "x+1/2,-y,-z [-u,v,w]".parse()?;
    let rotation: AffineOp<3, Magnetic> = "-x,y,-z [u,-v,w]".parse()?;
    let mirror: AffineOp<3, Magnetic> = "x,-y,z [-u,v,-w]".parse()?;
    for operation in [&screw, &rotation, &mirror] {
        let reversal = if operation.has_time_reversal() {
            "with"
        } else {
            "without"
        };
        println!("{operation}: {reversal} time reversal");
    }
    println!("product: {}", rotation.compose(&mirror)?);
    match "-x,y,-z".parse::<AffineOp<3, Magnetic>>() {
        Err(Error::Parse {
            input, expected, ..
        }) => println!("not read: {input}; expected {expected}"),
        other => panic!("-x,y,-z does not state its time reversal, not {other:?}"),
    }
    Ok(())
}

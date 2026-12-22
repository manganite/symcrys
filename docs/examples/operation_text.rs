//! The text of an operation: read as print writes it, with overbars and spaces, or with its terms
//! in another order, and written in one form; a translation is refused in a point operation.

use symcrys::{AffineOp, Error, PointOp};

fn main() -> Result<(), Error> {
    for text in ["x̄+1/2, ȳ, z+1/2", "1/2-x,-y,1/2+z"] {
        let screw: AffineOp<3> = text.parse()?;
        println!("{text} is {screw}");
    }
    let three: PointOp<3> = "z, x̄, ȳ".parse()?;
    println!("z, x̄, ȳ is {three}");
    let reflection: PointOp<2> = "y,x".parse()?;
    println!("in the plane: {reflection}");
    match "-x,-y,z+1/2".parse::<PointOp<3>>() {
        Err(Error::Parse { input, .. }) => println!("{input}: no point operation"),
        other => panic!("a point operation has no translation, not {other:?}"),
    }
    Ok(())
}

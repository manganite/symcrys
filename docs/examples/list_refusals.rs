//! What is refused of a list of operations: a shear, whose powers never end, as a group; and c2mm in
//! a primitive basis, whose point group is found, as a plane group.

use symcrys::{AffineGroup, ConventionalDefect, Error};

fn main() -> Result<(), Error> {
    match AffineGroup::<2>::new(&["x+y,y".parse()?]) {
        Err(Error::OrderExceeded { bound, .. }) => {
            println!("x+y,y: more than {bound} operations");
        }
        other => panic!("a shear generates an infinite group, not {other:?}"),
    }

    let primitive = AffineGroup::<2>::new(&["-x,-y".parse()?, "y,x".parse()?])?;
    let key = primitive.point_group()?.key();
    println!("-x,-y and y,x: point group {key}");
    match primitive.space_group() {
        Err(Error::NotConventional {
            conventional_defect: ConventionalDefect::LinearParts,
            ..
        }) => println!("  no plane group: its basis is not that of a conventional cell"),
        other => panic!("no change of the crate reaches a primitive basis of c2mm, not {other:?}"),
    }
    Ok(())
}

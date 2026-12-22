//! The magnetic point group of the magnetic space group P_2bmma' of ITA, given by its operations,
//! with the translation that is combined with time reversal and, wrongly, without it; and the
//! properties that each of the two groups allows.

use symcrys::{AffineOp, CartesianGroup, CartesianOp, Error, Magnetic, Rational};

/// The point group of the linear parts, each with its time reversal. The axes of the group are
/// orthogonal, so that its integer matrices are Cartesian ones.
fn print_point_group(name: &str, operations: &[AffineOp<3, Magnetic>]) -> Result<(), Error> {
    let linear = operations
        .iter()
        .map(|op| {
            let matrix = op.linear_part().to_rational()?.map(Rational::to_f64);
            CartesianOp::new(matrix, op.time_reversal())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let group = CartesianGroup::new(&linear)?
        .point_group()
        .expect("the point group is one of the catalogue")
        .key();
    let properties: Vec<String> = group
        .allowed_properties()
        .iter()
        .map(ToString::to_string)
        .collect();
    let names = if properties.is_empty() {
        "none".to_string()
    } else {
        properties.join(", ")
    };
    println!("{name}: {group}, {names}");
    Ok(())
}

fn main() -> Result<(), Error> {
    let first_set = [
        "x,y,z [u,v,w]",
        "-x+1/2,-y,z [-u,-v,w]",
        "-x,y,-z [u,-v,w]",
        "x+1/2,-y,-z [-u,v,w]",
        "-x,-y,-z [-u,-v,-w]",
        "x+1/2,y,-z [u,v,-w]",
        "x,-y,z [-u,v,-w]",
        "-x+1/2,y,z [u,-v,-w]",
    ];
    let mut operations = first_set
        .iter()
        .map(|text| text.parse::<AffineOp<3, Magnetic>>())
        .collect::<Result<Vec<_>, _>>()?;
    print_point_group("without the anti-translation", &operations)?;
    operations.push("x,y+1,z [-u,-v,-w]".parse()?);
    print_point_group("with the anti-translation", &operations)?;
    Ok(())
}

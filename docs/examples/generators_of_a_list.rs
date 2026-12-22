//! Two space groups closed from the generators that ITA 2006 selects: P4₂/mnm (p. 469) and, with
//! its centring translation, Ia-3d (p. 717).

use symcrys::{AffineGroup, AffineOp, Error, PointOp};

/// The group that the operations of the triplets generate.
fn closed(triplets: &[&str]) -> Result<AffineGroup<3>, Error> {
    let operations = triplets
        .iter()
        .map(|triplet| triplet.parse())
        .collect::<Result<Vec<AffineOp<3>>, _>>()?;
    AffineGroup::new(&operations)
}

fn main() -> Result<(), Error> {
    let p42_mnm = closed(&[
        "-x,-y,z",
        "-y+1/2,x+1/2,z+1/2",
        "-x+1/2,y+1/2,-z+1/2",
        "-x,-y,-z",
    ])?;
    let generators = p42_mnm.operations().len();
    let elements = p42_mnm.reduced_operations();
    let order = elements.len();
    println!("P4₂/mnm: {generators} generators, {order} operations");
    for op in elements {
        println!("  {op}");
    }
    let ia3d = closed(&[
        "x+1/2,y+1/2,z+1/2",
        "-x+1/2,-y,z+1/2",
        "-x,y+1/2,-z+1/2",
        "z,x,y",
        "y+3/4,x+1/4,-z+1/4",
        "-x,-y,-z",
    ])?;
    let generators = ia3d.operations().len();
    let elements = ia3d.reduced_operations();
    let order = elements.len();
    println!("Ia-3d: {generators} generators, {order} operations");
    let map = ia3d.point_group_map();
    let key = ia3d.point_group()?.key();
    let order = map.operations().len();
    println!("  point group {key}, {order} operations");
    let inversion: PointOp<3> = "-x,-y,-z".parse()?;
    let k = map.operations().iter().position(|op| *op == inversion);
    let coset: Vec<String> = map
        .coset(k.expect("m-3m holds the inversion"))
        .map(|g| elements[g].to_string())
        .collect();
    println!("  {inversion} <- {}", coset.join("; "));
    Ok(())
}

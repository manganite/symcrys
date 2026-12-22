//! The general position of c2mm (ITA 2016 p. 184) typed in as it is printed, without its centring
//! translation, and with it: both lists make a group, but the first one is p2mm.

use symcrys::{AffineGroup, AffineOp};

fn main() -> Result<(), symcrys::Error> {
    let printed = ["x,y", "-x,-y", "-x,y", "x,-y"];
    let centred = [&printed[..], &["x+1/2,y+1/2"]].concat();
    for (name, triplets) in [("without", &printed[..]), ("with", &centred)] {
        let operations = triplets
            .iter()
            .map(|triplet| triplet.parse())
            .collect::<Result<Vec<AffineOp<2>>, _>>()?;
        let group = AffineGroup::new(&operations)?;
        let complete = if group.is_complete() {
            "complete"
        } else {
            "not complete"
        };
        let given = triplets.len();
        println!("{name} the centring translation: {given} operations, {complete}");
        let elements = group.reduced_operations().len();
        println!("  {elements} operations of {}", group.space_group()?.key());
    }
    Ok(())
}

//! Results in floating point to 20 decimals, the same numbers in every language: the unit vector
//! along a direction of a cell given by its basis vectors, and an entry of its metric tensor.

use symcrys::Uvw;
use symcrys::lattices::LatticeBasis;

fn main() -> Result<(), symcrys::Error> {
    let basis = LatticeBasis::new([[4.76, -2.38, 0.0], [0.0, 4.12, 0.0], [0.0, 0.0, 12.99]])?;
    for component in basis.direction(Uvw([2, 1, 1]))?.components() {
        println!("{component:.20}");
    }
    println!("{:.20}", basis.metric()?[(1, 1)]);
    Ok(())
}

//! A measured cell that is square only within the error of its edges, 4.000 and 4.002: refused for
//! the plane group p4gm within the default tolerance, with its deviation, and taken within a wider
//! one.

use symcrys::lattices::PlaneCellParameters;
use symcrys::plane_groups::PlaneGroup;
use symcrys::{Error, Tolerance, Vector, WyckoffDistanceOptions};

fn main() -> Result<(), Error> {
    let p4gm = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    let cell = PlaneCellParameters {
        a: 4.0,
        b: 4.002,
        gamma: 90.0,
    };
    let options = WyckoffDistanceOptions::default().lattice_basis(cell.lattice_basis()?);
    let x = Vector::new([0.1, 0.3]);
    match p4gm.wyckoff_distances_with(x, options) {
        Err(Error::MetricNotKept {
            index, deviation, ..
        }) => {
            let operation = &p4gm.operations()[index];
            println!("{operation} changes the metric by {deviation:.6}");
        }
        other => panic!("the cell is not square within the default tolerance, not {other:?}"),
    }
    let options = options.tolerance(Tolerance::new(2e-3)?);
    for distance in p4gm.wyckoff_distances_with(x, options)? {
        let letter = distance.position.letter();
        println!("position {letter}: {:.4}", distance.distance);
    }
    Ok(())
}

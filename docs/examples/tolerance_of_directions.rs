//! A Cartesian direction near the fourfold axis of 4/mmm and nearer to a mirror plane: the wider
//! the tolerance, the more special the element it is taken to lie on.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{Tolerance, Vector};

fn main() -> Result<(), symcrys::Error> {
    let setting = "4/mmm".parse::<CrystalClass>()?.standard_setting();
    let group = setting.cartesian_group();
    let direction = Vector::new([0.02, 0.005, 1.0]);
    for (name, tolerance) in [
        ("default", Tolerance::default()),
        ("0.01", Tolerance::new(0.01)?),
        ("0.03", Tolerance::new(0.03)?),
    ] {
        let site = group.site_symmetry_with(direction, tolerance)?;
        println!(
            "tolerance {name}: kept by {} of the operations, {} equivalent directions",
            site.operations.len(),
            site.multiplicity
        );
    }
    Ok(())
}

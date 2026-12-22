//! The magnetic moment along c at the origin and at the points 0,0,z and 0,0,-z of the threefold
//! axis, in the magnetic groups of the class -3m: its coefficient of the parameter w.

use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{CatalogueKey, Rational, Vector};

fn main() -> Result<(), symcrys::Error> {
    let class: CrystalClass = "-3m".parse()?;
    let origin = Vector::new([Rational::ZERO; 3]);
    let on_the_axis = Vector::new([Rational::ZERO, Rational::ZERO, Rational::new(1, 3)?]);
    for &group in MagneticPointGroup::ALL {
        if group.crystal_class() != class {
            continue;
        }
        println!("{group}");
        let setting = group.standard_setting();
        for point in [origin, on_the_axis] {
            let position = setting.wyckoff_position(point)?;
            let symbol = position.site_symmetry_symbol();
            for (coordinates, moment) in position.coordinates().iter().zip(position.moments()) {
                let coefficient = moment.rows()[2][2];
                println!("  {coordinates}: site symmetry {symbol}, moment {coefficient} w");
            }
        }
    }
    Ok(())
}

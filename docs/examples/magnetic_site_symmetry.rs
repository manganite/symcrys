//! The site symmetry of directions under -3'm' and under the grey group -3m1': the number of
//! operations that keep each direction, with and without time reversal, and the group they form.

use symcrys::Uvw;
use symcrys::magnetic_point_groups::MagneticPointGroup;

fn main() -> Result<(), symcrys::Error> {
    for symbol in ["-3'm'", "-3m1'"] {
        let group: MagneticPointGroup = symbol.parse()?;
        println!("{group}");
        let setting = group.standard_setting();
        for direction in ["[001]", "[100]", "[120]"] {
            let site = setting.site_symmetry(direction.parse::<Uvw<3>>()?)?;
            let reversing = site.group.iter().filter(|op| op.has_time_reversal());
            println!(
                "  {direction}: site symmetry {}, multiplicity {}; {} operations, {} with time \
                 reversal",
                site.point_group()?.key(),
                site.multiplicity,
                site.group.len(),
                reversing.count()
            );
        }
    }
    Ok(())
}

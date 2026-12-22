//! The edge forms of the plane point group 3m in its two settings, and the forms of the point
//! groups of the line, whose faces are points.

use symcrys::CatalogueKey;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::plane_point_groups::PlanePointGroup;

fn main() -> Result<(), symcrys::Error> {
    for setting in "3m".parse::<PlanePointGroup>()?.settings() {
        for form in setting.crystal_forms() {
            let kind = if form.is_basic() { "basic" } else { "limiting" };
            println!(
                "{setting}: {}{} {}: {} {} ({kind})",
                form.multiplicity(),
                form.letter(),
                form.face_symmetry_symbol(),
                form.form_type(),
                form.miller_indices()
            );
        }
    }
    for &group in LinePointGroup::ALL {
        for form in group.standard_setting().crystal_forms() {
            println!(
                "{group}: {}{} {}: {} {}",
                form.multiplicity(),
                form.letter(),
                form.face_symmetry_symbol(),
                form.form_type(),
                form.miller_indices()
            );
        }
    }
    Ok(())
}

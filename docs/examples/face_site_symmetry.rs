//! The site symmetry of faces of 321: the operations that map each onto itself, its multiplicity,
//! and the point group they form, identified with the basis of its standard setting.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{Hkil, Rational, Vector};

/// The components of a vector, separated by spaces.
fn joined(vector: Vector<Rational, 3>) -> String {
    let components = vector.components().map(|x| x.to_string());
    components.join(" ")
}

fn main() -> Result<(), symcrys::Error> {
    let setting = "32".parse::<CrystalClass>()?.standard_setting();
    for text in ["(0001)", "(11-20)", "(10-10)"] {
        let site = setting.site_symmetry(text.parse::<Hkil>()?.to_hkl())?;
        let group: Vec<String> = site.group.iter().map(ToString::to_string).collect();
        let general = if site.is_general { ", general" } else { "" };
        let multiplicity = site.multiplicity;
        println!(
            "{text}: {}; multiplicity {multiplicity}{general}",
            group.join(" ")
        );
        let point_group = site.point_group()?;
        let setting = point_group
            .setting()
            .map_or("no setting".to_string(), |s| format!("setting {s}"));
        let basis = point_group.change_from_standard().inverse_linear_part();
        println!(
            "  point group {}, {setting}; a = {}, b = {}, c = {}",
            point_group.key(),
            joined(basis.column(0)),
            joined(basis.column(1)),
            joined(basis.column(2))
        );
    }
    Ok(())
}

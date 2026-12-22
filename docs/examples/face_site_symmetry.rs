//! The site symmetry of faces of 321: the operations that map each onto itself, its multiplicity,
//! and the point group they form, identified with the change from its standard setting.

use symcrys::Hkil;
use symcrys::crystal_classes::CrystalClass;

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
        println!(
            "  point group {}, {setting}; change {}",
            point_group.key(),
            point_group.change_from_standard()
        );
    }
    Ok(())
}

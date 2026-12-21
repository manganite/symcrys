//! A setting selected by its number, by its symbol, by its axes or unique axis, or as the standard
//! setting.

use symcrys::SettingQuery;
use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::plane_point_groups::PlanePointGroup;

fn main() -> Result<(), symcrys::Error> {
    let d3: CrystalClass = "32".parse()?;
    println!("standard setting: {}", d3.standard_setting());
    println!("setting 2: {}", d3.setting(2)?);
    println!(
        "symbol 312: {}",
        d3.setting_with(SettingQuery::new().symbol("312"))?
    );
    let rhombohedral = SettingQuery::new().axes(AxialSystem::Rhombohedral);
    println!("rhombohedral axes: {}", d3.setting_with(rhombohedral)?);
    // A symbol that several settings share names the standard setting.
    println!(
        "symbol 32: {}",
        d3.setting_with(SettingQuery::new().symbol("32"))?
    );
    let both = SettingQuery::new()
        .symbol("32")
        .axes(AxialSystem::Rhombohedral);
    println!("symbol 32, rhombohedral axes: {}", d3.setting_with(both)?);
    let c2h: CrystalClass = "2/m".parse()?;
    let unique_c = SettingQuery::new().unique_axis(UniqueAxis::C);
    println!("2/m, unique axis c: {}", c2h.setting_with(unique_c)?);
    let plane: PlanePointGroup = "3m".parse()?;
    let symbol = SettingQuery::new().symbol("31m");
    println!("plane 3m, symbol 31m: {}", plane.setting_with(symbol)?);
    Ok(())
}

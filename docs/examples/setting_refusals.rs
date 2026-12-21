//! What selects no setting: a number the group does not have, a choice that does not apply to it,
//! and a symbol of none of its settings.

use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::AxialSystem;
use symcrys::{Error, SettingQuery};

fn main() -> Result<(), Error> {
    let c2h: CrystalClass = "2/m".parse()?;
    if let Err(Error::UnknownSetting { number, count, .. }) = c2h.setting(4) {
        println!("no setting {number}: the group has {count}");
    }
    let oh: CrystalClass = "m-3m".parse()?;
    let hexagonal = SettingQuery::new().axes(AxialSystem::Hexagonal);
    if let Err(Error::InvalidInput { reason, .. }) = oh.setting_with(hexagonal) {
        println!("refused: {reason}");
    }
    let d3: CrystalClass = "32".parse()?;
    let symbol = SettingQuery::new().symbol("3m1");
    if let Err(Error::Parse {
        input, expected, ..
    }) = d3.setting_with(symbol)
    {
        println!("no setting {input}: {expected}");
    }
    Ok(())
}

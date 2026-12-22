//! What selects no setting: a number the group does not have, a choice that does not apply to it,
//! and a symbol of none of its settings.

use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::AxialSystem;
use symcrys::{Error, SettingQuery};

fn main() -> Result<(), Error> {
    let c2h: CrystalClass = "2/m".parse()?;
    match c2h.setting(4) {
        Err(Error::UnknownSetting { number, count, .. }) => {
            println!("no setting {number}: the group has {count}");
        }
        other => panic!("2/m has no setting 4, not {other:?}"),
    }
    let oh: CrystalClass = "m-3m".parse()?;
    match oh.setting_with(SettingQuery::new().axes(AxialSystem::Hexagonal)) {
        Err(Error::InvalidInput { reason, .. }) => println!("refused: {reason}"),
        other => panic!("m-3m has no choice of axes, not {other:?}"),
    }
    let d3: CrystalClass = "32".parse()?;
    match d3.setting_with(SettingQuery::new().symbol("3m1")) {
        Err(Error::Parse {
            input, expected, ..
        }) => println!("no setting {input}: {expected}"),
        other => panic!("3m1 names no setting of 32, not {other:?}"),
    }
    Ok(())
}

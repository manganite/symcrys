//! The family group and the unitary subgroup of each magnetic group of the class -3m, and the map
//! of two operations of the grey group onto its family group.

use symcrys::CatalogueKey;
use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::MagneticPointGroup;

fn main() -> Result<(), symcrys::Error> {
    let class: CrystalClass = "-3m".parse()?;
    for &group in MagneticPointGroup::ALL {
        if group.crystal_class() != class {
            continue;
        }
        let setting = group.standard_setting();
        let subgroup = setting.unitary_subgroup().key();
        println!(
            "{group}: family group {}, unitary subgroup {subgroup} of order {}",
            setting.family_group_map().setting(),
            subgroup.order()
        );
    }
    let grey = MagneticPointGroup::Grey(class).standard_setting();
    let map = grey.family_group_map();
    for k in [1, 13] {
        let image = map.setting().operations()[map.correspondence()[k]];
        println!("{} onto {image}", grey.operations()[k]);
    }
    Ok(())
}

//! A crystal class read from its symbol, its order, and a site symmetry in its standard setting.

use symcrys::Uvw;
use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let class: CrystalClass = "m-3m".parse()?;
    println!("{class}: order {}", class.order());
    let setting = class.standard_setting();
    let site = setting.site_symmetry(Uvw([1, 1, 0]))?;
    println!("multiplicity of [110]: {}", site.multiplicity);
    Ok(())
}

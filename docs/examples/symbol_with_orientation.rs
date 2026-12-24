//! The symbol 31m read as a crystal class, which has no orientation, and as a setting, which has:
//! the setting each gives, and the independent components of the piezoelectric tensor in it.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{Error, Setting, TensorProperty};

/// The independent components of the piezoelectric tensor by the letters of their indices.
fn components(setting: Setting<CrystalClass>) -> String {
    let form = setting.tensor_form(TensorProperty::Piezoelectric.spec());
    let names: Vec<String> = form
        .parameters()
        .iter()
        .map(|indices| {
            let letters = indices.iter().map(|&i| ["x", "y", "z"][usize::from(i)]);
            letters.collect()
        })
        .collect();
    names.join(" ")
}

fn main() -> Result<(), Error> {
    let class: CrystalClass = "31m".parse()?;
    let standard = class.standard_setting();
    println!("as a class: {class}, standard setting {standard}");
    println!("  {}", components(standard));
    let setting: Setting<CrystalClass> = "31m".parse()?;
    println!("as a setting: {setting}");
    println!("  {}", components(setting));
    Ok(())
}

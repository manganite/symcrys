//! The crystal forms of 321 by Wyckoff position: multiplicity and letter, oriented face symmetry,
//! type and the Miller indices of the first face, the basic form of each position first.

use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let setting = "32".parse::<CrystalClass>()?.standard_setting();
    for form in setting.crystal_forms() {
        let kind = if form.is_basic() { "basic" } else { "limiting" };
        println!(
            "{}{} {}: {} {} ({kind})",
            form.multiplicity(),
            form.letter(),
            form.face_symmetry_symbol(),
            form.form_type(),
            form.miller_indices()
        );
    }
    Ok(())
}

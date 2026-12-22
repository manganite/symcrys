//! The types of the crystal forms of 321: their names, their number of faces and their
//! eigensymmetry, the symmetry of a form as a polyhedron of its own.

use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let setting = "32".parse::<CrystalClass>()?.standard_setting();
    for form in setting.crystal_forms() {
        let form_type = form.form_type();
        println!(
            "{form_type}: {}, {} faces, eigensymmetry {}",
            form_type.names().join(" or "),
            form_type.faces(),
            form_type.eigensymmetry()
        );
    }
    Ok(())
}

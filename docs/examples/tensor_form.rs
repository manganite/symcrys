//! The form of the piezoelectric tensor under 321: its independent components, each with the
//! components it fixes and their coefficients, and the number of its relations.

use symcrys::TensorProperty;
use symcrys::crystal_classes::CrystalClass;

/// The letters of the indices of a component of rank 3, from its place in a row of the form.
fn letters(component: usize) -> String {
    [component / 9, component / 3 % 3, component % 3]
        .map(|index| ["x", "y", "z"][index])
        .concat()
}

fn main() -> Result<(), symcrys::Error> {
    let setting = "32".parse::<CrystalClass>()?.standard_setting();
    let form = setting.tensor_form(TensorProperty::Piezoelectric.spec());
    println!("{setting}: {} independent components", form.basis().len());
    for (indices, row) in form.parameters().iter().zip(form.basis()) {
        let name: Vec<&str> = indices
            .iter()
            .map(|&i| ["x", "y", "z"][usize::from(i)])
            .collect();
        let terms: Vec<String> = (0..row.len())
            .filter(|&component| row[component] != 0.0)
            .map(|component| format!("{} {:.0}", letters(component), row[component]))
            .collect();
        println!("  {}: {}", name.concat(), terms.join(", "));
    }
    println!("{} relations", form.relations().len());
    Ok(())
}

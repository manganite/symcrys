//! The form of the linear magnetoelectric tensor under each magnetic group of the class -3m: each
//! independent component with the components it fixes and their coefficients.

use symcrys::MagneticTensorProperty;
use symcrys::magnetic_point_groups::MagneticPointGroup;

fn main() -> Result<(), symcrys::Error> {
    let spec = MagneticTensorProperty::Magnetoelectric.spec();
    for symbol in ["-3m1'", "-3m", "-3m'", "-3'm'", "-3'm"] {
        let group: MagneticPointGroup = symbol.parse()?;
        let form = group.standard_setting().tensor_form(spec);
        if form.basis().is_empty() {
            println!("{group}: the tensor vanishes");
            continue;
        }
        println!("{group}");
        for (indices, row) in form.parameters().iter().zip(form.basis()) {
            let name: Vec<&str> = indices
                .iter()
                .map(|&i| ["x", "y", "z"][usize::from(i)])
                .collect();
            let terms: Vec<String> = (0..row.len())
                .filter(|&c| row[c] != 0.0)
                .map(|c| {
                    let letters = [c / 3, c % 3].map(|index| ["x", "y", "z"][index]).concat();
                    format!("{letters} {:.0}", row[c])
                })
                .collect();
            println!("  {}: {}", name.concat(), terms.join(", "));
        }
    }
    Ok(())
}

//! The elastic constants of quartz, class 32, by classes: those that are equal or opposite, and the
//! one that others determine, with the pairs of indices in Voigt's notation.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{ComponentClass, IntrinsicSymmetry, TensorKind, TensorRank, TensorSpec};

/// The name of a component, such as c14 for xxyz.
fn name(c: &[u8]) -> String {
    let number = |i: u8, j: u8| if i == j { i + 1 } else { 9 - (i + 1) - (j + 1) };
    let (a, b) = (number(c[0], c[1]), number(c[2], c[3]));
    format!("c{}{}", a.min(b), a.max(b))
}

/// The names of the components of a class with their signs, each once.
fn members(class: &ComponentClass) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for (component, &factor) in class.components().iter().zip(class.factors()) {
        let name = format!("{}{}", if factor < 0.0 { "-" } else { "" }, name(component));
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

fn main() -> Result<(), symcrys::Error> {
    let elastic = TensorSpec::new(
        TensorRank::Four,
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricPairsExchangeable,
    )?;
    let quartz = "32".parse::<CrystalClass>()?.standard_setting();
    let classes = quartz.tensor_form(elastic).component_classes();
    for class in classes {
        let mut line = members(class).join(" = ");
        if !class.is_independent() {
            let terms: Vec<String> = class
                .terms()
                .iter()
                .map(|&(of, coefficient)| {
                    format!("{coefficient:+.1} {}", name(&classes[of].components()[0]))
                })
                .collect();
            line = format!("{line} = {}", terms.join(" "));
        }
        println!("{line}");
    }
    Ok(())
}

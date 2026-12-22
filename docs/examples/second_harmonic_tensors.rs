//! The tensors of second-harmonic generation of chromium oxide above and below its Néel
//! temperature: the independent components of the polar time-even and time-odd susceptibility and
//! of the axial time-even one, and of the polar one under the unitary subgroup.

use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{
    IntrinsicSymmetry, MagneticTensorSpec, TensorForm, TensorKind, TensorRank, TensorSpec,
    TimeParity,
};

/// The independent components by the letters of their indices, or "vanishes".
fn components(form: &TensorForm) -> String {
    if form.parameters().is_empty() {
        return "vanishes".to_string();
    }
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

fn main() -> Result<(), symcrys::Error> {
    let kinds = [
        (TensorKind::Polar, TimeParity::Even),
        (TensorKind::Polar, TimeParity::Odd),
        (TensorKind::Axial, TimeParity::Even),
    ];
    let symmetry = IntrinsicSymmetry::SymmetricLastPair;
    for symbol in ["-3m1'", "-3'm'"] {
        let group: MagneticPointGroup = symbol.parse()?;
        println!("{group}");
        let setting = group.standard_setting();
        for (kind, parity) in kinds {
            let spec = TensorSpec::new(TensorRank::Three, kind, symmetry)?;
            let form = setting.tensor_form(MagneticTensorSpec::new(spec, parity));
            println!("  {kind}, {parity}: {}", components(form));
        }
        let subgroup = setting
            .unitary_subgroup()
            .setting()
            .expect("the unitary subgroup has a setting");
        let polar = TensorSpec::new(TensorRank::Three, TensorKind::Polar, symmetry)?;
        println!(
            "  polar, unitary subgroup {}: {}",
            subgroup.key(),
            components(subgroup.tensor_form(polar))
        );
    }
    Ok(())
}

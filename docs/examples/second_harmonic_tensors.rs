//! The tensors of second-harmonic generation of chromium oxide above and below its Néel
//! temperature: the independent components of the polar time-even and time-odd susceptibility and
//! of the axial time-even one.

use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{
    IntrinsicSymmetry, MagneticTensorSpec, TensorKind, TensorRank, TensorSpec, TimeParity,
};

fn main() -> Result<(), symcrys::Error> {
    let kinds = [
        (TensorKind::Polar, TimeParity::Even),
        (TensorKind::Polar, TimeParity::Odd),
        (TensorKind::Axial, TimeParity::Even),
    ];
    for symbol in ["-3m1'", "-3'm'"] {
        let group: MagneticPointGroup = symbol.parse()?;
        println!("{group}");
        for (kind, parity) in kinds {
            let spec = TensorSpec::new(
                TensorRank::Three,
                kind,
                IntrinsicSymmetry::SymmetricLastPair,
            )?;
            let form = group
                .standard_setting()
                .tensor_form(MagneticTensorSpec::new(spec, parity));
            let names: Vec<String> = form
                .parameters()
                .iter()
                .map(|indices| {
                    let letters = indices.iter().map(|&i| ["x", "y", "z"][usize::from(i)]);
                    letters.collect()
                })
                .collect();
            let components = if names.is_empty() {
                "vanishes".to_string()
            } else {
                names.join(" ")
            };
            println!("  {kind}, {parity}: {components}");
        }
    }
    Ok(())
}

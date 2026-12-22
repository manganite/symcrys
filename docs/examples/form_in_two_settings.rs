//! The independent components of the gyration tensor under the class 2 in its settings with
//! unique axis b and c, and under a group of Cartesian operations with its twofold axis along z.

use symcrys::crystal_classes::CrystalClass;
use symcrys::{CartesianGroup, CartesianOp, NonMagnetic, TensorForm, TensorProperty};

/// The independent components by the letters of their indices.
fn components(form: &TensorForm) -> String {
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
    let spec = TensorProperty::Gyrotropic.spec();
    let class: CrystalClass = "2".parse()?;
    for number in [1, 2] {
        let setting = class.setting(number)?;
        println!("{setting}: {}", components(setting.tensor_form(spec)));
    }
    let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let twofold = [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]];
    let group = CartesianGroup::new(&[
        CartesianOp::new(identity, NonMagnetic)?,
        CartesianOp::new(twofold, NonMagnetic)?,
    ])?;
    println!("Cartesian group: {}", components(group.tensor_form(spec)?));
    Ok(())
}

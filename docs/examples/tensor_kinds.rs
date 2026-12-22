//! The kind of the tensor of each named property and that of the elastic stiffnesses: rank, polar
//! or axial, time parity, intrinsic symmetry, and the independent components that this symmetry
//! alone leaves, those under the group 1.

use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{
    IntrinsicSymmetry, MagneticTensorProperty, MagneticTensorSpec, TensorKind, TensorRank,
    TensorSpec,
};

fn main() -> Result<(), symcrys::Error> {
    let elastic = TensorSpec::new(
        TensorRank::Four,
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricPairsExchangeable,
    )?;
    let mut kinds: Vec<(String, MagneticTensorSpec)> = MagneticTensorProperty::ALL
        .iter()
        .map(|property| (property.to_string(), property.spec()))
        .collect();
    kinds.push(("elastic stiffnesses".to_string(), elastic.into()));
    let group = MagneticPointGroup::White(CrystalClass::_1).standard_setting();
    for (name, magnetic) in kinds {
        let spec = magnetic.spec();
        println!(
            "{name}: rank {}, {}, {}, {}; {} components",
            spec.rank().number(),
            spec.kind(),
            magnetic.time_parity(),
            spec.intrinsic_symmetry(),
            group.tensor_form(magnetic).parameters().len()
        );
    }
    Ok(())
}

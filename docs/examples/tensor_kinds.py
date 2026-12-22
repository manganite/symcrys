"""The kind of the tensor of each named property and that of the elastic stiffnesses: rank, polar
or axial, time parity, intrinsic symmetry, and the independent components that this symmetry
alone leaves, those under the group 1."""

from symcrys import (
    IntrinsicSymmetry,
    MagneticTensorProperty,
    MagneticTensorSpec,
    TensorKind,
    TensorRank,
    TensorSpec,
)
from symcrys.magnetic_point_groups import MagneticPointGroup

elastic = TensorSpec(
    TensorRank.Four, TensorKind.Polar, IntrinsicSymmetry.SymmetricPairsExchangeable
)
kinds = [(str(p), p.spec()) for p in MagneticTensorProperty]
kinds.append(("elastic stiffnesses", MagneticTensorSpec(elastic)))
group = MagneticPointGroup("1").standard_setting()
for name, magnetic in kinds:
    spec = magnetic.spec()
    count = len(group.tensor_form(magnetic).parameters())
    print(
        f"{name}: rank {spec.rank().number()}, {spec.kind()}, {magnetic.time_parity()}, "
        f"{spec.intrinsic_symmetry()}; {count} components"
    )

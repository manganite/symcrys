"""The tensors of second-harmonic generation of chromium oxide above and below its Néel
temperature: the independent components of the polar time-even and time-odd susceptibility and
of the axial time-even one, and of the polar one under the unitary subgroup."""

from symcrys import (
    IntrinsicSymmetry,
    MagneticTensorSpec,
    TensorKind,
    TensorRank,
    TensorSpec,
    TimeParity,
)
from symcrys.magnetic_point_groups import MagneticPointGroup

kinds = [
    (TensorKind.Polar, TimeParity.Even),
    (TensorKind.Polar, TimeParity.Odd),
    (TensorKind.Axial, TimeParity.Even),
]
for symbol in ["-3m1'", "-3'm'"]:
    group = MagneticPointGroup(symbol)
    print(group)
    for kind, parity in kinds:
        spec = TensorSpec(TensorRank.Three, kind, IntrinsicSymmetry.SymmetricLastPair)
        form = group.standard_setting().tensor_form(MagneticTensorSpec(spec, parity))
        names = ["".join("xyz"[i] for i in indices) for indices in form.parameters()]
        print(f"  {kind}, {parity}: {' '.join(names) or 'vanishes'}")
    subgroup = group.standard_setting().unitary_subgroup().setting()
    assert subgroup is not None, "the unitary subgroup has a setting"
    form = subgroup.tensor_form(
        TensorSpec(TensorRank.Three, TensorKind.Polar, IntrinsicSymmetry.SymmetricLastPair)
    )
    names = ["".join("xyz"[i] for i in indices) for indices in form.parameters()]
    print(f"  polar, unitary subgroup {subgroup.key()}: {' '.join(names) or 'vanishes'}")

"""The tensors of second-harmonic generation of chromium oxide above and below its Néel
temperature: the independent components of the polar time-even and time-odd susceptibility and
of the axial time-even one."""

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

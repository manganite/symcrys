"""The independent components of the gyration tensor under the class 2 in its settings with
unique axis b and c, and under a group of Cartesian operations with its twofold axis along z."""

from symcrys import CartesianGroup, CartesianOp, TensorForm, TensorProperty
from symcrys.crystal_classes import CrystalClass


def components(form: TensorForm) -> str:
    """The independent components by the letters of their indices."""
    return " ".join("".join("xyz"[i] for i in indices) for indices in form.parameters())


spec = TensorProperty.Gyrotropic.spec()
for number in [1, 2]:
    setting = CrystalClass("2").setting(number)
    print(f"{setting}: {components(setting.tensor_form(spec))}")
identity = CartesianOp([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
twofold = CartesianOp([[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]])
group = CartesianGroup([identity, twofold])
print(f"Cartesian group: {components(group.tensor_form(spec))}")

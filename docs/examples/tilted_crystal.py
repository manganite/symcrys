"""The piezoelectric tensor of barium titanate, class 4mm, in pC/N, in a laboratory against which the
crystal is tilted by 0.2 degrees about y: from the form of the setting, turned; from the components
that are independent in the laboratory, rounded; and from a basis found with the matrices of the
group."""

from math import cos, radians, sin

import numpy as np

from symcrys import CartesianGroup, CartesianOp, OrthogonalMatrix, Tensor, TensorProperty
from symcrys.crystal_classes import CrystalClass

spec = TensorProperty.Piezoelectric.spec()
setting = CrystalClass("4mm").standard_setting()
form = setting.tensor_form(spec)

# The independent components d_xxz = d15 / 2, d_zxx = d31 and d_zzz = d33 of the setting. The
# columns of the matrix are the axes of the crystal in the laboratory.
crystal = Tensor(spec, np.array([392 / 2, -34.5, 85.6]) @ form.basis())
c, s = cos(radians(0.2)), sin(radians(0.2))
tilt = np.array([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]])
laboratory = np.array(crystal.rotated(OrthogonalMatrix(tilt)).components())
print(f"tensor of the setting {setting}, turned: d_zzz = {laboratory[26]:.3f}")

# The form of the turned group, and the tensor from its independent components to three decimals.
operations = [CartesianOp(tilt @ op.matrix() @ tilt.T) for op in setting.cartesian_operations()]
group = CartesianGroup(operations)
tilted = group.tensor_form(spec)
names = " ".join("".join("xyz"[i] for i in indices) for indices in tilted.parameters())
largest = np.abs(tilted.basis()).max()
print(f"form of the turned group: {names}, largest factor {largest / 1e6:.0f} million")
kept = [round(float(laboratory[9 * i + 3 * j + k]), 3) for i, j, k in tilted.parameters()]
print(f"  from these to three decimals: d_zzz = {(np.array(kept) @ tilted.basis())[26]:.0f}")

# From the matrices alone: the form of the setting, turned by the orientation of the group. Its rows
# are orthogonal to each other for this form, so that a value is a projection.
found = group.point_group()
key = None if found is None else found.key()
if found is None or not isinstance(key, CrystalClass):
    raise AssertionError("the group is a crystal class")
orientation = OrthogonalMatrix(found.orientation())
rows = np.array(key.standard_setting().tensor_form(spec).basis())
basis = np.array([Tensor(spec, row).rotated(orientation).components() for row in rows])
values = [round(float(laboratory @ row / (row @ row)), 3) for row in basis]
print(f"form of {key}, turned: values {' '.join(f'{x:.3f}' for x in values)}")
print(f"  from these to three decimals: d_zzz = {(np.array(values) @ basis)[26]:.3f}")

"""The piezoelectric tensor of right-handed quartz from its two independent coefficients in pC/N,
d11 = 2.27 and d14 = -0.67: every component by the form of 321, and the matrix in Voigt's
notation."""

from symcrys import Tensor, TensorProperty, VoigtFactor
from symcrys.crystal_classes import CrystalClass

spec = TensorProperty.Piezoelectric.spec()
form = CrystalClass("32").standard_setting().tensor_form(spec)
# The independent components of the form: d_xxx = d11 and d_xyz = d14 / 2.
values = [2.27, -0.67 / 2]
tensor = Tensor(spec, values @ form.basis())
voigt = tensor.to_voigt([VoigtFactor.Two])
for i in range(3):
    print(" ".join(f"{float(voigt[i, j]):5.2f}" for j in range(6)))
read = Tensor.read_voigt(spec, voigt, [VoigtFactor.Two])
assert read == tensor, "the matrix is read back as another tensor"
print("read back: the same tensor")

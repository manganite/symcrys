"""The elastic stiffness of silicon along `[100]`, `[110]` and `[111]`, in 10^11 N/m^2: the
component 11 of its tensor in a frame with x along each direction."""

from math import sqrt

from symcrys import (
    IntrinsicSymmetry,
    OrthogonalMatrix,
    Tensor,
    TensorKind,
    TensorRank,
    TensorSpec,
    VoigtFactor,
)

spec = TensorSpec(TensorRank.Four, TensorKind.Polar, IntrinsicSymmetry.SymmetricPairsExchangeable)
factors = [VoigtFactor.One, VoigtFactor.One]
c11, c12, c44 = 1.66, 0.64, 0.80
stiffnesses = [
    [c11, c12, c12, 0.0, 0.0, 0.0],
    [c12, c11, c12, 0.0, 0.0, 0.0],
    [c12, c12, c11, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, c44, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0, c44, 0.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, c44],
]
silicon = Tensor.read_voigt(spec, stiffnesses, factors)
r, s, t = sqrt(1 / 2), sqrt(1 / 3), sqrt(1 / 6)
# The rows are the new axes in the old frame.
frames = {
    "[100]": [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    "[110]": [[r, r, 0.0], [-r, r, 0.0], [0.0, 0.0, 1.0]],
    "[111]": [[s, s, s], [r, -r, 0.0], [t, t, -2 * t]],
}
for direction, axes in frames.items():
    rotated = silicon.rotated(OrthogonalMatrix(axes))
    print(f"{direction}: {float(rotated.to_voigt(factors)[0, 0]):.3f}")

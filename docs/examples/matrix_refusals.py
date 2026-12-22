"""Rotations of other orders than those of the crystals, and what is refused of matrices: a fivefold
rotation makes a group without a point group of the catalogue, a sevenfold one none, nor do two
axes that generate infinitely many rotations; three decimals are too few for the default tolerance;
two tolerances cannot hold; and the zero vector is no direction."""

import math

from symcrys import (
    CartesianGroup,
    CartesianOp,
    InvalidToleranceError,
    NotCrystallographicOrderError,
    NotOrthogonalError,
    ToleranceBelowDeviationError,
    ZeroVectorError,
)


def rotation(n: int) -> CartesianOp:
    """The rotation by 360°/n about z."""
    c, s = math.cos(2 * math.pi / n), math.sin(2 * math.pi / n)
    return CartesianOp([[c, -s, 0], [s, c, 0], [0, 0, 1]])


def threefold(s: float) -> CartesianOp:
    """The rotation by 120° about z, with the sine written as s."""
    return CartesianOp([[-0.5, -s, 0], [s, -0.5, 0], [0, 0, 1]])


fivefold = CartesianGroup([rotation(5)])
named = "no point group of the catalogue" if fivefold.point_group() is None else "a point group"
print(f"360°/5: {len(fivefold.exact_operations())} operations, {named}")
try:
    CartesianGroup([rotation(7)])
except NotCrystallographicOrderError as error:
    print(f"360°/7: operation {error.index} has none of the orders 1, 2, 3, 4, 5 and 6")
else:
    raise AssertionError("a sevenfold rotation is refused")
threefold_x = CartesianOp([[1, 0, 0], [0, -0.5, -0.866025], [0, 0.866025, -0.5]])
try:
    CartesianGroup([rotation(4), threefold_x])
except NotCrystallographicOrderError as error:
    if error.index is not None:
        raise
    print("4 along z, 3 along x: they generate a rotation of another order")
else:
    raise AssertionError("a fourfold and a threefold axis at 90° generate no finite group")

try:
    CartesianGroup([threefold(0.866)])
except NotOrthogonalError as error:
    print(f"0.866: not orthogonal by {error.deviation:.6f}")
else:
    raise AssertionError("three decimals are too few for the default tolerance")
within = CartesianGroup([threefold(0.866)], tolerance=0.001).point_group()
if within is None:
    raise AssertionError("the group is crystallographic")
print(f"0.866, tolerance 0.001: point group {within.key()}")
try:
    CartesianGroup([threefold(0.866)], tolerance=0.3)
except InvalidToleranceError as error:
    print(f"tolerance 0.3: not below {error.bound:.3f}")
else:
    raise AssertionError("the tolerance does not tell two operations apart")
try:
    CartesianGroup([threefold(0.866025)]).site_symmetry([0, 0, 1], tolerance=1e-9)
except ToleranceBelowDeviationError as error:
    print(f"0.866025, a direction within 1e-9: below {error.operator_deviation:.7f}")
else:
    raise AssertionError("six decimals do not decide a direction within 1e-9")
try:
    fivefold.orbit([0, 0, 0])
except ZeroVectorError:
    print("0,0,0: no direction")
else:
    raise AssertionError("the zero vector is no direction")

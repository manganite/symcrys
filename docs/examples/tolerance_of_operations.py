"""A threefold rotation written to three decimals: refused within the default tolerance, a group
within 10⁻³, whose directions are then compared within no less than the error of its matrices."""

from symcrys import CartesianGroup, CartesianOp, NotOrthogonalError, ToleranceBelowDeviationError

threefold = CartesianOp([[-0.5, -0.866, 0.0], [0.866, -0.5, 0.0], [0.0, 0.0, 1.0]])
try:
    CartesianGroup([threefold])
except NotOrthogonalError as error:
    print(f"default tolerance: not orthogonal, by {error.deviation:.6f}")
else:
    raise AssertionError("three decimals are too few for the default tolerance")
group = CartesianGroup([threefold], tolerance=1e-3)
print(f"tolerance 0.001: a group of {len(group.exact_operations())} operations")
axis = [0.0, 0.0, 1.0]
try:
    group.site_symmetry(axis)
except ToleranceBelowDeviationError as error:
    print(f"a direction within the default: refused below {error.operator_deviation:.6f}")
else:
    raise AssertionError("the error of the matrix is above the default tolerance")
site = group.site_symmetry(axis, tolerance=1e-3)
print(f"a direction within 0.001: kept by {len(site.operations)} operations")

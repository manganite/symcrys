"""The point group 32 from two rotation matrices written to six decimals, a threefold and a twofold
one, in three Cartesian frames: its setting where the frame is that of a setting, its orientation
against the standard setting, and which operations of that setting the two are."""

from symcrys import CartesianGroup, CartesianOp, FloatArray
from symcrys.crystal_classes import CrystalClass


def vector(v: FloatArray) -> str:
    """The components of a vector to four decimals, separated by commas, without a negative zero."""
    return ",".join(f"{round(x, 4) + 0:.4f}" for x in v)


S = 0.866025
three_z = CartesianOp([[-0.5, -S, 0], [S, -0.5, 0], [0, 0, 1]])
three_x = CartesianOp([[1, 0, 0], [0, -0.5, -S], [0, S, -0.5]])
two_x = CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, -1]])
two_y = CartesianOp([[-1, 0, 0], [0, 1, 0], [0, 0, -1]])
standard = CrystalClass("32").standard_setting().operations()
for name, operations in [
    ("3 along z, 2 along x", [three_z, two_x]),
    ("3 along z, 2 along y", [three_z, two_y]),
    ("3 along x, 2 along y", [three_x, two_y]),
]:
    group = CartesianGroup(operations)
    print(f"{name}: {len(group.exact_operations())} operations")
    found = group.point_group()
    if found is None:
        raise AssertionError("the group is crystallographic")
    setting = found.setting()
    named = "no setting" if setting is None else f"setting {setting}"
    print(f"  point group {found.key()}, {named}")
    turned = found.orientation()
    print(f"  a along {vector(turned[:, 0])}, c along {vector(turned[:, 2])}")
    given = [str(standard[k]) for k in found.correspondence()]
    print(f"  given {' and '.join(given)} of the standard setting")

group = CartesianGroup([three_z])
entry = group.exact_operations()[1].matrix()[1, 0]
print(f"{S} made exact: {entry:.9f}")
print(f"a unit vector is moved by up to {group.operator_deviation():.7f} from where it should be")

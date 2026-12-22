"""Cartesian directions under the groups 32 and 3m given by matrices: whether the group is polar or
enantiomorphic, the site symmetry of the directions x, y and z with their orbits, and a direction
near z within two tolerances."""

from symcrys import EPSILON, CartesianGroup, CartesianOp, FloatArray


def vector(v: FloatArray) -> str:
    """The components of a vector to four decimals, separated by commas, without a negative zero."""
    return ",".join(f"{round(x, 4) + 0:.4f}" for x in v)


def told(holds: bool, name: str) -> str:
    """The name of a property, with "not" where it does not hold."""
    return name if holds else f"not {name}"


S = 0.866025
three_z = CartesianOp([[-0.5, -S, 0], [S, -0.5, 0], [0, 0, 1]])
two_x = CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, -1]])
mirror_x = CartesianOp([[-1, 0, 0], [0, 1, 0], [0, 0, 1]])
x, y, z = [1, 0, 0], [0, 1, 0], [0, 0, 1]
for operations, directions in [([three_z, two_x], [x, z]), ([three_z, mirror_x], [y, z])]:
    group = CartesianGroup(operations)
    found = group.point_group()
    if found is None:
        raise AssertionError("the group is crystallographic")
    polar = told(group.is_polar(), "polar")
    print(f"{found.key()}: {polar}, {told(group.is_enantiomorphic(), 'enantiomorphic')}")
    for direction in directions:
        point_group = group.site_symmetry(direction).point_group()
        if point_group is None:
            raise AssertionError("a subgroup of a crystallographic group is one")
        orbit = [vector(entry.image) for entry in group.orbit(direction)]
        print(f"  {orbit[0]}: site symmetry {point_group.key()}, orbit {'; '.join(orbit)}")

group = CartesianGroup([three_z, two_x])
for name, tolerance in [("default tolerance", EPSILON), ("tolerance 0.01", 0.01)]:
    site = group.site_symmetry([0.001, 0, 1], tolerance=tolerance)
    print(f"0.001,0,1, {name}: {vector(site.site)}, multiplicity {site.multiplicity}")

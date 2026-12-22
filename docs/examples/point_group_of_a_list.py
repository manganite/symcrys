"""The point group of a list of point operations: those of -4m2, a setting of -42m; and three
generators of m-3m in a primitive basis of the lattice F, where the group has no setting."""

from symcrys import AffineGroup, SymOp
from symcrys.crystal_classes import CrystalClass


def closed(text: str) -> AffineGroup:
    """The group that the operations of the triplets, separated by spaces, generate."""
    return AffineGroup([SymOp.parse(triplet, affine=True) for triplet in text.split()])


group = closed("x,y,z -x,-y,z y,-x,-z -y,x,-z x,-y,z -x,y,z y,x,-z -y,-x,-z")
found = group.point_group()
print(f"{found.key()}, setting {found.setting()}")
print(f"  change from the standard setting {found.change_from_standard()}")
standard = CrystalClass("-42m").standard_setting().operations()
for op, k in zip(group.point_group_map().operations(), found.correspondence(), strict=True):
    print(f"  {op} from {standard[k]}")

found = closed("z,x,y x+y+z,-z,-x -x,-y,-z").point_group()
named = "no setting" if found.setting() is None else f"setting {found.setting()}"
print(f"{found.key()}, {named}")
change = found.change_from_standard()
print(f"  change from the standard setting {change}")
print(f"  its inverse {change.inverse()}")

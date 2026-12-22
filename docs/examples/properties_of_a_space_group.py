"""The point group of the space group P3₁21 of quartz, given by its operations, and the
properties that this point group allows."""

from symcrys import AffineGroup, SymOp
from symcrys.crystal_classes import CrystalClass

texts = [
    "x,y,z",
    "-y,x-y,z+1/3",
    "-x+y,-x,z+2/3",
    "y,x,-z",
    "x-y,-y,-z+2/3",
    "-x,-x+y,-z+1/3",
]
point_group = AffineGroup([SymOp.parse(text, affine=True) for text in texts]).point_group()
crystal_class = point_group.key()
assert isinstance(crystal_class, CrystalClass), "a group of space has a crystal class"
setting = point_group.setting()
assert setting is not None, "the linear parts are those of a setting of 32"
print(f"point group {crystal_class}, setting {setting}")
for allowed in crystal_class.allowed_properties():
    print(f"  {allowed}")

"""The family decides how a symbol is read: -1 on the line and in space, 32 as a crystal class and
as a magnetic point group."""

from symcrys.crystal_classes import CrystalClass
from symcrys.line_point_groups import LinePointGroup
from symcrys.magnetic_point_groups import MagneticPointGroup

print(f"-1 as a point group of the line: {LinePointGroup('-1')}")
print(f"-1 as a crystal class: {CrystalClass('-1')}")
for text in ["32", "321'", "32'"]:
    group = MagneticPointGroup(text)
    print(
        f"{text} as a magnetic point group: {group.kind}, "
        f"crystal class {group.crystal_class()}, order {group.order()}"
    )

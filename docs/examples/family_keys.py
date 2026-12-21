"""A key of each family of groups, read from its symbol: the order of a point group, the number of
a group with translations."""

from symcrys.crystal_classes import CrystalClass
from symcrys.frieze_groups import FriezeGroup
from symcrys.line_groups import LineGroup
from symcrys.line_point_groups import LinePointGroup
from symcrys.magnetic_point_groups import MagneticPointGroup
from symcrys.plane_groups import PlaneGroup
from symcrys.plane_point_groups import PlanePointGroup

line_point_group = LinePointGroup("m")
print(f"point group of the line {line_point_group}: order {line_point_group.order()}")
line_group = LineGroup("pm")
print(f"line group {line_group}: number {line_group.number()}")
plane_point_group = PlanePointGroup("4mm")
print(f"plane point group {plane_point_group}: order {plane_point_group.order()}")
frieze_group = FriezeGroup("p2mg")
print(f"frieze group {frieze_group}: number {frieze_group.number()}")
plane_group = PlaneGroup("p4mm")
print(f"plane group {plane_group}: number {plane_group.number()}")
crystal_class = CrystalClass("m-3m")
print(f"crystal class {crystal_class}: order {crystal_class.order()}")
magnetic = MagneticPointGroup("4/m'm'm'")
print(f"magnetic point group {magnetic}: order {magnetic.order()}")

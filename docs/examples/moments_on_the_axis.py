"""The magnetic moment along c at the origin and at the points 0,0,z and 0,0,-z of the threefold
axis, in the magnetic groups of the class -3m: its coefficient of the parameter w."""

from fractions import Fraction

from symcrys.crystal_classes import CrystalClass
from symcrys.magnetic_point_groups import MagneticPointGroup

crystal_class = CrystalClass("-3m")
origin = [Fraction(0), Fraction(0), Fraction(0)]
on_the_axis = [Fraction(0), Fraction(0), Fraction(1, 3)]
for group in MagneticPointGroup:
    if group.crystal_class() is not crystal_class:
        continue
    print(group)
    setting = group.standard_setting()
    for point in [origin, on_the_axis]:
        position = setting.wyckoff_position(point)
        symbol = position.site_symmetry_symbol()
        for coordinates, moment in zip(position.coordinates(), position.moments(), strict=True):
            print(f"  {coordinates}: site symmetry {symbol}, moment {moment[2, 2]} w")

"""The Wyckoff positions of 321, positions of points, the position, site symmetry and orbit of one
point, and the position of a direction in Cartesian coordinates."""

from fractions import Fraction
from math import cos, radians, sin

from symcrys.crystal_classes import CrystalClass

setting = CrystalClass("32").standard_setting()
for position in setting.wyckoff_positions():
    coordinates = " ".join(str(c) for c in position.coordinates())
    print(
        f"{position.multiplicity()}{position.letter()} {position.site_symmetry_symbol()}: "
        f"{coordinates}"
    )
point = [Fraction(1, 2), Fraction(0), Fraction(0)]
position = setting.wyckoff_position(point)
site = setting.site_symmetry(point)
group = " ".join(str(op) for op in site.group)
print(f"{' '.join(str(x) for x in point)}: position {position.letter()}, fixed by {group}")
orbit = ", ".join(" ".join(str(x) for x in e.image) for e in setting.orbit(point))
print(f"  orbit {orbit}")
# A direction in the Cartesian frame, 0.1° from the threefold axis along z.
angle = radians(0.1)
direction = [sin(angle), 0.0, cos(angle)]
for tolerance in [0.00001, 0.01]:
    position = setting.cartesian_wyckoff_position(direction, tolerance=tolerance)
    print(
        f"0.1° from z, within {tolerance:.5f}: position {position.letter()}, "
        f"{position.site_symmetry_symbol()}"
    )

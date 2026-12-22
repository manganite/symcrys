"""The Wyckoff positions of 321, positions of points, and the position, site symmetry and orbit of
one point."""

from fractions import Fraction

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

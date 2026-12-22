"""The plane group of a pattern described with a mirror line along a through the origin: p2mg in
other axes and with another origin than in its standard setting, the change of coordinates between
the two, and the Wyckoff positions of points of the pattern."""

from fractions import Fraction

from symcrys import AffineGroup, SymOp
from symcrys.plane_groups import PlaneGroup

triplets = ["x,y", "x,-y", "-x,-y+1/2", "-x,y+1/2"]
pattern = AffineGroup([SymOp.parse(triplet, affine=True) for triplet in triplets])
found = pattern.space_group()
named = "no setting" if found.setting() is None else f"setting {found.setting()}"
print(f"{found.key()}, {named}, change {found.change_from_standard()}")
standard = PlaneGroup("p2mg").standard_setting()
for op, k in zip(pattern.reduced_operations(), found.correspondence(), strict=True):
    print(f"  {op} from {standard.operations()[k]}")

to_standard = found.change_from_standard().inverse()
for x in [
    [Fraction(1, 3), Fraction(0)],
    [Fraction(0), Fraction(1, 4)],
]:
    y = to_standard.point(x)
    position = standard.wyckoff_position(y)
    print(
        f"{','.join(str(c) for c in x)} is {','.join(str(c) for c in y)} of p2mg: "
        f"position {position.multiplicity()}{position.letter()} {position.site_symmetry_symbol()}"
    )

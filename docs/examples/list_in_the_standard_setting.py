"""A point and a face of a list without a setting, m-3m in a primitive basis of the lattice F,
carried to the standard setting: the Wyckoff position of the one, and the faces equivalent to the
other in cubic axes (ITA 2016 p. 769)."""

from fractions import Fraction

from symcrys import AffineGroup, FractionArray, Hkl, SymOp
from symcrys.crystal_classes import CrystalClass


def joined(x: FractionArray) -> str:
    """The components of a vector, separated by commas."""
    return ",".join(str(c) for c in x)


triplets = ["z,x,y", "x+y+z,-z,-x", "-x,-y,-z"]
group = AffineGroup([SymOp.parse(triplet, affine=True) for triplet in triplets])
to_standard = group.point_group().change_from_standard().inverse()
standard = CrystalClass("m-3m").standard_setting()

x = [Fraction(1, 2), Fraction(0), Fraction(0)]
y = to_standard.point(x)
position = standard.wyckoff_position(y)
print(f"point 1/2,0,0 is {joined(y)}")
print(f"  position {position.multiplicity()}{position.letter()} {position.site_symmetry_symbol()}")
print(f"  multiplicity {group.site_symmetry(x).multiplicity} modulo the lattice of the list")

point_group = group.point_group_map()
site = point_group.site_symmetry(Hkl(1, 0, 0))
faces = [joined(to_standard.face(entry.image)) for entry in point_group.orbit(Hkl(1, 0, 0))]
print(f"face 1,0,0 is {faces[0]}")
print(f"  face symmetry {site.point_group().key()}, {len(faces)} faces: {'; '.join(faces)}")

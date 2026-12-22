"""A point and a face of a list without a setting, m-3m in a primitive basis of the lattice F,
carried to the standard setting, which knows the Wyckoff position of the one and the crystal form
of the other (ITA 2016 p. 769)."""

from fractions import Fraction

from symcrys import AffineGroup, Hkl, SymOp
from symcrys.crystal_classes import CrystalClass

triplets = ["z,x,y", "x+y+z,-z,-x", "-x,-y,-z"]
group = AffineGroup([SymOp.parse(triplet, affine=True) for triplet in triplets])
to_standard = group.point_group().change_from_standard().inverse()
standard = CrystalClass("m-3m").standard_setting()

x = [Fraction(1, 2), Fraction(0), Fraction(0)]
y = to_standard.point(x)
position = standard.wyckoff_position(y)
print(f"point 1/2,0,0 is {','.join(str(c) for c in y)}")
print(f"  position {position.multiplicity()}{position.letter()} {position.site_symmetry_symbol()}")
print(f"  multiplicity {group.site_symmetry(x).multiplicity} modulo the lattice of the list")

face = ",".join(str(c) for c in to_standard.face(Hkl(1, 0, 0)))
print(f"face 1,0,0 is {face}")
for form in standard.crystal_forms():
    if str(form.miller_indices()) == face:
        print(f"  {form.form_type()}, {form.multiplicity()} faces")

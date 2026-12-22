"""The symmetry elements of a plane group, once modulo the lattice: the kind and location of
each, with the n of a rotation point and the glide vector of a glide line; then the number of
each kind that meets the unit cell."""

from fractions import Fraction

from symcrys import SymmetryElementKind
from symcrys.plane_groups import PlaneGroup

p4gm = PlaneGroup("p4gm").standard_setting()
for e in p4gm.symmetry_elements():
    if e.dimension() == 0:
        line = f"{e.kind} {e.n} at {e.location}"
    else:
        line = f"{e.kind} at {e.location}"
    v = e.intrinsic_translation
    if v is not None:
        line += f", glide vector {v[0]},{v[1]}"
    print(line)
cell = p4gm.symmetry_elements_in([Fraction(0), Fraction(0)], [Fraction(1), Fraction(1)])
print(f"meeting the unit cell: {len(cell)}")
for kind in SymmetryElementKind:
    count = sum(1 for e in cell if e.kind is kind)
    if count > 0:
        print(f"  {kind}: {count}")

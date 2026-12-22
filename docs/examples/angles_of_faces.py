"""Angles between faces and between directions of 321, in degrees, in the lattice basis of the
setting: the hexagonal basis, whose angle between a and b is 120°."""

from symcrys import Hkil, Uvw
from symcrys.crystal_classes import CrystalClass

# Each angle is printed to one decimal, as the page shows it.
basis = CrystalClass("32").standard_setting().lattice_basis()
for first, second in [("(10-10)", "(01-10)"), ("(10-10)", "(0001)")]:
    angle = basis.angle_between_faces(Hkil(first).to_hkl(), Hkil(second).to_hkl())
    print(f"{first} and {second}: {angle:.1f}")
a, b = Uvw(1, 0, 0), Uvw(0, 1, 0)
print(f"{a} and {b}: {basis.angle_between_directions(a, b):.1f}")

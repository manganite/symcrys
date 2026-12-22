"""The orbit of an exact point under a plane group: its images modulo the lattice, each with the
operations that map the point onto it."""

from fractions import Fraction

from symcrys.plane_groups import PlaneGroup

p4gm = PlaneGroup("p4gm").standard_setting()
for entry in p4gm.orbit([Fraction(1, 4), Fraction(3, 4)]):
    operations = "; ".join(str(p4gm.operations()[g]) for g in entry.operations)
    print(f"{','.join(str(c) for c in entry.image)} by {operations}")

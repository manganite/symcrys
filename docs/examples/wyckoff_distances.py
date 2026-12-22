"""The distance of an exact point to every Wyckoff position of a plane group, per coordinate, with
the point of each position nearest to it."""

from fractions import Fraction

from symcrys.plane_groups import PlaneGroup

p4gm = PlaneGroup("p4gm").standard_setting()
for distance in p4gm.wyckoff_distances([Fraction(1, 10), Fraction(1, 3)]):
    nearest = ",".join(str(c) for c in distance.point)
    print(f"{distance.position.letter()}: {distance.distance} at {nearest}")

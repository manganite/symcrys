"""Lattice directions and faces read from their text and written in three and in four indices
(hexagonal axes), carried by an operation, and the zone axis of two faces."""

from symcrys import Hkil, Hkl, Uvw
from symcrys.crystal_classes import CrystalClass

a = Uvw("[100]", dimension=3)
print(f"{a} = {a.to_uvtw()}")
prism = Hkl("(100)", dimension=3)
print(f"{prism} = {prism.to_hkil()}")
rhombohedron = Hkil("(10-11)")
print(f"{rhombohedron} = {rhombohedron.to_hkl()}")

setting = CrystalClass("32").standard_setting()
op = setting.operations()[1]
image, face = op.direction(a), op.face(prism)
print(f"{op} maps {a} onto {image} and {prism} onto {face} = {face.to_hkil()}")

other = Hkl(0, 1, 0)
axis = prism.zone_axis(other)
assert axis is not None, "two faces that are not parallel have a zone axis"
print(f"zone axis of {prism} and {other}: {axis}")

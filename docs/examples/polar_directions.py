"""Polar and nonpolar directions of 321: a direction is polar where its orbit does not hold the
opposite direction."""

from symcrys import Uvw
from symcrys.crystal_classes import CrystalClass

setting = CrystalClass("32").standard_setting()
for direction in [Uvw(1, 0, 0), Uvw(0, 0, 1), Uvw(1, 2, 0), Uvw(1, 0, 1)]:
    orbit = setting.orbit(direction)
    opposite = Uvw(*(-x for x in direction.indices))
    polar = "nonpolar" if any(e.image == opposite for e in orbit) else "polar"
    images = " ".join(str(e.image) for e in orbit)
    print(f"{direction}: {polar}; orbit {images}")

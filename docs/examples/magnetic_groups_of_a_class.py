"""The magnetic point groups of the crystal class -3m: the white, the grey and the three
black-and-white groups, each with its order, Schoenflies and Shubnikov symbol."""

from symcrys.crystal_classes import CrystalClass
from symcrys.magnetic_point_groups import MagneticPointGroup

kinds = {"White": "white", "Grey": "grey", "BlackWhite": "black-and-white"}
crystal_class = CrystalClass("-3m")
for group in MagneticPointGroup:
    if group.crystal_class() is not crystal_class:
        continue
    print(
        f"{group}: {kinds[group.kind]}, {group.order()} operations, "
        f"{group.schoenflies_symbol()}, {group.shubnikov_symbol()}"
    )

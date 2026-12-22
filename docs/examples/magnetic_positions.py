"""The Wyckoff positions of -3'm' with the magnetic moments allowed at them: at each coordinate
the directions of the parameters u, v and w of the moment, written as lattice directions."""

from symcrys import IntArray, Uvw
from symcrys.magnetic_point_groups import MagneticPointGroup


def directions(moment: IntArray) -> str:
    """The columns of the matrix of a moment that are not zero, the directions of its parameters."""
    columns = [[int(moment[i, j]) for i in range(3)] for j in range(3)]
    return " ".join(str(Uvw(*column)) for column in columns if any(column)) or "no moment"


setting = MagneticPointGroup("-3'm'").standard_setting()
for position in setting.wyckoff_positions():
    print(f"{position.multiplicity()}{position.letter()} {position.site_symmetry_symbol()}")
    for coordinates, moment in zip(position.coordinates(), position.moments(), strict=True):
        print(f"  {coordinates}: {directions(moment)}")

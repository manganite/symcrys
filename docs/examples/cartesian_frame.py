"""The Cartesian frame of a setting: the basis of its lattice in the frame, its generators as
Cartesian matrices, and the orbit of a Cartesian direction."""

import numpy as np
from numpy.typing import NDArray

from symcrys.crystal_classes import CrystalClass


def print_rows(matrix: NDArray[np.float64]) -> None:
    """Prints the rows of a matrix, each entry to three decimals."""
    for row in matrix:
        print(f"  {' '.join(f'{x:.3f}' for x in row)}")


setting = CrystalClass("32").standard_setting()
print(f"{setting}: a, b, c as columns")
print_rows(setting.lattice_basis().basis())
for op, cartesian in zip(setting.generators(), setting.cartesian_generators()):
    print(f"generator {op}")
    print_rows(cartesian.matrix())
count = len(setting.cartesian_operations())
print(f"{count} Cartesian operations")
orbit = setting.cartesian_group().orbit([1.0, 0.0, 0.0])
print(f"{len(orbit)} directions equivalent to the x axis")

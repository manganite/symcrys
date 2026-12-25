"""The basis of a lattice made from the parameters of a hexagonal cell: its metric, the angles
between directions and between faces, its parameters read back, and the operations of 6/mmm that
its Bravais group holds, beside those that a cell with a ≠ b keeps; and a basis given by its
matrix, a primitive cell of the lattice cF."""

from symcrys import Hkl, Uvw
from symcrys.crystal_classes import CrystalClass
from symcrys.lattices import CellParameters, LatticeBasis


def parameters_of(basis: LatticeBasis) -> CellParameters:
    """The parameters of a basis of space."""
    parameters = basis.parameters()
    assert isinstance(parameters, CellParameters), "a basis of space"
    return parameters


hexagonal = CellParameters(4.0, 4.0, 6.0, 90.0, 90.0, 120.0).lattice_basis()
metric = hexagonal.metric()
for i in range(3):
    # Adding 0.0 writes a zero as 0.0 whatever its sign.
    print("metric", " ".join(f"{metric[i, j] + 0.0:.1f}" for j in range(3)))
print(f"angle [100] [110]: {hexagonal.angle_between_directions(Uvw(1, 0, 0), Uvw(1, 1, 0)):.1f}°")
print(f"angle (100) (010): {hexagonal.angle_between_faces(Hkl(1, 0, 0), Hkl(0, 1, 0)):.1f}°")
p = parameters_of(hexagonal)
print(f"a {p.a:.4f}, b {p.b:.4f}, c {p.c:.4f}, α {p.alpha:.1f}°, β {p.beta:.1f}°, γ {p.gamma:.1f}°")

operations = CrystalClass("6/mmm").standard_setting().operations()
kept = hexagonal.operations_in_bravais_group(operations)
print(f"6/mmm in the hexagonal cell: {len(kept)} of {len(operations)} operations")
other = CellParameters(4.0, 4.2, 6.0, 90.0, 90.0, 120.0).lattice_basis()
kept = other.operations_in_bravais_group(operations)
print(f"6/mmm in a cell with a ≠ b: {'; '.join(str(operations[i]) for i in kept)}")

cf = LatticeBasis([[0.0, 0.5, 0.5], [0.5, 0.0, 0.5], [0.5, 0.5, 0.0]])
p = parameters_of(cf)
print(f"primitive cell of cF: a {p.a:.4f}, b {p.b:.4f}, c {p.c:.4f}, α {p.alpha:.1f}°")
print(f"  volume {cf.volume():.4f}")

"""Cells of the Bravais lattices hR, hP and cI and the changes of basis between them, as the new
basis vectors in the old ones and the origin."""

from symcrys.lattices import (
    BravaisLattice,
    CentredCubicCell,
    HexagonalCell,
    LatticeCell,
    RhombohedralCell,
    RhombohedralSetting,
    TripleHexagonalCell,
)

primitive = LatticeCell.HR(RhombohedralCell.Rhombohedral())
for setting in RhombohedralSetting:
    triple = RhombohedralCell.Hexagonal(TripleHexagonalCell.R1, setting)
    change = primitive.change_to(LatticeCell.HR(triple))
    print(f"hR, primitive rhombohedral cell to {TripleHexagonalCell.R1} {setting}: {change}")
conventional = BravaisLattice.HP.conventional_cell()
for cell in (HexagonalCell.C1, HexagonalCell.H1):
    change = conventional.change_to(LatticeCell.HP(cell))
    print(f"hP, conventional cell to {cell}: {change}")
body = LatticeCell.CI(CentredCubicCell.Conventional)
change = body.change_to(LatticeCell.CI(CentredCubicCell.Primitive))
print(f"cI, conventional cell to primitive: {change}")

// Cells of the Bravais lattices hR, hP and cI and the changes of basis between them, as the new
// basis vectors in the old ones and the origin.

import {
  BravaisLattice,
  HexagonalCell,
  LatticeCell,
  RhombohedralSetting,
  TripleHexagonalCell,
} from 'symcrys';

const primitive: LatticeCell = { kind: 'HR', rhombohedralCell: { kind: 'Rhombohedral' } };
for (const setting of RhombohedralSetting.ALL) {
  const triple: LatticeCell = {
    kind: 'HR',
    rhombohedralCell: {
      kind: 'Hexagonal',
      tripleHexagonalCell: 'R1',
      rhombohedralSetting: setting,
    },
  };
  const change = LatticeCell.changeTo(primitive, triple);
  const name = `${TripleHexagonalCell.format('R1')} ${RhombohedralSetting.format(setting)}`;
  console.log(`hR, primitive rhombohedral cell to ${name}: ${change}`);
}
const conventional = BravaisLattice.conventionalCell('HP');
for (const cell of ['C1', 'H1'] as const) {
  const change = LatticeCell.changeTo(conventional, { kind: 'HP', hexagonalCell: cell });
  console.log(`hP, conventional cell to ${HexagonalCell.format(cell)}: ${change}`);
}
const body: LatticeCell = { kind: 'CI', centredCubicCell: 'Conventional' };
const change = LatticeCell.changeTo(body, { kind: 'CI', centredCubicCell: 'Primitive' });
console.log(`cI, conventional cell to primitive: ${change}`);

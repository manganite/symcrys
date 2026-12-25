// The basis of a lattice made from the parameters of a hexagonal cell: its metric, the angles
// between directions and between faces, its parameters read back, and the operations of 6/mmm that
// its Bravais group holds, beside those that a cell with a ≠ b keeps; and a basis given by its
// matrix, a primitive cell of the lattice cF.

import { CellParameters, CrystalClass, Hkl, LatticeBasis, Uvw } from 'symcrys';

/** The parameters of a basis of space. */
function parametersOf(basis: LatticeBasis): CellParameters {
  const parameters = basis.parameters();
  if (!(parameters instanceof CellParameters)) throw new Error('a basis of space');
  return parameters;
}

const fields = { a: 4.0, b: 4.0, c: 6.0, alpha: 90.0, beta: 90.0, gamma: 120.0 };
const hexagonal = new CellParameters(fields).latticeBasis();
for (const row of hexagonal.metric()) {
  // Adding 0.0 writes a zero as 0.0 whatever its sign.
  console.log(`metric ${row.map((x) => (x + 0.0).toFixed(1)).join(' ')}`);
}
const directions = hexagonal.angleBetweenDirections(new Uvw(1, 0, 0), new Uvw(1, 1, 0));
console.log(`angle [100] [110]: ${directions.toFixed(1)}°`);
const faces = hexagonal.angleBetweenFaces(new Hkl(1, 0, 0), new Hkl(0, 1, 0));
console.log(`angle (100) (010): ${faces.toFixed(1)}°`);
const p = parametersOf(hexagonal);
console.log(
  `a ${p.a.toFixed(4)}, b ${p.b.toFixed(4)}, c ${p.c.toFixed(4)}, ` +
    `α ${p.alpha.toFixed(1)}°, β ${p.beta.toFixed(1)}°, γ ${p.gamma.toFixed(1)}°`,
);

const operations = CrystalClass.of('6/mmm').standardSetting().operations();
const kept = hexagonal.operationsInBravaisGroup(operations);
console.log(`6/mmm in the hexagonal cell: ${kept.length} of ${operations.length} operations`);
const other = new CellParameters({ ...fields, b: 4.2 }).latticeBasis();
const keptByOther = other.operationsInBravaisGroup(operations).map((i) => String(operations[i]));
console.log(`6/mmm in a cell with a ≠ b: ${keptByOther.join('; ')}`);

const cf = new LatticeBasis([
  [0.0, 0.5, 0.5],
  [0.5, 0.0, 0.5],
  [0.5, 0.5, 0.0],
]);
const q = parametersOf(cf);
console.log(
  `primitive cell of cF: a ${q.a.toFixed(4)}, b ${q.b.toFixed(4)}, c ${q.c.toFixed(4)}, ` +
    `α ${q.alpha.toFixed(1)}°`,
);
console.log(`  volume ${cf.volume().toFixed(4)}`);

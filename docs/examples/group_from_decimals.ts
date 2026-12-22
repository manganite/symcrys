// The operations of P3₁21 (ITA 2006 p. 511) as another program writes them: integer matrices with
// translations in floating point, and triplets with rounded decimals. Each list is the whole group.

import { AffineGroup, SymcrysError, SymOp } from 'symcrys';

const [third, twoThirds] = [0.3333333333333333, 0.6666666666666666];
const matrices = [
  { linear: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], translation: [0, 0, 0] },
  { linear: [[0, -1, 0], [1, -1, 0], [0, 0, 1]], translation: [0, 0, third] },
  { linear: [[-1, 1, 0], [-1, 0, 0], [0, 0, 1]], translation: [0, 0, twoThirds] },
  { linear: [[0, 1, 0], [1, 0, 0], [0, 0, -1]], translation: [0, 0, 0] },
  { linear: [[1, -1, 0], [0, -1, 0], [0, 0, -1]], translation: [0, 0, twoThirds] },
  { linear: [[-1, 0, 0], [-1, 1, 0], [0, 0, -1]], translation: [0, 0, third] },
];
const triplets = 'x,y,z -y,x-y,z+0.333 -x+y,-x,z+0.667 y,x,-z x-y,-y,-z+0.667 -x,-x+y,-z+0.333';
for (const { name, operations } of [
  {
    name: 'matrices',
    operations: matrices.map(({ linear, translation }) => SymOp.read(linear, translation)),
  },
  {
    name: 'triplets',
    operations: triplets.split(' ').map((triplet) => SymOp.parse(triplet, { affine: true })),
  },
]) {
  const group = new AffineGroup(operations);
  const complete = group.isComplete() ? 'complete' : 'not complete';
  console.log(`${name}: ${group.reducedOperations().join('; ')}`);
  const pointGroup = group.pointGroup();
  console.log(`  ${complete}, point group ${pointGroup.key()}, setting ${pointGroup.setting()}`);
}

for (const z of [0.33, 0.337]) {
  try {
    SymOp.read(matrices[1].linear, [0, 0, z]);
    throw new Error('the decimal stands for no fraction');
  } catch (error) {
    if (error instanceof SymcrysError && error.kind === 'NotWrittenTranslation') {
      console.log(`${error.data.value} is refused`);
    } else {
      throw error;
    }
  }
}

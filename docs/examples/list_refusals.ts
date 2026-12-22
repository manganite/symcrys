// What is refused of a list of operations: a shear, whose powers never end, as a group; and c2mm in
// a primitive basis, whose point group is found, as a plane group.

import { AffineGroup, SymcrysError, SymOp } from 'symcrys';

try {
  new AffineGroup([SymOp.parse('x+y,y', { affine: true })]);
  throw new Error('a shear generates an infinite group');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'OrderExceeded') {
    console.log(`x+y,y: more than ${error.data.bound} operations`);
  } else {
    throw error;
  }
}

const primitive = new AffineGroup(
  ['-x,-y', 'y,x'].map((triplet) => SymOp.parse(triplet, { affine: true })),
);
console.log(`-x,-y and y,x: point group ${primitive.pointGroup().key()}`);
try {
  primitive.spaceGroup();
  throw new Error('no change of the crate reaches a primitive basis of c2mm');
} catch (error) {
  if (
    error instanceof SymcrysError &&
    error.kind === 'NotConventional' &&
    error.data.conventionalDefect.kind === 'LinearParts'
  ) {
    console.log('  no plane group: its basis is not that of a conventional cell');
  } else {
    throw error;
  }
}

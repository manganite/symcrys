// Operations from decimals: a threefold screw rotation from a text and from a matrix with a
// translation in floating point, and a translation that no decimal gives.

import { SymcrysError, SymOp } from 'symcrys';

console.log(`${SymOp.parse('-y,x-y,z+0.333', { affine: true })}`);
const linear = [[0, -1, 0], [1, -1, 0], [0, 0, 1]];
console.log(`${SymOp.read(linear, [0, 0, 0.3333333333333333])}`);
try {
  SymOp.read(linear, [0, 0, 0.1]);
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'NotWrittenTranslation') {
    console.log(`component ${error.data.component}: ${error.data.value} is refused`);
  } else {
    throw error;
  }
}
console.log(`${SymOp.parse('-y,x-y,z+1/10', { affine: true })}`);

// Operations of a magnetic space group read from the text that ITA prints, with and without time
// reversal, a product of two of them, and a text that does not state the time reversal.

import { SymcrysError, SymOp } from 'symcrys';

const screw = SymOp.parse('x+1/2,-y,-z [-u,v,w]', { affine: true, magnetic: true });
const rotation = SymOp.parse('-x,y,-z [u,-v,w]', { affine: true, magnetic: true });
const mirror = SymOp.parse('x,-y,z [-u,v,-w]', { affine: true, magnetic: true });
for (const operation of [screw, rotation, mirror]) {
  const reversal = operation.hasTimeReversal() ? 'with' : 'without';
  console.log(`${operation}: ${reversal} time reversal`);
}
console.log(`product: ${rotation.compose(mirror)}`);
try {
  SymOp.parse('-x,y,-z', { affine: true, magnetic: true });
  throw new Error('-x,y,-z does not state its time reversal');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'Parse') {
    console.log(`not read: ${error.data.input}; expected ${error.data.expected}`);
  } else {
    throw error;
  }
}

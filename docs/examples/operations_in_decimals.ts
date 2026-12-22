// Operations as another program writes them, integer matrices with translations in decimals: the
// operations (2) and (4) of P3₁21 (ITA 2006 p. 511), read as fractions, and the group they generate.

import { AffineGroup, CoordinateChange, SymOp } from 'symcrys';

const identity = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const operations = [
  { linear: [[0, -1, 0], [1, -1, 0], [0, 0, 1]], translation: [0, 0, 0.3333333333] },
  { linear: [[0, 1, 0], [1, 0, 0], [0, 0, -1]], translation: [0, 0, 0] },
].map(({ linear, translation }) => {
  // A shift of the origin is read as fractions, and any other number refused.
  const fractions = CoordinateChange.read(identity, translation).originShift();
  return new SymOp(linear, fractions);
});
const group = new AffineGroup(operations);
console.log(`read: ${operations.join('; ')}`);
console.log(`generated: ${group.reducedOperations().join('; ')}`);
console.log(`point group ${group.pointGroup().key()}`);

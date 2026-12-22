// What is refused: a P whose columns are no basis, a cell whose lattice an operation does not
// keep, and an origin shift of a point operation.

import { CoordinateChange, SymcrysError, SymOp } from 'symcrys';

try {
  CoordinateChange.parse('a,b,a+b');
  throw new Error('a, b and a+b are no basis');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'Singular') {
    console.log('a,b,a+b: linearly dependent');
  } else {
    throw error;
  }
}
const doubled = CoordinateChange.parse('2a,b,c');
const four = SymOp.parse('-y,x,z', { affine: true });
try {
  four.transformed(doubled);
  throw new Error('a fourfold rotation carries b onto -a');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'InvalidInput') {
    console.log(`${four}: no operation of the lattice 2a,b,c`);
  } else {
    throw error;
  }
}
const shift = CoordinateChange.parse('a,b,c;1/2,0,0');
const two = SymOp.parse('-x,-y,z');
try {
  two.transformed(shift);
  throw new Error('a point operation keeps its origin');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'NotChangeOfBasis') {
    console.log(`${two}: a point operation keeps 0,0,0`);
  } else {
    throw error;
  }
}
const affine = SymOp.parse('-x,-y,z', { affine: true });
console.log(`${affine} with a translation part: ${affine.transformed(shift)}`);

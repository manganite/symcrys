// Products of operations, the right one applied first, and the inverse of an operation: the
// operations (3) and (5) of the space group P4₂/mnm.

import { SymOp } from 'symcrys';

const four = SymOp.parse('-y+1/2,x+1/2,z+1/2', { affine: true });
const two = SymOp.parse('-x+1/2,y+1/2,-z+1/2', { affine: true });
console.log(`(3) ${four}`);
console.log(`(5) ${two}`);
console.log(`(3)(5): ${four.compose(two)}`);
console.log(`(5)(3): ${two.compose(four)}`);
console.log(`(3)(3): ${four.compose(four)}`);
const inverse = four.inverse();
console.log(`the inverse of (3): ${inverse}`);
console.log(`(3) and its inverse: ${four.compose(inverse)}`);

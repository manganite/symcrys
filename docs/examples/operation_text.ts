// The text of an operation: read as print writes it, with overbars and spaces, or with its terms
// in another order, and written in one form; a translation is refused in a point operation.

import { SymcrysError, SymOp } from 'symcrys';

for (const text of ['x̄+1/2, ȳ, z+1/2', '1/2-x,-y,1/2+z']) {
  const screw = SymOp.parse(text, { affine: true });
  console.log(`${text} is ${screw}`);
}
const three = SymOp.parse('z, x̄, ȳ');
console.log(`z, x̄, ȳ is ${three}`);
const reflection = SymOp.parse('y,x');
console.log(`in the plane: ${reflection}`);
try {
  SymOp.parse('-x,-y,z+1/2');
  throw new Error('a point operation has no translation');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'Parse') {
    console.log(`${error.data.input}: no point operation`);
  } else {
    throw error;
  }
}

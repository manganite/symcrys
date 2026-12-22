// One call and its kinds of errors: the texts of operations are read, and the program reacts to
// the kind of each error and to its fields, not to its text.

import { SymcrysError, SymOp } from 'symcrys';

for (const text of ['x+1/2,-y', 'x,w', 'x,x', 'x+1/99999999999999999999,-y']) {
  try {
    console.log(`${text}: the operation ${SymOp.parse(text, { affine: true })}`);
  } catch (error) {
    if (!(error instanceof SymcrysError)) throw error;
    switch (error.kind) {
      case 'Parse':
        console.log(`${error.data.input}: no operation`);
        break;
      case 'NotUnimodular':
        console.log(`${text}: the determinant is ${error.data.determinant}`);
        break;
      case 'Overflow':
        console.log(`${text}: a number does not fit`);
        break;
      default:
        throw error;
    }
  }
}

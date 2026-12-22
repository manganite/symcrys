// A symmetry operation read from its text, its linear part W and its translation part w, and the
// same operation made from the two.

import { SymOp } from 'symcrys';

// The screw rotation 3₁ about c, with hexagonal axes.
const screw = SymOp.parse('-y,x-y,z+1/3', { affine: true });
console.log(`${screw}`);
for (const row of screw.linearPart()) {
  console.log(`  W: ${row.join(' ')}`);
}
console.log(`  w: ${screw.translationPart().join(' ')}`);
const made = new SymOp(screw.linearPart(), screw.translationPart());
if (!made.equals(screw)) throw new Error('W and w make the operation');
console.log(`made from W and w: ${made}`);
console.log(`the identity: ${SymOp.identity(3, { affine: true })}`);

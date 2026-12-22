// What operations with a translation part are: the kind, the Seitz symbol of the linear part, the
// location of the symmetry element, and the screw or glide vector or the inversion point. The
// operations are seven of the space group P4₂/mnm and a translation.

import { AffineOperationKind, SymOp } from 'symcrys';

for (const text of [
  '-x,-y,z',
  '-y+1/2,x+1/2,z+1/2',
  '-x+1/2,y+1/2,-z+1/2',
  '-x,-y,-z',
  'y+1/2,-x+1/2,-z+1/2',
  'x+1/2,-y+1/2,z+1/2',
  'y,x,z',
  'x+1,y,z',
]) {
  const op = SymOp.parse(text, { affine: true });
  const d = op.describe();
  console.log(`${op}: ${AffineOperationKind.format(d.kind)}, linear part ${d.linear}`);
  if (d.location !== undefined) {
    console.log(`  at ${d.location}`);
  }
  if (d.intrinsicTranslation !== undefined) {
    console.log(`  screw or glide vector ${d.intrinsicTranslation.join(',')}`);
  }
  if (d.inversionPoint !== undefined) {
    console.log(`  inversion point ${d.inversionPoint.join(',')}`);
  }
  if (d.translation !== undefined) {
    console.log(`  translation vector ${d.translation.join(',')}`);
  }
}

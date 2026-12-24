// The symmetry element of the plane group cm to which an operation of it belongs: of the elements
// through a point of the operation's location the one with the same normal.

import { AffineOperationKind, PlaneGroup, SymmetryElementKind, SymOp } from 'symcrys';

const cm = PlaneGroup.of('cm').standardSetting();
for (const text of ['-x,y+1', '-x+1/2,y+1/2', '-x+1/2,y+3/2']) {
  const op = SymOp.parse(text, { affine: true });
  const d = op.describe();
  console.log(`${op}: by itself a ${AffineOperationKind.format(d.kind)}`);
  if (d.intrinsicTranslation !== undefined) {
    console.log(`  with the vector ${d.intrinsicTranslation.join(',')}`);
  }
  if (d.location !== undefined) {
    const point = d.location.constant;
    for (const e of cm.symmetryElementsIn(point, point)) {
      // The normals as text: a rotation point has none.
      if (String(e.axis) === String(d.linear.axis)) {
        console.log(`  belongs to the ${SymmetryElementKind.format(e.kind)} at ${e.location}`);
      }
    }
  }
}

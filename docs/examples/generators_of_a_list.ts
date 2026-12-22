// Two space groups closed from the generators that ITA 2006 selects: P4₂/mnm (p. 469) and, with
// its centring translation, Ia-3d (p. 717).

import { AffineGroup, SymOp } from 'symcrys';

/** The group that the operations of the triplets generate. */
function closed(triplets: string[]): AffineGroup {
  return new AffineGroup(triplets.map((triplet) => SymOp.parse(triplet, { affine: true })));
}

const p42mnm = closed(['-x,-y,z', '-y+1/2,x+1/2,z+1/2', '-x+1/2,y+1/2,-z+1/2', '-x,-y,-z']);
let elements = p42mnm.reducedOperations();
console.log(`P4₂/mnm: ${p42mnm.operations().length} generators, ${elements.length} operations`);
for (const op of elements) {
  console.log(`  ${op}`);
}
const ia3d = closed([
  'x+1/2,y+1/2,z+1/2',
  '-x+1/2,-y,z+1/2',
  '-x,y+1/2,-z+1/2',
  'z,x,y',
  'y+3/4,x+1/4,-z+1/4',
  '-x,-y,-z',
]);
elements = ia3d.reducedOperations();
console.log(`Ia-3d: ${ia3d.operations().length} generators, ${elements.length} operations`);
const map = ia3d.pointGroupMap();
console.log(`  point group ${ia3d.pointGroup().key()}, ${map.operations().length} operations`);
const inversion = SymOp.parse('-x,-y,-z');
const k = map.operations().findIndex((op) => op.equals(inversion));
const coset = map.coset(k).map((g) => elements[g].toString());
console.log(`  ${inversion} <- ${coset.join('; ')}`);

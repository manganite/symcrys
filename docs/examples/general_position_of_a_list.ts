// The general position of P4₂/mnm typed in from the printed tables, as a group: whether the list is
// complete, and its point group; and the same list with one coordinate of (3) mistyped.

import { AffineGroup, SymOp } from 'symcrys';

const generalPosition = `
    x,y,z                  -x,-y,z                -y+1/2,x+1/2,z+1/2    y+1/2,-x+1/2,z+1/2
    -x+1/2,y+1/2,-z+1/2    x+1/2,-y+1/2,-z+1/2    y,x,-z                -y,-x,-z
    -x,-y,-z               x,y,-z                 y+1/2,-x+1/2,-z+1/2   -y+1/2,x+1/2,-z+1/2
    x+1/2,-y+1/2,z+1/2     -x+1/2,y+1/2,z+1/2     -y,-x,z               y,x,z
`;
const mistyped = generalPosition.replace('-y+1/2,x+1/2,z+1/2', '-y+1/2,x,z+1/2');
for (const [name, text] of [
  ['as printed', generalPosition],
  ['mistyped', mistyped],
]) {
  const triplets = text.trim().split(/\s+/);
  const operations = triplets.map((triplet) => SymOp.parse(triplet, { affine: true }));
  const group = new AffineGroup(operations);
  const complete = group.isComplete() ? 'complete' : 'not complete';
  console.log(`${name}: ${group.operations().length} operations, ${complete}`);
  console.log(`  ${group.reducedOperations().length} operations modulo the lattice`);
  const pointGroup = group.pointGroup();
  console.log(`  point group ${pointGroup.key()}, setting ${pointGroup.setting()}`);
}

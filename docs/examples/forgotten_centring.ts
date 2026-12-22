// The general position of c2mm (ITA 2016 p. 184) typed in as it is printed, without its centring
// translation, and with it: both lists make a group, but the first one is p2mm.

import { AffineGroup, SymOp } from 'symcrys';

const printed = ['x,y', '-x,-y', '-x,y', 'x,-y'];
for (const { name, triplets } of [
  { name: 'without', triplets: printed },
  { name: 'with', triplets: [...printed, 'x+1/2,y+1/2'] },
]) {
  const group = new AffineGroup(
    triplets.map((triplet) => SymOp.parse(triplet, { affine: true })),
  );
  const complete = group.isComplete() ? 'complete' : 'not complete';
  console.log(`${name} the centring translation: ${triplets.length} operations, ${complete}`);
  console.log(`  ${group.reducedOperations().length} operations of ${group.spaceGroup().key()}`);
}

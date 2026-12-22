// The point group of a group with translations as the map (W, w) ↦ W: the linear part of each
// operation, and the operations of the group that each operation of the point group comes from.

import { PlaneGroup } from 'symcrys';

const p4gm = PlaneGroup.of('p4gm').standardSetting();
let map = p4gm.pointGroupMap();
console.log(`${p4gm} onto ${p4gm.pointGroup()}:`);
const correspondence = map.correspondence();
p4gm.operations().forEach((op, g) => {
  console.log(`  ${op} -> ${map.operations()[correspondence[g]]}`);
});
const c2mm = PlaneGroup.of('c2mm').standardSetting();
map = c2mm.pointGroupMap();
console.log(`${c2mm} onto ${c2mm.pointGroup()}:`);
map.operations().forEach((w, k) => {
  const coset = map.coset(k).map((g) => c2mm.operations()[g].toString());
  console.log(`  ${w} <- ${coset.join('; ')}`);
});

// A lattice direction of a group with translations, a question of its point group: the
// operations of the point group that keep the direction, the operations of the group they come
// from, and the orbit of the direction.

import { PlaneGroup, Uvw } from 'symcrys';

const p4gm = PlaneGroup.of('p4gm').standardSetting();
const map = p4gm.pointGroupMap();
const site = map.siteSymmetry(new Uvw(1, 1));
for (const k of site.operations) {
  const coset = map.coset(k).map((g) => p4gm.operations()[g].toString());
  console.log(`[11] kept by ${map.operations()[k]} <- ${coset.join('; ')}`);
}
const orbit = map.orbit(new Uvw(1, 1)).map((entry) => entry.image.toString());
console.log(`orbit of [11]: ${orbit.join(' ')}`);

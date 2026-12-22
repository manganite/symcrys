// The distance of an exact point to every Wyckoff position of a plane group, per coordinate, with
// the point of each position nearest to it.

import { PlaneGroup, Rational } from 'symcrys';

const p4gm = PlaneGroup.of('p4gm').standardSetting();
for (const distance of p4gm.wyckoffDistances([new Rational(1, 10), new Rational(1, 3)])) {
  const nearest = distance.point.join(',');
  console.log(`${distance.position.letter()}: ${distance.distance} at ${nearest}`);
}

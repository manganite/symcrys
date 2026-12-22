// The Wyckoff position of a point given in fractions, which decide it exactly, and in
// floating-point numbers, which are compared within a tolerance: under the plane group p3, whose
// position b is the point 1/3,2/3.

import { PlaneGroup, Rational } from 'symcrys';

const p3 = PlaneGroup.of('p3').standardSetting();
for (const exact of [
  [new Rational(1, 3), new Rational(2, 3)],
  [new Rational(333, 1000), new Rational(667, 1000)],
]) {
  const position = p3.wyckoffPosition(exact);
  console.log(`${exact.join(',')}: position ${position.letter()}`);
}
for (const floating of [
  [0.333333, 0.666667],
  [0.333, 0.667],
]) {
  const position = p3.wyckoffPosition(floating);
  const { site } = p3.siteSymmetry(floating);
  const point = floating.map((x) => x.toFixed(6)).join(',');
  console.log(`${point}: position ${position.letter()}`);
  console.log(`  taken as ${site.map((x) => x.toFixed(10)).join(',')}`);
}

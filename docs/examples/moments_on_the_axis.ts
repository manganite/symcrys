// The magnetic moment along c at the origin and at the points 0,0,z and 0,0,-z of the threefold
// axis, in the magnetic groups of the class -3m: its coefficient of the parameter w.

import { CrystalClass, MagneticPointGroup, Rational } from 'symcrys';

const crystalClass = CrystalClass.of('-3m');
const origin = [Rational.ZERO, Rational.ZERO, Rational.ZERO];
const onTheAxis = [Rational.ZERO, Rational.ZERO, new Rational(1, 3)];
for (const group of MagneticPointGroup.ALL) {
  if (group.crystalClass() !== crystalClass) continue;
  console.log(`${group}`);
  const setting = group.standardSetting();
  for (const point of [origin, onTheAxis]) {
    const position = setting.wyckoffPosition(point);
    const symbol = position.siteSymmetrySymbol();
    const moments = position.moments();
    position.coordinates().forEach((coordinates, k) => {
      console.log(`  ${coordinates}: site symmetry ${symbol}, moment ${moments[k][2][2]} w`);
    });
  }
}

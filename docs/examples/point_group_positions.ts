// The Wyckoff positions of 321, positions of points, and the position, site symmetry and orbit of
// one point.

import { CrystalClass, Rational } from 'symcrys';

const setting = CrystalClass.of('32').standardSetting();
for (const position of setting.wyckoffPositions()) {
  console.log(
    `${position.multiplicity()}${position.letter()} ${position.siteSymmetrySymbol()}: ` +
      `${position.coordinates().join(' ')}`,
  );
}
const point = [new Rational(1, 2), Rational.ZERO, Rational.ZERO];
const position = setting.wyckoffPosition(point);
const site = setting.siteSymmetry(point);
console.log(`${point.join(' ')}: position ${position.letter()}, fixed by ${site.group.join(' ')}`);
const orbit = setting.orbit(point).map((e) => e.image.join(' '));
console.log(`  orbit ${orbit.join(', ')}`);

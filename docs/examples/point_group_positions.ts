// The Wyckoff positions of 321, positions of points, the position, site symmetry and orbit of one
// point, and the position of a direction in Cartesian coordinates.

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
// A direction in the Cartesian frame, 0.1° from the threefold axis along z.
const angle = (0.1 * Math.PI) / 180;
const direction = [Math.sin(angle), 0, Math.cos(angle)];
for (const tolerance of [1e-5, 1e-2]) {
  const position = setting.cartesianWyckoffPosition(direction, { tolerance });
  console.log(
    `0.1° from z, within ${tolerance.toFixed(5)}: position ${position.letter()}, ` +
      `${position.siteSymmetrySymbol()}`,
  );
}

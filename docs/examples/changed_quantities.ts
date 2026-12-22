// Points, a direction, a face and a metric tensor in a new coordinate system: from the cubic cell
// of germanium telluride at high temperature to the hexagonal axes of its ferroelectric phase.

import { CoordinateChange, Hkl, Rational, Uvw } from 'symcrys';

const change = CoordinateChange.parse('1/2(-a+b),1/2(-b+c),a+b+c;-1/4,-1/4,-1/4');
const ge = [Rational.ZERO, Rational.ZERO, Rational.ZERO];
console.log(`Ge at 0,0,0: ${change.point(ge).join(',')}`);
const half = new Rational(1, 2);
console.log(`Te at 1/2,1/2,1/2: ${change.point([half, half, half]).join(',')}`);
const direction = new Uvw(1, 1, 1);
console.log(`direction ${direction}: ${change.direction(direction).join(',')}`);
const face = new Hkl(1, 1, 1);
console.log(`face ${face}: ${change.face(face).join(',')}`);
// The metric tensor in units of the square of the cubic edge, to two decimals.
const cubic = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
console.log('metric tensor:');
for (const row of change.metric(cubic)) {
  console.log(`  ${row.map((x) => x.toFixed(2)).join(' ')}`);
}

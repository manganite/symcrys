// The Wyckoff positions of a plane group and of a frieze group, the general position first: the
// multiplicity, the letter, the oriented site-symmetry symbol and the coordinates of each; and the
// points of a position for x = 1/8.

import { FriezeGroup, PlaneGroup, Rational, WyckoffPosition } from 'symcrys';

/** Each position: its multiplicity and letter, its site-symmetry symbol and its coordinates. */
function show(positions: readonly WyckoffPosition[]): void {
  for (const position of positions) {
    const coordinates = position.coordinates().join('; ');
    console.log(
      `  ${position.multiplicity()}${position.letter()} ` +
        `${position.siteSymmetrySymbol()} ${coordinates}`,
    );
  }
}

const p4gm = PlaneGroup.of('p4gm').standardSetting();
console.log(`${p4gm}:`);
show(p4gm.wyckoffPositions());
const c = p4gm.wyckoffPositions()[1];
for (const coordinates of c.coordinates()) {
  const point = coordinates.substitute([new Rational(1, 8), Rational.ZERO]);
  console.log(`  ${coordinates} at x = 1/8: ${point.join(',')}`);
}
const p2mg = FriezeGroup.of('p2mg').standardSetting();
console.log(`frieze group ${p2mg}:`);
show(p2mg.wyckoffPositions());

// The Wyckoff positions of a plane group and of a frieze group, the general position first: the
// multiplicity, the letter, the oriented site-symmetry symbol and the coordinates of each.

import { FriezeGroup, PlaneGroup, WyckoffPosition } from 'symcrys';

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
const p2mg = FriezeGroup.of('p2mg').standardSetting();
console.log(`frieze group ${p2mg}:`);
show(p2mg.wyckoffPositions());

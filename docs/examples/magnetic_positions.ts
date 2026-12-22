// The Wyckoff positions of -3'm' with the magnetic moments allowed at them: at each coordinate
// the directions of the parameters u, v and w of the moment, written as lattice directions.

import { MagneticPointGroup, Uvw } from 'symcrys';

/** The columns of the matrix of a moment that are not zero, the directions of its parameters. */
function directions(moment: readonly (readonly number[])[]): string {
  const columns = [0, 1, 2].map((j) => moment.map((row) => row[j]));
  const allowed = columns.filter((column) => column.some((x) => x !== 0));
  return allowed.map((column) => new Uvw(...column)).join(' ') || 'no moment';
}

const setting = MagneticPointGroup.of("-3'm'").standardSetting();
for (const position of setting.wyckoffPositions()) {
  console.log(`${position.multiplicity()}${position.letter()} ${position.siteSymmetrySymbol()}`);
  const moments = position.moments();
  position.coordinates().forEach((coordinates, k) => {
    console.log(`  ${coordinates}: ${directions(moments[k])}`);
  });
}

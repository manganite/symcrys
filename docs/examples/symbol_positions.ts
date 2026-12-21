// The positions of the symbol of a setting along its symmetry directions, with the highest
// rotation about each direction (`-` where none): the twofold axes of 321 and of 312.

import { CrystalClass } from 'symcrys';

for (const setting of CrystalClass.of('32').settings().slice(0, 2)) {
  console.log(`${setting}:`);
  for (const position of setting.symbolPositions()) {
    const directions = position.directions
      .map((d) => `${d.direction()} rotation ${d.rotation() ?? '-'}`)
      .join(', ');
    console.log(`  ${position.position}: ${position.symbol ?? '-'}; ${directions}`);
  }
}

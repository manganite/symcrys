// The positions of the full symbol of a setting along its symmetry directions, with the highest
// rotation about each direction: the twofold axes of 321 and of 312.

import { CrystalClass } from 'symcrys';

for (const setting of CrystalClass.of('32').settings().slice(0, 2)) {
  console.log(`${setting}:`);
  for (const position of setting.symbolPositions()) {
    const directions = position.directions
      .map((d) => `${d.direction()} rotation ${d.rotation() ?? 1}`)
      .join(', ');
    console.log(`  ${position.position}: ${position.symbol ?? '-'}; ${directions}`);
  }
}

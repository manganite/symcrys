// The settings 321 and 312 of the class 32: one crystal system and one coordinate system, with the
// twofold axes along the second or along the third set of its symmetry directions.

import { AxialSystem, CrystalClass, CrystalSystem } from 'symcrys';

const d3 = CrystalClass.of('32');
for (const setting of d3.settings().slice(0, 2)) {
  const axes = setting.axes();
  if (axes === undefined) throw new Error('a setting of 32 has axes');
  const system = CrystalSystem.format(d3.crystalSystem());
  console.log(`${setting}: ${system}, ${AxialSystem.format(axes)}`);
  for (const position of setting.symbolPositions()) {
    const twofold = position.directions
      .filter((d) => d.rotation() === 2)
      .map((d) => String(d.direction()));
    if (twofold.length > 0) {
      console.log(`  twofold axes along ${twofold.join(', ')}: position ${position.position}`);
    }
  }
}

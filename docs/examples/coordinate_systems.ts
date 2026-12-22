// The class -3m on hexagonal and on rhombohedral axes: the restrictions on the parameters of the
// cell of each setting and the symmetry directions along which its symbol reads.

import { AxialSystem, CellAngle, CellParameter, CrystalClass } from 'symcrys';

for (const number of [1, 3]) {
  const setting = CrystalClass.of('-3m').setting(number);
  const restrictions = setting.cellRestrictions();
  const axes = setting.axes();
  if (axes === undefined) throw new Error('a setting of -3m has axes');
  console.log(`${setting.fullSymbol()}, ${AxialSystem.format(axes)}:`);
  console.log(`  parameters ${restrictions.parameters.map(CellParameter.format).join(', ')}`);
  for (const equal of restrictions.equalParameters) {
    console.log(`  ${equal.map(CellParameter.format).join(' = ')}`);
  }
  for (const [angle, degrees] of restrictions.fixedAngles) {
    console.log(`  ${CellAngle.format(angle)} = ${degrees.toFixed(1)}°`);
  }
  for (const position of setting.symbolPositions()) {
    const directions = position.directions.map((d) => String(d.direction())).join(', ');
    const entry = position.symbol;
    if (entry === undefined) throw new Error('each position of -3m has an entry');
    console.log(`  position ${position.position}, ${entry}: ${directions}`);
  }
}

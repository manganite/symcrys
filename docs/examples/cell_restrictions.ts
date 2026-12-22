// The restrictions on the parameters of the cell in each setting of the holohedries, of space and
// of the plane: the parameters to be determined, the equal ones, the fixed angles and the angles
// taken non-acute.

import {
  CellAngle,
  CellParameter,
  type CellRestrictions,
  LatticeSystem,
  PlaneLatticeSystem,
} from 'symcrys';

/** The restrictions in one line. */
function described(restrictions: CellRestrictions): string {
  return [
    restrictions.parameters.map(CellParameter.format).join(', '),
    ...restrictions.equalParameters.map((equal) => equal.map(CellParameter.format).join(' = ')),
    ...restrictions.fixedAngles.map(
      ([angle, degrees]) => `${CellAngle.format(angle)} = ${degrees.toFixed(1)}°`,
    ),
    ...restrictions.nonAcuteAngles.map((angle) => `${CellAngle.format(angle)} ≥ 90.0°`),
  ].join('; ');
}

for (const system of LatticeSystem.ALL) {
  const holohedry = LatticeSystem.holohedry(system);
  console.log(`${LatticeSystem.format(system)}, holohedry ${holohedry}:`);
  for (const setting of holohedry.settings()) {
    console.log(`  ${setting}: ${described(setting.cellRestrictions())}`);
  }
}
for (const plane of PlaneLatticeSystem.ALL) {
  const holohedry = PlaneLatticeSystem.holohedry(plane);
  console.log(`plane, ${PlaneLatticeSystem.format(plane)}, holohedry ${holohedry}:`);
  for (const setting of holohedry.settings()) {
    console.log(`  ${setting}: ${described(setting.cellRestrictions())}`);
  }
}

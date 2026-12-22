// The restrictions on the parameters of the cell in each setting of the holohedries, of space and
// of the plane, by the crystal system and the axes of the setting: the parameters to be
// determined, the equal ones, the fixed angles and the angles taken non-acute.

import {
  AxialSystem,
  CellAngle,
  CellParameter,
  type CellRestrictions,
  CrystalSystem,
  LatticeSystem,
  PlaneCrystalSystem,
  PlaneLatticeSystem,
  UniqueAxis,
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
  for (const setting of holohedry.settings()) {
    const axes = setting.axes();
    const unique = setting.uniqueAxis();
    const frame =
      axes !== undefined
        ? `, ${AxialSystem.format(axes)}`
        : unique !== undefined
          ? `, unique axis ${UniqueAxis.format(unique)}`
          : '';
    const restrictions = described(setting.cellRestrictions());
    const crystalSystem = CrystalSystem.format(holohedry.crystalSystem());
    console.log(`${setting} (${crystalSystem}${frame}): ${restrictions}`);
  }
}
for (const plane of PlaneLatticeSystem.ALL) {
  const holohedry = PlaneLatticeSystem.holohedry(plane);
  for (const setting of holohedry.settings()) {
    const restrictions = described(setting.cellRestrictions());
    const crystalSystem = PlaneCrystalSystem.format(holohedry.crystalSystem());
    console.log(`plane, ${setting} (${crystalSystem}): ${restrictions}`);
  }
}

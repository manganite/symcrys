// The symmetry elements of -3m1, the Laue class of 32: each with its kind, its n, its axis (of a
// mirror its normal), its location through the origin, and the inversion point of the
// rotoinversion axis.

import { CrystalClass, SymmetryElementKind } from 'symcrys';

const setting = CrystalClass.of('-3m').standardSetting();
console.log(`${setting}:`);
for (const element of setting.symmetryElements()) {
  const axis = element.axis === undefined ? '-' : String(element.axis);
  const point = element.inversionPoint;
  const at = point === undefined ? '' : `, inversion point ${point.join(' ')}`;
  console.log(
    `  ${SymmetryElementKind.format(element.kind)} ${element.n}, axis ${axis}, ` +
      `at ${element.location}${at}`,
  );
}

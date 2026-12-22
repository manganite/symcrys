// The Cartesian frame of a setting: the basis of its lattice in the frame, its generators as
// Cartesian matrices, and the orbit of a Cartesian direction.

import { CrystalClass } from 'symcrys';

/** Prints the rows of a matrix, each entry to three decimals. */
function printRows(matrix: readonly (readonly number[])[]): void {
  for (const row of matrix) {
    console.log(`  ${row.map((x) => x.toFixed(3)).join(' ')}`);
  }
}

const setting = CrystalClass.of('32').standardSetting();
console.log(`${setting}: a, b, c as columns`);
printRows(setting.latticeBasis().basis());
const generators = setting.generators();
for (const [i, cartesian] of setting.cartesianGenerators().entries()) {
  console.log(`generator ${generators[i]}`);
  printRows(cartesian.matrix());
}
const count = setting.cartesianOperations().length;
console.log(`${count} Cartesian operations`);
const orbit = setting.cartesianGroup().orbit([1, 0, 0]);
console.log(`${orbit.length} directions equivalent to the x axis`);

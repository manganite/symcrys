// The operations of a setting of a point group in their order, and its generators, each written
// as the coordinate triplet of the general position: the class 32 of quartz in its setting 321.

import { CrystalClass } from 'symcrys';

const setting = CrystalClass.of('32').standardSetting();
console.log(`${setting}:`);
for (const [k, op] of setting.operations().entries()) {
  console.log(`  (${k + 1}) ${op}`);
}
console.log(`generators: ${setting.generators().join(' ')}`);

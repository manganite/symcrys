// A Cartesian direction near the fourfold axis of 4/mmm and nearer to a mirror plane: the wider
// the tolerance, the more special the element it is taken to lie on.

import { CrystalClass, EPSILON } from 'symcrys';

const group = CrystalClass.of('4/mmm').standardSetting().cartesianGroup();
const direction = [0.02, 0.005, 1];
for (const [name, tolerance] of [
  ['default', EPSILON],
  ['0.01', 0.01],
  ['0.03', 0.03],
] as const) {
  const site = group.siteSymmetry(direction, { tolerance });
  console.log(
    `tolerance ${name}: kept by ${site.operations.length} of the operations, ` +
      `${site.multiplicity} equivalent directions`,
  );
}

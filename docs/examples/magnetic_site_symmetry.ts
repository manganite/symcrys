// The site symmetry of directions under -3'm' and under the grey group -3m1': the number of
// operations that keep each direction, with and without time reversal, and the group they form.

import { MagneticPointGroup, Uvw } from 'symcrys';

for (const symbol of ["-3'm'", "-3m1'"]) {
  const group = MagneticPointGroup.of(symbol);
  console.log(`${group}`);
  const setting = group.standardSetting();
  for (const direction of ['[001]', '[100]', '[120]']) {
    const site = setting.siteSymmetry(Uvw.parse(direction, 3));
    const reversing = site.group.filter((op) => op.hasTimeReversal()).length;
    console.log(
      `  ${direction}: site symmetry ${site.pointGroup().key()}, ` +
        `multiplicity ${site.multiplicity}; ` +
        `${site.group.length} operations, ${reversing} with time reversal`,
    );
  }
}

// The change of coordinates from the standard setting to a setting: its basis vectors in the
// basis of the standard setting, its origin, and the operations it carries over.

import { CrystalClass } from 'symcrys';

const d3 = CrystalClass.of('32');
for (const setting of d3.settings().slice(1)) {
  const change = setting.changeFromStandard();
  const linear = change.linearPart();
  console.log(`${setting}:`);
  for (const [name, j] of [["a'", 0], ["b'", 1], ["c'", 2]] as const) {
    console.log(`  ${name} = ${linear.map((row) => row[j]).join(' ')}`);
  }
  console.log(`  origin ${change.originShift().join(' ')}`);
  const standard = d3.standardSetting().operations();
  const carried = standard.map((op) => op.transformed(change));
  const found = carried.filter((op) => setting.operations().some((o) => o.equals(op))).length;
  console.log(`  ${found} of ${standard.length} operations of the standard setting carried over`);
}

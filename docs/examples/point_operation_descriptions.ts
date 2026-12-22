// The operations of the crystal class -42m, each with its Seitz symbol, and its kind, the n of the
// symbol, its sense and its axis or normal.

import { CrystalClass, OperationKind, Sense } from 'symcrys';

const setting = CrystalClass.of('-42m').standardSetting();
const operations = setting.operations();
for (const [i, d] of setting.describeOperations().entries()) {
  const parts = [`${OperationKind.format(d.kind)}, n = ${d.n}`];
  if (d.sense !== undefined) parts.push(`${Sense.format(d.sense)} sense`);
  if (d.axis !== undefined) {
    parts.push(`${d.kind === 'Reflection' ? 'normal' : 'axis'} ${d.axis}`);
  }
  console.log(`${operations[i]}: ${d}: ${parts.join(', ')}`);
}

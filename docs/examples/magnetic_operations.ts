// The operations of the magnetic point group -3'm', each by its Seitz symbol and by its text form:
// the image of the point x,y,z and that of the magnetic moment [u,v,w].

import { MagneticPointGroup } from 'symcrys';

const setting = MagneticPointGroup.of("-3'm'").standardSetting();
console.log(`${setting}`);
const operations = setting.operations();
setting.describeOperations().forEach((description, k) => {
  console.log(`  ${description}: ${operations[k]}`);
});
const reversing = operations.filter((op) => op.hasTimeReversal());
console.log(`with time reversal: ${reversing.length}`);

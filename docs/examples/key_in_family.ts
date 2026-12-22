// The family decides how a symbol is read: -1 on the line and in space, 32 as a crystal class and
// as a magnetic point group.

import { CrystalClass, LinePointGroup, MagneticPointGroup } from 'symcrys';

console.log(`-1 as a point group of the line: ${LinePointGroup.of('-1')}`);
console.log(`-1 as a crystal class: ${CrystalClass.of('-1')}`);
for (const text of ['32', "321'", "32'"]) {
  const group = MagneticPointGroup.of(text);
  console.log(
    `${text} as a magnetic point group: ${group.kind}, ` +
      `crystal class ${group.crystalClass()}, order ${group.order()}`,
  );
}

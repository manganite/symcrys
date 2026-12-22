// The operations of a setting in their order, numbered from 1 as in a general position, and the
// numbers of its generators: of the crystal class -42m and of the plane group p4gm.

import { CrystalClass, PlaneGroup } from 'symcrys';

for (const setting of [
  CrystalClass.of('-42m').standardSetting(),
  PlaneGroup.of('p4gm').standardSetting(),
]) {
  console.log(`${setting}`);
  const operations = setting.operations().map((op) => `${op}`);
  for (const [i, text] of operations.entries()) {
    console.log(`  (${i + 1}) ${text}`);
  }
  for (const generator of setting.generators()) {
    console.log(`  generator (${operations.indexOf(`${generator}`) + 1})`);
  }
}

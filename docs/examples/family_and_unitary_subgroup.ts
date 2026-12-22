// The family group and the unitary subgroup of each magnetic group of the class -3m, and the map
// of two operations of the grey group onto its family group.

import { CrystalClass, MagneticPointGroup } from 'symcrys';

const crystalClass = CrystalClass.of('-3m');
for (const group of MagneticPointGroup.ALL) {
  if (group.crystalClass() !== crystalClass) continue;
  const setting = group.standardSetting();
  const subgroup = setting.unitarySubgroup().key();
  console.log(
    `${group}: family group ${setting.familyGroupMap().setting()}, ` +
      `unitary subgroup ${subgroup} of order ${subgroup.order()}`,
  );
}
const grey = MagneticPointGroup.grey(crystalClass).standardSetting();
const map = grey.familyGroupMap();
for (const k of [1, 13]) {
  const image = map.setting().operations()[map.correspondence()[k]];
  console.log(`${grey.operations()[k]} onto ${image}`);
}

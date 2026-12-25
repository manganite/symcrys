// The polar axes and the nonpolar directions of some crystal classes, equivalent sets together.

import { CrystalClass } from 'symcrys';

for (const symbol of ['32', '4mm', '-4', '23', 'm', '4/mmm']) {
  const setting = CrystalClass.of(symbol).standardSetting();
  console.log(String(setting));
  console.log(`  polar axes: ${setting.polarAxes().map(String).join(' ') || '-'}`);
  for (const equivalent of setting.nonpolarDirections()) {
    console.log(`  nonpolar: ${equivalent.map(String).join(' ')}`);
  }
}

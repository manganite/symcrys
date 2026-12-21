// The text of a setting, read back as the same setting: a qualifier only where the full symbol
// alone names another setting.

import { CrystalClass, MagneticPointGroup, Setting } from 'symcrys';

for (const text of ['3 2, rhombohedral axes', '321', '-3 2/m', '−3m, Rhombohedral  Axes']) {
  const setting = Setting.parse(CrystalClass, text);
  console.log(`${text}: setting ${setting.number()} of ${setting.key()}, written ${setting}`);
}

const classes = CrystalClass.ALL.flatMap((c) => c.settings());
if (!classes.every((s) => Setting.parse(CrystalClass, String(s)).equals(s))) {
  throw new Error('a setting of a crystal class is read back as another');
}
console.log(`${classes.length} settings of the crystal classes read back from their texts`);
const magnetic = MagneticPointGroup.ALL.flatMap((g) => g.settings());
if (!magnetic.every((s) => Setting.parse(MagneticPointGroup, String(s)).equals(s))) {
  throw new Error('a setting of a magnetic point group is read back as another');
}
console.log(`${magnetic.length} settings of the magnetic point groups read back from their texts`);

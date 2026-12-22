// The orbits of two faces of 321, each face of an orbit with the operations that map the given
// face onto it: a face of the general position and one of the twofold axes.

import { CrystalClass, Hkil } from 'symcrys';

const setting = CrystalClass.of('32').standardSetting();
for (const text of ['(10-11)', '(11-20)']) {
  const orbit = setting.orbit(Hkil.parse(text).toHkl());
  console.log(`${text}: ${orbit.length} faces`);
  for (const entry of orbit) {
    const operations = entry.operations.map((k) => setting.operations()[k]).join(' ');
    console.log(`  ${entry.image.toHkil()} by ${operations}`);
  }
}

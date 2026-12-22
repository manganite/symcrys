// Polar and nonpolar directions of 321: a direction is polar where its orbit does not hold the
// opposite direction.

import { CrystalClass, Uvw } from 'symcrys';

const setting = CrystalClass.of('32').standardSetting();
for (const direction of [new Uvw(1, 0, 0), new Uvw(0, 0, 1), new Uvw(1, 2, 0), new Uvw(1, 0, 1)]) {
  const orbit = setting.orbit(direction);
  const opposite = new Uvw(...direction.indices.map((x) => -x));
  const polar = orbit.some((e) => e.image.equals(opposite)) ? 'nonpolar' : 'polar';
  console.log(`${direction}: ${polar}; orbit ${orbit.map((e) => e.image).join(' ')}`);
}

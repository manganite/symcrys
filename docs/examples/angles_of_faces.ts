// Angles between faces and between directions of 321, in degrees, in the lattice basis of the
// setting: the hexagonal basis, whose angle between a and b is 120°.

import { CrystalClass, Hkil, Uvw } from 'symcrys';

// Each angle is printed to one decimal, as the page shows it.
const basis = CrystalClass.of('32').standardSetting().latticeBasis();
for (const [first, second] of [['(10-10)', '(01-10)'], ['(10-10)', '(0001)']]) {
  const angle = basis.angleBetweenFaces(Hkil.parse(first).toHkl(), Hkil.parse(second).toHkl());
  console.log(`${first} and ${second}: ${angle.toFixed(1)}`);
}
const [a, b] = [new Uvw(1, 0, 0), new Uvw(0, 1, 0)];
console.log(`${a} and ${b}: ${basis.angleBetweenDirections(a, b).toFixed(1)}`);

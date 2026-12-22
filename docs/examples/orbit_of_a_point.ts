// The orbit of an exact point under a plane group: its images modulo the lattice, each with the
// operations that map the point onto it.

import { PlaneGroup, Rational } from 'symcrys';

const p4gm = PlaneGroup.of('p4gm').standardSetting();
for (const entry of p4gm.orbit([new Rational(1, 4), new Rational(3, 4)])) {
  const operations = entry.operations.map((g) => p4gm.operations()[g].toString());
  console.log(`${entry.image.join(',')} by ${operations.join('; ')}`);
}

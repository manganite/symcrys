// The magnetic point groups of the crystal class -3m: the white, the grey and the three
// black-and-white groups, each with its order, Schoenflies and Shubnikov symbol.

import { CrystalClass, MagneticPointGroup } from 'symcrys';

const kinds = { White: 'white', Grey: 'grey', BlackWhite: 'black-and-white' };
const crystalClass = CrystalClass.of('-3m');
for (const group of MagneticPointGroup.ALL) {
  if (group.crystalClass() !== crystalClass) continue;
  console.log(
    `${group}: ${kinds[group.kind]}, ${group.order()} operations, ` +
      `${group.schoenfliesSymbol()}, ${group.shubnikovSymbol()}`,
  );
}

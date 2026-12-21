// A key of each family of groups, read from its symbol: the order of a point group, the number of
// a group with translations.

import {
  CrystalClass,
  FriezeGroup,
  LineGroup,
  LinePointGroup,
  MagneticPointGroup,
  PlaneGroup,
  PlanePointGroup,
} from 'symcrys';

const linePointGroup = LinePointGroup.of('m');
console.log(`point group of the line ${linePointGroup}: order ${linePointGroup.order()}`);
const lineGroup = LineGroup.of('pm');
console.log(`line group ${lineGroup}: number ${lineGroup.number()}`);
const planePointGroup = PlanePointGroup.of('4mm');
console.log(`plane point group ${planePointGroup}: order ${planePointGroup.order()}`);
const friezeGroup = FriezeGroup.of('p2mg');
console.log(`frieze group ${friezeGroup}: number ${friezeGroup.number()}`);
const planeGroup = PlaneGroup.of('p4mm');
console.log(`plane group ${planeGroup}: number ${planeGroup.number()}`);
const crystalClass = CrystalClass.of('m-3m');
console.log(`crystal class ${crystalClass}: order ${crystalClass.order()}`);
const magnetic = MagneticPointGroup.of("4/m'm'm'");
console.log(`magnetic point group ${magnetic}: order ${magnetic.order()}`);

// The keys of a family in their order, and what the operations of a group decide.

import { CrystalClass } from 'symcrys';

/** The symbols of the classes that have a property, separated by spaces. */
function those(property: (c: CrystalClass) => boolean): string {
  return CrystalClass.ALL.filter(property).join(' ');
}

console.log(`${CrystalClass.ALL.length} crystal classes: ${those(() => true)}`);
console.log(`centrosymmetric: ${those((c) => c.isCentrosymmetric())}`);
console.log(`polar: ${those((c) => c.isPolar())}`);
console.log(`enantiomorphic: ${those((c) => c.isEnantiomorphic())}`);
const c3v = CrystalClass.of('3m');
console.log(`${c3v}: Schoenflies ${c3v.schoenfliesSymbol()}, Laue class ${c3v.laueClass()}`);

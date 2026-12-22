// A group with translations built from its lattice, its centring translations and its selected
// generators: the generators, the number of operations and the point group of their linear parts.

import { AffineOp, FriezeGroup, PlaneBravaisLattice, PlaneGroup } from 'symcrys';

/** The operations, separated by semicolons. */
function listed(operations: readonly AffineOp[]): string {
  return operations.map((op) => op.toString()).join('; ');
}

for (const symbol of ['p4gm', 'c2mm']) {
  const group = PlaneGroup.of(symbol);
  const setting = group.standardSetting();
  const centring = group.centringTranslations().map((t) => t.join(','));
  console.log(`${setting}, lattice ${PlaneBravaisLattice.format(group.bravaisLattice())}:`);
  if (centring.length > 0) {
    console.log(`  centring translations: ${centring.join('; ')}`);
  }
  console.log(`  generators: ${listed(setting.generators())}`);
  console.log(`  ${setting.operations().length} operations modulo the lattice`);
  console.log(`  point group ${setting.pointGroup()}`);
}
const p11g = FriezeGroup.of('p11g').standardSetting();
console.log(`${p11g}:`);
console.log(`  generators: ${listed(p11g.generators())}`);
console.log(`  ${p11g.operations().length} operations modulo the lattice`);
console.log(`  point group ${p11g.pointGroup()}`);

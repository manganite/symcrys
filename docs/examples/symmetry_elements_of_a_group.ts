// The symmetry elements of a plane group, once modulo the lattice: the kind and location of
// each, with the n of a rotation point and the glide vector of a glide line; then the number of
// each kind that meets the unit cell.

import { PlaneGroup, Rational, SymmetryElementKind } from 'symcrys';

const p4gm = PlaneGroup.of('p4gm').standardSetting();
for (const e of p4gm.symmetryElements()) {
  const kind = SymmetryElementKind.format(e.kind);
  let line = e.dimension() === 0
    ? `${kind} ${e.n} at ${e.location}`
    : `${kind} at ${e.location}`;
  const v = e.intrinsicTranslation;
  if (v !== undefined) {
    line += `, glide vector ${v[0]},${v[1]}`;
  }
  console.log(line);
}
const zero = new Rational(0, 1);
const one = new Rational(1, 1);
const cell = p4gm.symmetryElementsIn([zero, zero], [one, one]);
console.log(`meeting the unit cell: ${cell.length}`);
for (const kind of SymmetryElementKind.ALL) {
  const count = cell.filter((e) => e.kind === kind).length;
  if (count > 0) {
    console.log(`  ${SymmetryElementKind.format(kind)}: ${count}`);
  }
}

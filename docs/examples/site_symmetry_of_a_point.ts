// The site symmetry of exact points under a plane group: each operation that fixes the point with
// the lattice translation that makes it fix it, the multiplicity, the point group of the site and
// the Wyckoff position.

import { PlaneGroup, Rational } from 'symcrys';

const p4gm = PlaneGroup.of('p4gm').standardSetting();
for (const x of [
  [new Rational(0, 1), new Rational(0, 1)],
  [new Rational(1, 2), new Rational(0, 1)],
  [new Rational(1, 4), new Rational(3, 4)],
]) {
  const site = p4gm.siteSymmetry(x);
  const position = p4gm.wyckoffPosition(x);
  console.log(
    `${site.site.join(',')}: multiplicity ${site.multiplicity}, ` +
      `point group ${site.pointGroup().key()}, position ${position.letter()}`,
  );
  site.operations.forEach((k, i) => {
    const [t1, t2] = site.translations[i];
    console.log(`  ${p4gm.operations()[k]} with (${t1},${t2}): ${site.group[i]}`);
  });
}

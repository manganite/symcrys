// Points under the space group P4₂/mnm, given by its generators: the site symmetry of points of
// its positions 2a, 4d and 4f (ITA 2006 p. 469), with the multiplicity and the point group, and
// their orbits.

import { AffineGroup, Rational, SymOp } from 'symcrys';

const triplets = ['-x,-y,z', '-y+1/2,x+1/2,z+1/2', '-x+1/2,y+1/2,-z+1/2', '-x,-y,-z'];
const group = new AffineGroup(triplets.map((triplet) => SymOp.parse(triplet, { affine: true })));
const zero = new Rational(0, 1);
for (const x of [
  [zero, zero, zero],
  [zero, new Rational(1, 2), new Rational(1, 4)],
  [new Rational(3, 10), new Rational(3, 10), zero],
]) {
  const site = group.siteSymmetry(x);
  console.log(
    `${site.site.join(',')}: multiplicity ${site.multiplicity}, ` +
      `point group ${site.pointGroup().key()}`,
  );
  console.log(`  fixed by ${site.group.join('; ')}`);
  const images = group.orbit(x).map((entry) => entry.image.join(','));
  console.log(`  orbit ${images.join('; ')}`);
}

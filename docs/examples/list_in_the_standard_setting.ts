// A point and a face of a list without a setting, m-3m in a primitive basis of the lattice F,
// carried to the standard setting: the Wyckoff position of the one, and the faces equivalent to the
// other in cubic axes (ITA 2016 p. 769).

import { AffineGroup, CrystalClass, Hkl, Rational, SymOp } from 'symcrys';

const triplets = ['z,x,y', 'x+y+z,-z,-x', '-x,-y,-z'];
const group = new AffineGroup(triplets.map((triplet) => SymOp.parse(triplet, { affine: true })));
const toStandard = group.pointGroup().changeFromStandard().inverse();
const standard = CrystalClass.of('m-3m').standardSetting();

const x = [new Rational(1, 2), new Rational(0, 1), new Rational(0, 1)];
const y = toStandard.point(x);
const position = standard.wyckoffPosition(y);
console.log(`point 1/2,0,0 is ${y.join(',')}`);
console.log(
  `  position ${position.multiplicity()}${position.letter()} ${position.siteSymmetrySymbol()}`,
);
const { multiplicity } = group.siteSymmetry(x);
console.log(`  multiplicity ${multiplicity} modulo the lattice of the list`);

const map = group.pointGroupMap();
const site = map.siteSymmetry(new Hkl(1, 0, 0));
const faces = map.orbit(new Hkl(1, 0, 0)).map((entry) => toStandard.face(entry.image).join(','));
console.log(`face 1,0,0 is ${faces[0]}`);
console.log(
  `  face symmetry ${site.pointGroup().key()}, ${faces.length} faces: ${faces.join('; ')}`,
);

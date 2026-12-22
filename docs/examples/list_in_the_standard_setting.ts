// A point and a face of a list without a setting, m-3m in a primitive basis of the lattice F,
// carried to the standard setting, which knows the Wyckoff position of the one and the crystal form
// of the other (ITA 2016 p. 769).

import { AffineGroup, CrystalClass, CrystalFormType, Hkl, Rational, SymOp } from 'symcrys';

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

const face = toStandard.face(new Hkl(1, 0, 0)).join(',');
console.log(`face 1,0,0 is ${face}`);
for (const form of standard.crystalForms()) {
  if (form.millerIndices().toString() === face) {
    console.log(`  ${CrystalFormType.format(form.formType())}, ${form.multiplicity()} faces`);
  }
}

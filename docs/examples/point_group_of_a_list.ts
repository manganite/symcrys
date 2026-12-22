// The point group of a list of point operations: those of -4m2, a setting of -42m; and three
// generators of m-3m in a primitive basis of the lattice F, where the group has no setting.

import { AffineGroup, CrystalClass, SymOp } from 'symcrys';

/** The group that the operations of the triplets, separated by spaces, generate. */
function closed(text: string): AffineGroup {
  return new AffineGroup(text.split(' ').map((triplet) => SymOp.parse(triplet, { affine: true })));
}

const group = closed('x,y,z -x,-y,z y,-x,-z -y,x,-z x,-y,z -x,y,z y,x,-z -y,-x,-z');
let found = group.pointGroup();
console.log(`${found.key()}, setting ${found.setting()}`);
console.log(`  change from the standard setting ${found.changeFromStandard()}`);
const standard = CrystalClass.of('-42m').standardSetting().operations();
const operations = group.pointGroupMap().operations();
found.correspondence().forEach((k, i) => {
  console.log(`  ${operations[i]} from ${standard[k]}`);
});

found = closed('z,x,y x+y+z,-z,-x -x,-y,-z').pointGroup();
const setting = found.setting();
const named = setting === undefined ? 'no setting' : `setting ${setting}`;
console.log(`${found.key()}, ${named}`);
const change = found.changeFromStandard();
console.log(`  change from the standard setting ${change}`);
console.log(`  its inverse ${change.inverse()}`);

// The point group of the space group P3₁21 of quartz, given by its operations, and the
// properties that this point group allows.

import { AffineGroup, CrystalClass, SymOp, TensorProperty } from 'symcrys';

const operations = [
  'x,y,z',
  '-y,x-y,z+1/3',
  '-x+y,-x,z+2/3',
  'y,x,-z',
  'x-y,-y,-z+2/3',
  '-x,-x+y,-z+1/3',
].map((text) => SymOp.parse(text, { affine: true }));
const pointGroup = new AffineGroup(operations).pointGroup();
const crystalClass = pointGroup.key();
if (!(crystalClass instanceof CrystalClass)) throw new Error('a group of space has a crystal class');
const setting = pointGroup.setting();
if (setting === undefined) throw new Error('the linear parts are those of a setting of 32');
console.log(`point group ${crystalClass}, setting ${setting}`);
for (const property of crystalClass.allowedProperties()) {
  console.log(`  ${TensorProperty.format(property)}`);
}

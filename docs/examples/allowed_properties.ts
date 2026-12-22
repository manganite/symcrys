// The properties that groups allow: the crystal class of quartz, and its grey and its white group;
// the magnetic groups of the class -3m; and the number of the magnetic point groups that allow
// each time-odd property.

import {
  CrystalClass,
  MagneticPointGroup,
  MagneticTensorProperty,
  TensorProperty,
} from 'symcrys';

const quartz = CrystalClass.of('32');
const ofQuartz = quartz.allowedProperties().map(TensorProperty.format);
console.log(`crystal class ${quartz}: ${ofQuartz.join(', ')}`);
for (const symbol of ["321'", '32', "-3m1'", '-3m', "-3m'", "-3'm'", "-3'm"]) {
  const group = MagneticPointGroup.of(symbol);
  const names = group.allowedProperties().map(MagneticTensorProperty.format);
  console.log(`magnetic point group ${group}: ${names.join(', ') || 'none'}`);
}
for (const property of MagneticTensorProperty.ALL) {
  if (MagneticTensorProperty.spec(property).timeParity() === 'Even') continue;
  const groups = MagneticPointGroup.ALL.filter((group) => group.allowsProperty(property));
  console.log(`${MagneticTensorProperty.format(property)}: ${groups.length} groups`);
}

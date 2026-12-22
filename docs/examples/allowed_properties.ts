// The properties that the crystal class 32 and the magnetic groups of the class -3m allow, and
// the number of the magnetic point groups that allow each time-odd property.

import {
  CrystalClass,
  MagneticPointGroup,
  MagneticTensorProperty,
  TensorProperty,
} from 'symcrys';

const quartz = CrystalClass.of('32');
console.log(`${quartz}: ${quartz.allowedProperties().map(TensorProperty.format).join(', ')}`);
for (const symbol of ["-3m1'", '-3m', "-3m'", "-3'm'", "-3'm"]) {
  const group = MagneticPointGroup.of(symbol);
  const names = group.allowedProperties().map(MagneticTensorProperty.format);
  console.log(`${group}: ${names.join(', ') || 'none'}`);
}
for (const property of MagneticTensorProperty.ALL) {
  if (MagneticTensorProperty.spec(property).timeParity() === 'Even') continue;
  const groups = MagneticPointGroup.ALL.filter((group) => group.allowsProperty(property));
  console.log(`${MagneticTensorProperty.format(property)}: ${groups.length} groups`);
}

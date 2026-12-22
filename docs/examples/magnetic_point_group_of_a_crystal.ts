// The magnetic point group of the magnetic space group P_2bmma' of ITA, given by its operations,
// with the translation that is combined with time reversal and, wrongly, without it; and the
// properties that each of the two groups allows.

import { CartesianGroup, CartesianOp, MagneticTensorProperty, SymOp } from 'symcrys';

const firstSet = [
  'x,y,z [u,v,w]',
  '-x+1/2,-y,z [-u,-v,w]',
  '-x,y,-z [u,-v,w]',
  'x+1/2,-y,-z [-u,v,w]',
  '-x,-y,-z [-u,-v,-w]',
  'x+1/2,y,-z [u,v,-w]',
  'x,-y,z [-u,v,-w]',
  '-x+1/2,y,z [u,-v,-w]',
];
const cases: [string, string[]][] = [
  ['without the anti-translation', firstSet],
  ['with the anti-translation', [...firstSet, 'x,y+1,z [-u,-v,-w]']],
];
for (const [name, texts] of cases) {
  // The point group of the linear parts, each with its time reversal. The axes of the group are
  // orthogonal, so that its integer matrices are Cartesian ones.
  const operations = texts.map((text) => SymOp.parse(text, { affine: true, magnetic: true }));
  const linear = operations.map((op) => new CartesianOp(op.linearPart(), { timeReversal: op.timeReversal() }));
  const group = new CartesianGroup(linear).pointGroup()?.key();
  if (group === undefined) throw new Error('the point group is one of the catalogue');
  const names = group.allowedProperties().map(MagneticTensorProperty.format);
  console.log(`${name}: ${group}, ${names.join(', ') || 'none'}`);
}

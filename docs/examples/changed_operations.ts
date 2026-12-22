// Operations in another coordinate system: two of P12₁/c1 become those of P112₁/a, with c as the
// unique axis, and two of I4₁/amd in origin choice 1 become those in origin choice 2.

import { CoordinateChange, SymOp } from 'symcrys';

const axes = CoordinateChange.parse('c,a,b');
console.log(`P12₁/c1 to P112₁/a, ${axes}:`);
for (const text of ['-x,y+1/2,-z+1/2', 'x,-y+1/2,z+1/2']) {
  const op = SymOp.parse(text, { affine: true });
  console.log(`  ${op} becomes ${op.transformed(axes)}`);
}
const origin = CoordinateChange.parse('a,b,c;0,-1/4,1/8');
console.log(`I4₁/amd, origin choice 1 to 2, ${origin}:`);
for (const text of ['-y,x+1/2,z+1/4', '-x,-y+1/2,-z+1/4']) {
  const op = SymOp.parse(text, { affine: true });
  console.log(`  ${op} becomes ${op.transformed(origin)}`);
}

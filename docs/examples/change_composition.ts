// A change of coordinates composed of three steps, and its inverse: from the cubic cell of
// germanium telluride at high temperature to the hexagonal axes of its ferroelectric phase.

import { CoordinateChange } from 'symcrys';

// The origin shift, given in the cubic axes.
const shift = CoordinateChange.parse('a,b,c;-1/4,-1/4,-1/4');
// The primitive cell of the F-centred cell.
const primitive = CoordinateChange.parse('1/2(b+c),1/2(a+c),1/2(a+b)');
// The triple hexagonal cell R₁ of the primitive rhombohedral cell.
const hexagonal = CoordinateChange.parse('a-b,b-c,a+b+c');
const change = shift.then(primitive).then(hexagonal);
console.log(`cubic to hexagonal: ${change}`);
const inverse = change.inverse();
console.log(`hexagonal to cubic: ${inverse}`);
console.log(`one, then the other: ${change.then(inverse)}`);

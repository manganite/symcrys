// The images of a point, of a direction and of a face under the screw rotation 3₁ about c, with
// hexagonal axes.

import { Hkl, Rational, SymOp, Uvw } from 'symcrys';

const screw = SymOp.parse('-y,x-y,z+1/3', { affine: true });
const image = screw.point([new Rational(1, 2), Rational.ZERO, Rational.ZERO]);
console.log(`point 1/2,0,0 to ${image.join(',')}`);
const direction = new Uvw(1, 0, 0);
console.log(`direction ${direction} to ${screw.direction(direction)}`);
const face = new Hkl(1, 0, 0);
console.log(`face ${face} to ${screw.face(face)}`);

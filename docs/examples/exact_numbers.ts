// Exact numbers: the image of a point of fractions, in lowest terms, and an image whose fraction
// does not fit, which is refused and not rounded.

import { Rational, SymcrysError, SymOp } from 'symcrys';

const glide = SymOp.parse('-x+1/2,y+1/2', { affine: true });
const image = glide.point([new Rational(1, 3), new Rational(2, 14)]);
console.log(`${glide} maps 1/3,2/14 to ${image.join(',')}`);
console.log(`numerator ${image[1].numerator}, denominator ${image[1].denominator}`);
// The denominators 2⁴⁰ and 2⁴⁰ − 1 have no common factor: that of the sum is their product.
const shift = SymOp.parse('x+1/1099511627776', { affine: true });
try {
  shift.point([new Rational(1, 1099511627775)]);
  throw new Error('the denominator of the sum is about 2^80');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'Overflow') {
    console.log('denominators 2^40 and 2^40-1: the sum does not fit');
  } else {
    throw error;
  }
}

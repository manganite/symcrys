// Which floating-point numbers are read as fractions: origin shifts on the line, on both sides of
// the distance 10⁻⁹ and of the denominator 1000, and a third rounded to three decimals.

import { CoordinateChange, SymcrysError } from 'symcrys';

for (const text of ['0.375', '0.333', '0.3', '0.333333333', '0.33333333', '0.001', '0.000999000999']) {
  try {
    const change = CoordinateChange.read([[1]], [Number(text)]);
    console.log(`${text} is ${change.originShift()[0]}`);
  } catch (error) {
    if (error instanceof SymcrysError && error.kind === 'NotWrittenFraction') {
      console.log(`${text} is refused`);
    } else {
      throw error;
    }
  }
}

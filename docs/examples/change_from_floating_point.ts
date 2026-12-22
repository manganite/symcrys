// A change of coordinates read from floating-point numbers, exact once it is read, and a matrix
// whose entries are no fractions of such a change.

import { CoordinateChange, SymcrysError } from 'symcrys';

// The primitive rhombohedral cell of a triple hexagonal cell, to six decimals,
// and an origin shift of 1/3 along c, to nine.
const linear = [
  [0.666667, -0.333333, -0.333333],
  [0.333333, 0.333333, -0.666667],
  [0.333333, 0.333333, 0.333333],
];
console.log(`${CoordinateChange.read(linear, [0, 0, 0.333333333])}`);
// A rotation by 60° in Cartesian coordinates, with sin 60° as an entry.
const rotation = [
  [0.5, -0.866025, 0],
  [0.866025, 0.5, 0],
  [0, 0, 1],
];
try {
  CoordinateChange.read(rotation, [0, 0, 0]);
  throw new Error('sin 60° is no fraction');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'NotRational') {
    console.log(`refused: no fraction of a denominator up to ${error.data.largestDenominator}`);
  } else {
    throw error;
  }
}

// Rotations of other orders than those of the crystals, and what is refused of matrices: a fivefold
// rotation makes a group without a point group of the catalogue, a sevenfold one none; three
// decimals are too few for the default tolerance; and two tolerances that cannot hold.

import { CartesianGroup, CartesianOp, SymcrysError } from 'symcrys';

/** The rotation by 360°/n about z. */
function rotation(n: number): CartesianOp {
  const [c, s] = [Math.cos((2 * Math.PI) / n), Math.sin((2 * Math.PI) / n)];
  return new CartesianOp([[c, -s, 0], [s, c, 0], [0, 0, 1]]);
}

/** The rotation by 120° about z, with the sine written as s. */
function threefold(s: number): CartesianOp {
  return new CartesianOp([[-0.5, -s, 0], [s, -0.5, 0], [0, 0, 1]]);
}

const fivefold = new CartesianGroup([rotation(5)]);
const named =
  fivefold.pointGroup() === undefined ? 'no point group of the catalogue' : 'a point group';
console.log(`360°/5: ${fivefold.exactOperations().length} operations, ${named}`);
try {
  new CartesianGroup([rotation(7)]);
  throw new Error('a sevenfold rotation is refused');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'NotCrystallographicOrder') {
    const { index } = error.data;
    console.log(`360°/7: operation ${index} has none of the orders 1, 2, 3, 4, 5 and 6`);
  } else {
    throw error;
  }
}

try {
  new CartesianGroup([threefold(0.866)]);
  throw new Error('three decimals are too few for the default tolerance');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'NotOrthogonal') {
    console.log(`0.866: not orthogonal by ${error.data.deviation.toFixed(6)}`);
  } else {
    throw error;
  }
}
const within = new CartesianGroup([threefold(0.866)], { tolerance: 0.001 }).pointGroup();
if (within === undefined) {
  throw new Error('the group is crystallographic');
}
console.log(`0.866, tolerance 0.001: point group ${within.key()}`);
try {
  new CartesianGroup([threefold(0.866)], { tolerance: 0.3 });
  throw new Error('the tolerance does not tell two operations apart');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'InvalidTolerance') {
    console.log(`tolerance 0.3: not below ${error.data.bound.toFixed(3)}`);
  } else {
    throw error;
  }
}
try {
  new CartesianGroup([threefold(0.866025)]).siteSymmetry([0, 0, 1], { tolerance: 1e-9 });
  throw new Error('six decimals do not decide a direction within 1e-9');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'ToleranceBelowDeviation') {
    const deviation = error.data.operatorDeviation.toFixed(7);
    console.log(`0.866025, a direction within 1e-9: below ${deviation}`);
  } else {
    throw error;
  }
}

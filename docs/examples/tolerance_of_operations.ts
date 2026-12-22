// A threefold rotation written to three decimals: refused within the default tolerance, a group
// within 10⁻³, whose directions are then compared within no less than the error of its matrices.

import { CartesianGroup, CartesianOp, SymcrysError } from 'symcrys';

const threefold = new CartesianOp([
  [-0.5, -0.866, 0],
  [0.866, -0.5, 0],
  [0, 0, 1],
]);
try {
  new CartesianGroup([threefold]);
  throw new Error('three decimals are too few for the default tolerance');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'NotOrthogonal') {
    console.log(`default tolerance: not orthogonal, by ${error.data.deviation.toFixed(6)}`);
  } else {
    throw error;
  }
}
const group = new CartesianGroup([threefold], { tolerance: 1e-3 });
console.log(`tolerance 0.001: a group of ${group.exactOperations().length} operations`);
const axis = [0, 0, 1];
try {
  group.siteSymmetry(axis);
  throw new Error('the error of the matrix is above the default tolerance');
} catch (error) {
  if (error instanceof SymcrysError && error.kind === 'ToleranceBelowDeviation') {
    const deviation = error.data.operatorDeviation.toFixed(6);
    console.log(`a direction within the default: refused below ${deviation}`);
  } else {
    throw error;
  }
}
const site = group.siteSymmetry(axis, { tolerance: 1e-3 });
console.log(`a direction within 0.001: kept by ${site.operations.length} operations`);

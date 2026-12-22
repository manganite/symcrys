// Results in floating point to 20 decimals, the same numbers in every language: the unit vector
// along a direction of a cell given by its basis vectors, and an entry of its metric tensor.

import { LatticeBasis, Uvw } from 'symcrys';

const basis = new LatticeBasis([
  [4.76, -2.38, 0],
  [0, 4.12, 0],
  [0, 0, 12.99],
]);
for (const component of basis.direction(new Uvw(2, 1, 1))) {
  console.log(component.toFixed(20));
}
console.log(basis.metric()[1][1].toFixed(20));

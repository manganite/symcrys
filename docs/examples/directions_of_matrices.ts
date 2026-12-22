// Cartesian directions under the groups 32 and 3m given by matrices: whether the group is polar or
// enantiomorphic, the site symmetry of the directions x, y and z with their orbits, and a direction
// near z within two tolerances.

import { CartesianGroup, CartesianOp, EPSILON } from 'symcrys';

/** The components of a vector to four decimals, separated by commas, without a negative zero. */
function vector(v: readonly number[]): string {
  return v.map((x) => (Math.round(x * 1e4) / 1e4 + 0).toFixed(4)).join(',');
}

/** The name of a property, with "not" where it does not hold. */
function told(holds: boolean, name: string): string {
  return holds ? name : `not ${name}`;
}

const S = 0.866025;
const threeZ = new CartesianOp([[-0.5, -S, 0], [S, -0.5, 0], [0, 0, 1]]);
const twoX = new CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, -1]]);
const mirrorX = new CartesianOp([[-1, 0, 0], [0, 1, 0], [0, 0, 1]]);
const [x, y, z] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
for (const { operations, directions } of [
  { operations: [threeZ, twoX], directions: [x, z] },
  { operations: [threeZ, mirrorX], directions: [y, z] },
]) {
  const group = new CartesianGroup(operations);
  const found = group.pointGroup();
  if (found === undefined) {
    throw new Error('the group is crystallographic');
  }
  const polar = told(group.isPolar(), 'polar');
  console.log(`${found.key()}: ${polar}, ${told(group.isEnantiomorphic(), 'enantiomorphic')}`);
  for (const direction of directions) {
    const pointGroup = group.siteSymmetry(direction).pointGroup();
    if (pointGroup === undefined) {
      throw new Error('a subgroup of a crystallographic group is one');
    }
    const orbit = group.orbit(direction).map((entry) => vector(entry.image));
    console.log(`  ${orbit[0]}: site symmetry ${pointGroup.key()}, orbit ${orbit.join('; ')}`);
  }
}

const group = new CartesianGroup([threeZ, twoX]);
for (const { name, tolerance } of [
  { name: 'default tolerance', tolerance: EPSILON },
  { name: 'tolerance 0.01', tolerance: 0.01 },
]) {
  const site = group.siteSymmetry([0.001, 0, 1], { tolerance });
  console.log(
    `0.001,0,1, ${name}: ${vector(site.site)}, multiplicity ${site.multiplicity}`,
  );
}

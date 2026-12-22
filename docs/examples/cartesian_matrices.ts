// The point group 32 from two rotation matrices written to six decimals, a threefold and a twofold
// one, in three Cartesian frames: its setting where the frame is that of a setting, its orientation
// against the standard setting, and which operations of that setting the two are.

import { CartesianGroup, CartesianOp, CrystalClass } from 'symcrys';

/** The components of a vector to four decimals, separated by commas, without a negative zero. */
function vector(v: readonly number[]): string {
  return v.map((x) => (Math.round(x * 1e4) / 1e4 + 0).toFixed(4)).join(',');
}

const S = 0.866025;
const threeZ = new CartesianOp([[-0.5, -S, 0], [S, -0.5, 0], [0, 0, 1]]);
const threeX = new CartesianOp([[1, 0, 0], [0, -0.5, -S], [0, S, -0.5]]);
const twoX = new CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, -1]]);
const twoY = new CartesianOp([[-1, 0, 0], [0, 1, 0], [0, 0, -1]]);
const standard = CrystalClass.of('32').standardSetting().operations();
for (const { name, operations } of [
  { name: '3 along z, 2 along x', operations: [threeZ, twoX] },
  { name: '3 along z, 2 along y', operations: [threeZ, twoY] },
  { name: '3 along x, 2 along y', operations: [threeX, twoY] },
]) {
  const group = new CartesianGroup(operations);
  console.log(`${name}: ${group.exactOperations().length} operations`);
  const found = group.pointGroup();
  if (found === undefined) {
    throw new Error('the group is crystallographic');
  }
  const setting = found.setting();
  const named = setting === undefined ? 'no setting' : `setting ${setting}`;
  console.log(`  point group ${found.key()}, ${named}`);
  const turned = found.orientation();
  const a = vector(turned.map((row) => row[0]));
  const c = vector(turned.map((row) => row[2]));
  console.log(`  a along ${a}, c along ${c}`);
  const given = found.correspondence().map((k) => standard[k].toString());
  console.log(`  given ${given.join(' and ')} of the standard setting`);
}

const group = new CartesianGroup([threeZ]);
const entry = group.exactOperations()[1].matrix()[1][0];
console.log(`${S} made exact: ${entry.toFixed(9)}`);
const moved = group.operatorDeviation().toFixed(7);
console.log(`a unit vector is moved by up to ${moved} from where it should be`);

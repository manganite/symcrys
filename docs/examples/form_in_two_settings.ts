// The independent components of the gyration tensor under the class 2 in its settings with
// unique axis b and c, and under a group of Cartesian operations with its twofold axis along z.

import {
  CartesianGroup,
  CartesianOp,
  CrystalClass,
  type TensorForm,
  TensorProperty,
} from 'symcrys';

/** The independent components by the letters of their indices. */
function components(form: TensorForm): string {
  return form.parameters().map((p) => p.map((index) => 'xyz'[index]).join('')).join(' ');
}

const spec = TensorProperty.spec('Gyrotropic');
for (const number of [1, 2]) {
  const setting = CrystalClass.of('2').setting(number);
  console.log(`${setting}: ${components(setting.tensorForm(spec))}`);
}
const identity = new CartesianOp([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
const twofold = new CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]);
const group = new CartesianGroup([identity, twofold]);
console.log(`Cartesian group: ${components(group.tensorForm(spec))}`);

// The piezoelectric tensor of right-handed quartz from its two independent coefficients in pC/N,
// d11 = 2.27 and d14 = -0.67: every component by the form of 321, and the matrix in Voigt's
// notation.

import { CrystalClass, Tensor, TensorProperty } from 'symcrys';

const spec = TensorProperty.spec('Piezoelectric');
const form = CrystalClass.of('32').standardSetting().tensorForm(spec);
// The independent components of the form: d_xxx = d11 and d_xyz = d14 / 2.
const values = [2.27, -0.67 / 2];
const [first, second] = form.basis();
const tensor = new Tensor(
  spec,
  first.map((x, c) => values[0] * x + values[1] * second[c]),
);
const voigt = tensor.toVoigt(['Two']);
for (const row of voigt) {
  if (typeof row === 'number') throw new Error('a tensor of rank 3 is a 3 x 6 matrix');
  console.log(row.map((x) => x.toFixed(2).padStart(5)).join(' '));
}
const read = Tensor.readVoigt(spec, voigt, ['Two']);
if (!read.equals(tensor)) throw new Error('the matrix is read back as another tensor');
console.log('read back: the same tensor');

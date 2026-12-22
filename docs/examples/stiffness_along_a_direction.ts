// The elastic stiffness of silicon along `[100]`, `[110]` and `[111]`, in 10^11 N/m^2: the
// component 11 of its tensor in a frame with x along each direction.

import { OrthogonalMatrix, Tensor, TensorSpec, type VoigtFactor } from 'symcrys';

const spec = new TensorSpec('Four', 'Polar', 'SymmetricPairsExchangeable');
const factors: VoigtFactor[] = ['One', 'One'];
const [c11, c12, c44] = [1.66, 0.64, 0.8];
const stiffnesses = [
  [c11, c12, c12, 0, 0, 0],
  [c12, c11, c12, 0, 0, 0],
  [c12, c12, c11, 0, 0, 0],
  [0, 0, 0, c44, 0, 0],
  [0, 0, 0, 0, c44, 0],
  [0, 0, 0, 0, 0, c44],
];
const silicon = Tensor.readVoigt(spec, stiffnesses, factors);
const [r, s, t] = [Math.sqrt(1 / 2), Math.sqrt(1 / 3), Math.sqrt(1 / 6)];
// The rows are the new axes in the old frame.
const frames: [string, number[][]][] = [
  ['[100]', [[1, 0, 0], [0, 1, 0], [0, 0, 1]]],
  ['[110]', [[r, r, 0], [-r, r, 0], [0, 0, 1]]],
  ['[111]', [[s, s, s], [r, -r, 0], [t, t, -2 * t]]],
];
for (const [direction, axes] of frames) {
  const first = silicon.rotated(new OrthogonalMatrix(axes)).toVoigt(factors)[0];
  if (typeof first === 'number') throw new Error('a tensor of rank 4 is a 6 x 6 matrix');
  console.log(`${direction}: ${first[0].toFixed(3)}`);
}

// The piezoelectric tensor of barium titanate, class 4mm, in pC/N, in a laboratory against which the
// crystal is tilted by 0.2 degrees about y: from the form of the setting, turned; from the components
// that are independent in the laboratory, rounded; and from a basis found with the matrices of the
// group.

import {
  CartesianGroup,
  CartesianOp,
  CrystalClass,
  OrthogonalMatrix,
  Tensor,
  TensorProperty,
} from 'symcrys';

type Rows = readonly (readonly number[])[];

const dot = (a: readonly number[], b: readonly number[]) => a.reduce((t, x, i) => t + x * b[i], 0);
const transposed = (m: Rows) => m[0].map((_, j) => m.map((row) => row[j]));
const product = (a: Rows, b: Rows) => a.map((row) => transposed(b).map((column) => dot(row, column)));
/** The sum of the rows of a basis, each times its value. */
const sum = (values: readonly number[], basis: Rows) => product([values], basis)[0];
/** A number to three decimals. */
const rounded = (x: number) => Math.round(x * 1e3) / 1e3;

const spec = TensorProperty.spec('Piezoelectric');
const setting = CrystalClass.of('4mm').standardSetting();
const form = setting.tensorForm(spec);

// The independent components d_xxz = d15 / 2, d_zxx = d31 and d_zzz = d33 of the setting. The
// columns of the matrix are the axes of the crystal in the laboratory.
const crystal = new Tensor(spec, sum([392 / 2, -34.5, 85.6], form.basis()));
const angle = (0.2 * Math.PI) / 180;
const [c, s] = [Math.cos(angle), Math.sin(angle)];
const tilt = [[c, 0, s], [0, 1, 0], [-s, 0, c]];
const laboratory = crystal.rotated(new OrthogonalMatrix(tilt)).components();
console.log(`tensor of the setting ${setting}, turned: d_zzz = ${laboratory[26].toFixed(3)}`);

// The form of the turned group, and the tensor from its independent components to three decimals.
const operations = setting.cartesianOperations().map(
  (op) => new CartesianOp(product(product(tilt, op.matrix()), transposed(tilt))),
);
const group = new CartesianGroup(operations);
const tilted = group.tensorForm(spec);
const names = tilted.parameters().map((p) => p.map((index) => 'xyz'[index]).join('')).join(' ');
const largest = Math.max(...tilted.basis().flat().map(Math.abs));
console.log(
  `form of the turned group: ${names}, largest factor ${(largest / 1e6).toFixed(0)} million`,
);
const kept = tilted.parameters().map(([i, j, k]) => rounded(laboratory[9 * i + 3 * j + k]));
const rebuilt = sum(kept, tilted.basis());
console.log(`  from these to three decimals: d_zzz = ${rebuilt[26].toFixed(0)}`);

// From the matrices alone: the form of the setting, turned by the orientation of the group. Its rows
// are orthogonal to each other for this form, so that a value is a projection.
const found = group.pointGroup();
const key = found?.key();
if (found === undefined || !(key instanceof CrystalClass)) {
  throw new Error('the group is a crystal class');
}
const orientation = new OrthogonalMatrix(found.orientation());
const rows = key.standardSetting().tensorForm(spec).basis();
const basis = rows.map((row) => new Tensor(spec, row).rotated(orientation).components());
const values = basis.map((row) => rounded(dot(laboratory, row) / dot(row, row)));
const written = values.map((x) => x.toFixed(3)).join(' ');
console.log(`form of ${key}, turned: values ${written}`);
console.log(`  from these to three decimals: d_zzz = ${sum(values, basis)[26].toFixed(3)}`);

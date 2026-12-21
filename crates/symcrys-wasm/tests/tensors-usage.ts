// The declarations of the tensors as a caller imports them, checked by `tsc` under `strict`: what
// compiles, and with `@ts-expect-error`, what does not.

import {
  CartesianGroup,
  CartesianOp,
  CrystalClass,
  IntrinsicSymmetry,
  MagneticTensorProperty,
  MagneticTensorSpec,
  OrthogonalMatrix,
  Tensor,
  TensorForm,
  TensorKind,
  TensorProperty,
  TensorRank,
  TensorSpec,
  TimeParity,
  VoigtFactor,
} from 'symcrys';
import type { Equal } from './equal.js';

/** The enumerations: unions of the names of the variants, with the functions of their
 * namespaces. */
export const rank: TensorRank = TensorRank.from(3);
export const ranks: readonly TensorRank[] = TensorRank.ALL;
export const indices: number = TensorRank.number('Two');
export const order: -1 | 0 | 1 = TensorRank.compare('One', 'Two');
export const kind: TensorKind = TensorKind.parse('polar');
export const intrinsicSymmetry: IntrinsicSymmetry = IntrinsicSymmetry.parse('general');
export const applies: boolean = IntrinsicSymmetry.appliesAt(intrinsicSymmetry, rank);
export const parity: TimeParity = TimeParity.parse('odd');
export const factor: number = VoigtFactor.factor('Two');
export const factors: readonly VoigtFactor[] | undefined = MagneticTensorProperty.voigtFactors('Piezomagnetic');
// @ts-expect-error: a rank is one of the five names.
export const five: TensorRank = 'Five';

/** The specifications: values of their fields. */
export const spec = new TensorSpec('Three', 'Polar', 'SymmetricLastPair');
export const property: TensorSpec = TensorProperty.spec('Piezoelectric');
export const odd = new MagneticTensorSpec(spec, 'Odd');
export const even: MagneticTensorSpec = MagneticTensorSpec.from(spec);
export const magneticProperty: MagneticTensorSpec = MagneticTensorProperty.spec('Ferromagnetic');
export const specJSON: { rank: TensorRank; kind: TensorKind; intrinsicSymmetry: IntrinsicSymmetry } = spec.toJSON();
export const read: TensorSpec = TensorSpec.fromJSON(specJSON);
// @ts-expect-error: a magnetic specification is made of a specification.
export const wrong = new MagneticTensorSpec('Three', 'Odd');

/** The form of a setting of a crystal class, of a TensorSpec. */
export const setting = CrystalClass.of('-43m').standardSetting();
export const form = setting.tensorForm(spec);
export const formType: Equal<typeof form, TensorForm> = true;
export const parameters: readonly (readonly number[])[] = form.parameters();
// @ts-expect-error: a crystal class takes a TensorSpec, not a MagneticTensorSpec.
setting.tensorForm(odd);

/** The Cartesian groups: the kind of the specification and the property by the time reversal of
 * the operations. */
export const plain = new CartesianGroup([new CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, 1]])]);
export const plainForm: TensorForm = plain.tensorForm(spec);
export const plainProperties: readonly TensorProperty[] = plain.allowedProperties();
export const plainAllows: boolean = plain.allowsProperty('Pyroelectric');
// @ts-expect-error: a group without time reversal takes a TensorSpec.
plain.tensorForm(odd);
// @ts-expect-error: a group without time reversal has no magnetic properties.
plain.allowsProperty('Ferromagnetic');
export const magnetic = new CartesianGroup([
  new CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, 1]], { timeReversal: true }),
]);
export const magneticForm: TensorForm = magnetic.tensorForm(odd);
export const magneticProperties: readonly MagneticTensorProperty[] = magnetic.allowedProperties();
export const magneticAllows: boolean = magnetic.allowsProperty('Ferromagnetic');
// @ts-expect-error: a group with time reversal takes a MagneticTensorSpec.
magnetic.tensorForm(spec);

/** A tensor held in the module. */
export const tensor = new Tensor(TensorProperty.spec('Pyroelectric'), [0, 0, 1], { tolerance: 1e-6 });
export const turned: Tensor = tensor.rotated(new OrthogonalMatrix([[0, 1, 0], [-1, 0, 0], [0, 0, 1]]));
export const components: readonly number[] = turned.components();
export const voigt: readonly number[] | readonly (readonly number[])[] = Tensor.readVoigt(
  new TensorSpec('Two', 'Polar', 'TotallySymmetric'),
  [1, 2, 3, 4, 5, 6],
  ['Two'],
).toVoigt(['Two']);
export const tensorJSON: { spec: TensorSpec; components: readonly number[]; dimension: number; tolerance?: number } =
  tensor.toJSON();
// @ts-expect-error: a tensor is rotated by an OrthogonalMatrix.
tensor.rotated([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);

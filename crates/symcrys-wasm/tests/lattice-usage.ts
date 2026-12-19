// The declarations of lattices, cells, indices and changes of coordinates as a caller imports
// them, checked by `tsc` under `strict`: what compiles, and with `@ts-expect-error`, what does not.

import {
  BravaisLattice,
  CellParameters,
  CoordinateChange,
  Coordinates,
  EPSILON,
  Hkil,
  Hkl,
  SymbolicIndex,
  LatticeBasis,
  LatticeCell,
  MonoclinicCell,
  PlaneCellParameters,
  Rational,
  SymbolicIndices,
  UniqueAxis,
  Uvw,
  tolerances,
} from 'symcrys';
import type { Equal } from './equal.js';
import type {
  CellAngle,
  CellParameter,
  CellRestrictions,
  DirectVector,
  ReciprocalVector,
} from 'symcrys';

const half = new Rational(1, 2);
const change = CoordinateChange.fromLinear([[half, Rational.ZERO], [Rational.ZERO, Rational.ONE]]);

/** The overloads of rule S give the result type of each kind of argument. */
export const exactPoint: readonly Rational[] = change.point([half, half]);
export const floatPoint: readonly number[] = change.point([0.5, 0.5]);
export const exactDirection: readonly Rational[] = change.direction(new Uvw(1, 0));
export const floatFace: readonly number[] = change.face([1, 0]);
// @ts-expect-error: a point in floating point gives numbers, not rationals.
export const wrongPoint: readonly Rational[] = change.point([0.5, 0.5]);
// @ts-expect-error: a point is no lattice direction.
change.point(new Uvw(1, 0));

/** The arguments of a lattice are the unions of the kinds of vector. */
export const kinds: readonly DirectVector[] = [new Uvw(1, 0, 0), [half, half, half], [1, 0, 0]];
export const faces: readonly ReciprocalVector[] = [new Hkl(1, 0, 0), [1, 0, 0]];
const lattice = new LatticeBasis([[1, 0], [0, 1]]);
export const angle: number = lattice.angleBetweenDirections(new Uvw(1, 0), [0, 1]);
// @ts-expect-error: a face is no direction.
lattice.direction(new Hkl(1, 0));
// @ts-expect-error: the results are readonly.
lattice.metric()[0]?.push(1);
export const parameters: CellParameters | PlaneCellParameters = lattice.parameters();

/** The enumerations are unions of the names of the variants of the crate. */
export const bravais: BravaisLattice = 'HR';
// @ts-expect-error: a symbol is no name of a variant.
export const symbol: BravaisLattice = 'hR';
export const all: readonly BravaisLattice[] = BravaisLattice.ALL;
export const axis: UniqueAxis = UniqueAxis.default();
export const parameter: CellParameter = 'Alpha' satisfies CellAngle;

/** A cell is a union told apart by `kind`. */
export function cellOf(cell: LatticeCell): UniqueAxis | undefined {
  switch (cell.kind) {
    case 'MP':
    case 'MS':
      return cell.monoclinicCell.uniqueAxis;
    case 'AP':
      // @ts-expect-error: aP has no cell of its own.
      return cell.monoclinicCell.uniqueAxis;
    default:
      return undefined;
  }
}
export const monoclinic: MonoclinicCell = MonoclinicCell.default();
export const restrictions: CellRestrictions = { parameters: ['A'], equalParameters: [], fixedAngles: [['Gamma', 90]], nonAcuteAngles: [] };

/** The constructors take what the crate's constructors take. */
export const hkil = new Hkil(1, -1, 0, 0);
// @ts-expect-error: four indices.
export const three = new Hkil(1, -1, 0);
export const form: SymbolicIndex = new SymbolicIndex([1, 0, 0], 0);
// @ts-expect-error: the coefficients are an array, one per axis, and the constant apart.
export const spread = new SymbolicIndex(1, 0, 0, 0);
// @ts-expect-error: a form is read in the dimension given.
SymbolicIndex.parse('h');
// @ts-expect-error: the default form is of the dimension given.
SymbolicIndex.default();
export const edgeForm = SymbolicIndex.parse('i', 2);
export const parsedType: Equal<typeof edgeForm, SymbolicIndex> = true;
export const zero = SymbolicIndex.default(3);
export const defaultType: Equal<typeof zero, SymbolicIndex> = true;
export const readForm = SymbolicIndex.fromJSON({ coefficients: [1, 0], constant: 0 });
export const fromJsonType: Equal<typeof readForm, SymbolicIndex> = true;
export const coefficients = edgeForm.coefficients();
export const coefficientsType: Equal<typeof coefficients, readonly number[]> = true;
export const constantType: Equal<ReturnType<SymbolicIndex['constant']>, number> = true;
export const formJson = edgeForm.toJSON();
export const formJsonType: Equal<typeof formJson, { coefficients: readonly number[]; constant: number }> = true;
export const formValueType: Equal<ReturnType<SymbolicIndex['value']>, number> = true;
// @ts-expect-error: symbolic indices are read, not made from parts.
export const made = new SymbolicIndices();
export const coordinates = new Coordinates({ linear: [[1, 0], [0, 1]], constant: [half, Rational.ZERO] });
// @ts-expect-error: coordinates are made of the object of their fields.
export const positional = new Coordinates([[1, 0], [0, 1]], [half, Rational.ZERO]);
// @ts-expect-error: the parameters of a cell are an object of its fields.
export const cell = new CellParameters(1, 1, 1, 90, 90, 90);
export const read = CoordinateChange.read([[1]], [0], { tolerance: EPSILON });
// @ts-expect-error: the tolerance is a number.
CoordinateChange.read([[1]], [0], { tolerance: '1e-5' });

/** The constants are readonly numbers. */
export const order: number = tolerances.CRYSTAL_CLASS_ORDER;
// @ts-expect-error: the constants are readonly.
tolerances.CRYSTAL_CLASS_ORDER = 1;
// @ts-expect-error: the indices of a value are readonly.
new Hkl(1, 0, 0).indices[0] = 2;

// The Cartesian operations and groups of a caller (`crates/MAPPING.md`, "Groups of a caller and
// their identification", rule Q, decision 16): `CartesianOp`, an immutable value of its matrix
// and time reversal, which it passes to the native module with each question; the values the
// crate checks within a tolerance when they are made, `OrthogonalMatrix` and `CartesianGroup`,
// which hold the crate's value in the WebAssembly module, made and checked once and released by
// the garbage collector, and write the data they were made from as their JSON form; and the
// point group identified, `CartesianIdentified`, a result that holds the data the crate gave.

import * as native from '../pkg/symcrys_wasm.js';
import type { HeldCartesianGroup, HeldOrthogonalMatrix } from '../pkg/symcrys_wasm.js';
import {
  entriesOf,
  jsonFilled,
  jsonIndices,
  jsonOfDimension,
  jsonOnto,
  jsonOptional,
  jsonPart,
  jsonParts,
  jsonRows,
  jsonTolerance,
  options as optionsOf,
} from './arguments.js';
import { CoordinateChange } from './change.js';
import type { OperationKind, Sense } from './descriptions.js';
import { call, within } from './errors.js';
import { Flat, Input } from './flat.js';
import type {
  AffineGroupKey,
  CrystalClass,
  Family,
  LinePointGroup,
  MagneticPointGroup,
  PlanePointGroup,
  PointGroupKey,
} from './keys.js';
import { DIMENSIONS, POINT_FAMILIES, familyOf, familyOfType, keyOf } from './keys.js';
import { Setting, settingOf } from './setting.js';
import { cartesianSiteSymmetryOf, orbitOf } from './sites.js';
import type { OrbitEntry, SiteSymmetry } from './sites.js';
import { specArgument, tensorFormOf } from './tensors.js';
import type { MagneticTensorProperty, MagneticTensorSpec, TensorForm, TensorSpec } from './tensors.js';
import { GIVEN, describe, given, instance, jsonObject, optional, sameNumbers, sameOptional } from './values.js';
import type { TensorProperty } from './vocabulary.js';

/** The fields of a Cartesian operation as the crate gave them: the rows of its matrix and its
 * time reversal, frozen. */
type CartesianFields = readonly [readonly (readonly number[])[], boolean | undefined];

/** The fields of the Cartesian operation that the crate wrote next. */
function cartesianFields(r: Flat): CartesianFields {
  const matrix = r.rows();
  return [matrix, r.option((t) => t.boolean())];
}

/** Any Cartesian operation: without or with time reversal. */
export type AnyCartesianOp = CartesianOp<boolean | undefined>;

/** The Cartesian operation that the crate wrote next. */
export function readCartesianOperation(r: Flat): AnyCartesianOp {
  return given(CartesianOp, cartesianFields(r)) as AnyCartesianOp;
}

/** The Cartesian operations of a result of the crate, a list of operations. */
export function cartesianOperationsOf(data: Float64Array): readonly AnyCartesianOp[] {
  return Flat.read(data, (r) => r.list(readCartesianOperation));
}

/**
 * Writes a Cartesian operation of its parts, named `name`, as the native module reads it
 * (`GivenOp` of `src/cartesian.rs`): the rows of its matrix and its time reversal, an option.
 */
function writeCartesianOperation(w: Input, matrix: unknown, timeReversal: unknown, name: string): void {
  w.rows(matrix, `the matrix of ${name}`, 'numbers');
  w.option(timeReversal, (w, t) => w.boolean(t, `the time reversal of ${name}`));
}

/** Writes the Cartesian operation `op`, named `name`. */
export function writeCartesianOp(w: Input, op: AnyCartesianOp, name: string): void {
  writeCartesianOperation(w, op.matrix(), op.timeReversal(), name);
}

/** The input of the Cartesian operation `op`, named `name`, of `operation`. */
function operationInput(op: AnyCartesianOp, name: string, operation: string): Float64Array {
  return Input.of(operation, (w) => writeCartesianOp(w, op, name));
}

/** The input of the operations `ops`, named `name`, of `operation`: their list. */
function operationsInput(ops: readonly AnyCartesianOp[], name: string, operation: string): Float64Array {
  return Input.of(operation, (w) => w.list(ops, name, writeCartesianOp, 'operation'));
}

/** The operations a caller passes as `name` to `operation`: an array of `CartesianOp`s. */
function operationsArgument(value: unknown, name: string, operation: string): readonly AnyCartesianOp[] {
  if (!Array.isArray(value)) {
    throw new TypeError(`${operation}: ${name} must be an array of CartesianOps, not ${describe(value)}`);
  }
  return entriesOf(value).map(
    (op, i) => instance(op, CartesianOp, `operation ${i} of ${name}`, operation) as AnyCartesianOp,
  );
}

/**
 * A point operation of one, two or three dimensions as an orthogonal matrix in a right-handed
 * orthonormal frame, acting on column vectors, with the time reversal of an operation of a
 * magnetic group (`undefined` for an operation without time reversal): as a caller gives the
 * operations of a crystal, with rounding errors. `T` is the type of the time reversal,
 * `undefined` or `boolean`. Immutable; whether the matrix is orthogonal is checked where it is
 * used, within the tolerance given there.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.CartesianOp.html | CartesianOp} of
 * the crate.
 * @example
 * ```ts
 * import { CartesianOp } from 'symcrys';
 *
 * // The fourfold rotation about z.
 * const four = new CartesianOp([[0, -1, 0], [1, 0, 0], [0, 0, 1]]);
 * four.describe().n; // => 4
 * new CartesianOp([[1, 0], [0, -1]], { timeReversal: true }).hasTimeReversal(); // => true
 * ```
 */
export class CartesianOp<
  // `T` is `undefined` or `boolean`; it has no bound, so that the constructor makes the kind
  // `boolean` of a value `true` or `false`. The constructor's signatures: a time reversal given
  // makes `T` its type (`boolean`, or `boolean | undefined` of a value of that type); none, or
  // `undefined`, makes `undefined`; an options value whose time reversal is optional makes
  // `boolean | undefined` (the union of the property required and optional: TypeScript infers `T`
  // with its `undefined` from the required one, and takes the options value as the optional one),
  // but `boolean` for a caller with `exactOptionalPropertyTypes` whose property is declared
  // without `undefined` (`timeReversal?: boolean`), whose type has none to infer. A type other
  // than a boolean is refused by the last part of each.
  T = undefined,
> {
  readonly #matrix: readonly (readonly number[])[];
  readonly #timeReversal: boolean | undefined;

  /**
   * The operation of a matrix, with the option `timeReversal` an operation of a magnetic group:
   * the value given makes the type `T`, `boolean` for `true` or `false`.
   *
   * @throws TypeError where an entry is no number or the time reversal no boolean; a
   * `RangeError` for a matrix that is not square of 1, 2 or 3 rows; a {@link SymcrysError} of
   * the kind `NotFinite` for an entry that is not finite.
   * @example
   * ```ts
   * import { CartesianOp } from 'symcrys';
   *
   * new CartesianOp([[-1, 0], [0, 1]]).matrix(); // => [[-1, 0], [0, 1]]
   * new CartesianOp([[-1]], { timeReversal: false }).timeReversal(); // => false
   * ```
   */
  constructor(
    matrix: readonly (readonly number[])[],
    options: { readonly timeReversal: T } & ([T] extends [boolean | undefined] ? unknown : { readonly timeReversal: never }),
  );
  constructor(matrix: readonly (readonly number[])[], options?: { readonly timeReversal?: undefined });
  constructor(
    matrix: readonly (readonly number[])[],
    options?: ({ readonly timeReversal: T } | { readonly timeReversal?: T | undefined }) & ([T] extends [boolean | undefined] ? unknown : { readonly timeReversal: never }),
  );
  constructor(...args: unknown[]) {
    const [matrix, timeReversal] =
      args[0] === GIVEN
        ? (args[1] as CartesianFields)
        : Flat.read(
            call(() => {
              const reversal = optionsOf(args[1] as { timeReversal?: unknown } | undefined, 'CartesianOp', [
                'timeReversal',
              ]).timeReversal;
              return native.cartesian_op_new(
                Input.of('CartesianOp', (w) => writeCartesianOperation(w, args[0], reversal, 'the operation')),
              );
            }),
            cartesianFields,
          );
    this.#matrix = matrix;
    this.#timeReversal = timeReversal;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link CartesianOp.toJSON} writes, `{ matrix, timeReversal? }`, as
   * the constructor reads its arguments.
   *
   * @throws TypeError where `json` is no object of the parts of an operation; the errors of the
   * constructor.
   * @example
   * ```ts
   * import { CartesianOp } from 'symcrys';
   *
   * CartesianOp.fromJSON(JSON.parse('{"matrix":[[0,1],[1,0]]}')).describe().kind; // => 'Reflection'
   * ```
   */
  static fromJSON(json: unknown): CartesianOp<boolean | undefined> {
    const operation = 'CartesianOp.fromJSON';
    const fields = jsonObject(json, 'CartesianOp', '{ matrix, timeReversal? }', operation);
    const input = Input.of(operation, (w) => {
      w.rows(fields['matrix'], 'matrix', 'numbers');
      w.option(fields['timeReversal'], (w, t) => w.boolean(t, 'timeReversal'));
    });
    return Flat.read(call(() => native.cartesian_op_from_json(input)), readCartesianOperation);
  }

  /**
   * The matrix, its rows.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * // The threefold rotation 3+ about [111] of m-3m.
   * CrystalClass.of('m-3m').standardSetting().cartesianOperations()[4]?.matrix(); // => [[0, 0, 1], [1, 0, 0], [0, 1, 0]]
   * ```
   */
  matrix(): readonly (readonly number[])[] {
    return this.#matrix;
  }

  /**
   * The time reversal of an operation of a magnetic group, whether it reverses time; `undefined`
   * for an operation without a time-reversal part.
   *
   * @example
   * ```ts
   * import { CartesianOp } from 'symcrys';
   *
   * new CartesianOp([[1]], { timeReversal: true }).timeReversal(); // => true
   * new CartesianOp([[1]]).timeReversal(); // => undefined
   * ```
   */
  timeReversal(): T {
    return this.#timeReversal as T;
  }

  /**
   * Whether the operation is combined with time reversal.
   *
   * @example
   * ```ts
   * import { CartesianOp } from 'symcrys';
   *
   * new CartesianOp([[-1]], { timeReversal: false }).hasTimeReversal(); // => false
   * new CartesianOp([[-1]], { timeReversal: true }).hasTimeReversal(); // => true
   * ```
   */
  hasTimeReversal(): boolean {
    return call(() => native.cartesian_op_has_time_reversal(this.#input('CartesianOp.hasTimeReversal')));
  }

  /**
   * The operation described as ITA names it (ITA 2016 § 1.2.2, pp. 12–13): its kind, n, the
   * axis of a rotation or rotoinversion or the normal of a reflection as a Cartesian unit vector,
   * its first component of magnitude at least the tolerance positive, and the sense for n ≥ 3; in
   * the plane, where a rotation has no axis, the sense that turns x towards y.
   *
   * @throws TypeError where the tolerance is no number; a {@link SymcrysError} of the kind
   * `InvalidTolerance` for a tolerance that cannot hold, `NotOrthogonal` for a matrix that is not
   * orthogonal within it, `NotCrystallographic` for one that is no crystallographic operation.
   * @example
   * ```ts
   * import { CartesianOp } from 'symcrys';
   *
   * // A threefold rotation about [111], its axis the unit vector.
   * const d = new CartesianOp([[0, 0, 1], [1, 0, 0], [0, 1, 0]]).describe();
   * [d.kind, d.n, d.sense]; // => ['Rotation', 3, 'Plus']
   * d.axis?.map((x) => Math.round(x * 1e6) / 1e6); // => [0.57735, 0.57735, 0.57735]
   * ```
   */
  describe(options?: { readonly tolerance?: number | undefined }): CartesianOperationDescription {
    const { tolerance } = optionsOf(options, 'CartesianOp.describe', ['tolerance']);
    return Flat.read(
      call(() => native.cartesian_op_describe(this.#input('CartesianOp.describe'), tolerance)),
      readCartesianDescription,
    );
  }

  /**
   * The JSON form: the matrix, and the time reversal of an operation of a magnetic group, which
   * {@link CartesianOp.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { CartesianOp } from 'symcrys';
   *
   * JSON.stringify(new CartesianOp([[-1, 0], [0, 1]], { timeReversal: true })); // => '{"matrix":[[-1,0],[0,1]],"timeReversal":true}'
   * ```
   */
  toJSON(): { matrix: readonly (readonly number[])[]; timeReversal?: boolean } {
    return { matrix: this.#matrix, ...optional('timeReversal', this.#timeReversal) };
  }

  /**
   * Whether the two are the same operation: the same matrix and the same time reversal;
   * operations of different dimensions or kinds never are.
   *
   * @throws TypeError where `other` is no `CartesianOp`.
   * @example
   * ```ts
   * import { CartesianOp } from 'symcrys';
   *
   * new CartesianOp([[-1]]).equals(new CartesianOp([[-1]])); // => true
   * new CartesianOp([[-1]]).equals(new CartesianOp([[-1]], { timeReversal: false })); // => false
   * ```
   */
  equals(other: CartesianOp<boolean | undefined>): boolean {
    const o = instance(other, CartesianOp, 'other', 'CartesianOp.equals') as AnyCartesianOp;
    const operation = 'CartesianOp.equals';
    return call(() =>
      native.cartesian_op_equals(this.#input(operation), operationInput(o, 'the other operation', operation)),
    );
  }

  /** The input of the operation, of `operation`. */
  #input(operation: string): Float64Array {
    return operationInput(this as AnyCartesianOp, 'the operation', operation);
  }
}

/** The description of a Cartesian operation that the crate wrote next, frozen. */
function readCartesianDescription(r: Flat): CartesianOperationDescription {
  const kind = r.text() as OperationKind;
  const n = r.number();
  const axis = r.option((t) => t.numbers());
  const sense = r.option((t) => t.text()) as Sense | undefined;
  return Object.freeze({ kind, n, axis, sense, hasTimeReversal: r.boolean() });
}

/**
 * A Cartesian operation described as ITA names it: its kind, n of n or n̄ (1 for the identity
 * and the inversion, 2 for a reflection), the axis of a rotation or rotoinversion or the normal
 * of a reflection as a Cartesian unit vector (`undefined` for the identity, the inversion and a
 * rotation of the plane), the sense for n ≥ 3, and whether it is combined with time reversal.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.CartesianOperationDescription.html |
 * CartesianOperationDescription} of the crate.
 * @example
 * ```ts
 * import { CartesianOp } from 'symcrys';
 * import type { CartesianOperationDescription } from 'symcrys';
 *
 * // The reflection across the plane normal to y.
 * const d: CartesianOperationDescription = new CartesianOp([[1, 0, 0], [0, -1, 0], [0, 0, 1]]).describe();
 * d; // => { kind: 'Reflection', n: 2, axis: [0, 1, 0], sense: undefined, hasTimeReversal: false }
 * ```
 */
export interface CartesianOperationDescription {
  /** The kind. */
  readonly kind: OperationKind;
  /** The n of n or n̄: 1 for the identity and the inversion, 2 for a reflection. */
  readonly n: number;
  /** The axis of a rotation or rotoinversion, the normal of a reflection, as a unit vector;
   * `undefined` for the identity, the inversion and a rotation of the plane. */
  readonly axis: readonly number[] | undefined;
  /** The sense for n ≥ 3, about the axis, or in the plane. */
  readonly sense: Sense | undefined;
  /** Whether the operation is combined with time reversal. */
  readonly hasTimeReversal: boolean;
}

/** The matrix the native module holds of an `OrthogonalMatrix` (`OrthogonalMatrix` sets it). */
let heldMatrix: (m: OrthogonalMatrix) => HeldOrthogonalMatrix;

/** The matrix the native module holds of the `OrthogonalMatrix` that a caller passes as `name`
 * to `operation` (`Tensor.rotated`), taken as `unknown`, so that the declarations name no type of
 * the native module: a `TypeError` for a value that is no `OrthogonalMatrix`. */
export function heldMatrixOf(value: unknown, name: string, operation: string): unknown {
  return heldMatrix(instance(value, OrthogonalMatrix, name, operation));
}

/**
 * An orthogonal matrix of one, two or three dimensions, proper or improper, checked once when
 * it is made: the change of a right-handed orthonormal frame, for instance to the frame of a
 * surface, whose rows are the new axes in the old frame. It holds the crate's value in the
 * WebAssembly module, which the garbage collector releases.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.OrthogonalMatrix.html |
 * OrthogonalMatrix} of the crate.
 * @example
 * ```ts
 * import { OrthogonalMatrix } from 'symcrys';
 *
 * // The quarter turn about z.
 * const turn = new OrthogonalMatrix([[0, -1, 0], [1, 0, 0], [0, 0, 1]]);
 * turn.isProper(); // => true
 * ```
 */
export class OrthogonalMatrix {
  readonly #held: HeldOrthogonalMatrix;

  static {
    heldMatrix = (m) => m.#held;
  }

  /**
   * The matrix, if it is orthogonal within the tolerance, per entry of MᵀM − 1.
   *
   * @throws TypeError where an entry or the tolerance is no number; a `RangeError` for a matrix
   * that is not square of 1, 2 or 3 rows; a {@link SymcrysError} of the kind `NotFinite` for an
   * entry that is not finite, `InvalidTolerance` for a tolerance that cannot hold,
   * `NotOrthogonal` for a matrix that is not orthogonal within it.
   * @example
   * ```ts
   * import { OrthogonalMatrix } from 'symcrys';
   *
   * // A rotation by 60° about z, written to six decimals.
   * new OrthogonalMatrix([[0.5, -0.866025, 0], [0.866025, 0.5, 0], [0, 0, 1]], { tolerance: 1e-5 }).isProper(); // => true
   * ```
   */
  constructor(matrix: readonly (readonly number[])[], options?: { readonly tolerance?: number | undefined });
  constructor(...args: unknown[]) {
    this.#held =
      args[0] === GIVEN
        ? (args[1] as HeldOrthogonalMatrix)
        : call(() => {
            const operation = 'OrthogonalMatrix';
            const { tolerance } = optionsOf(args[1] as { tolerance?: unknown } | undefined, operation, ['tolerance']);
            const matrix = Input.of(operation, (w) => w.rows(args[0], 'the matrix', 'numbers'));
            return native.orthogonal_matrix_new(matrix, tolerance, false);
          });
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link OrthogonalMatrix.toJSON} writes, `{ matrix, tolerance? }`,
   * the data the matrix was made from, and checks it again, as the constructor does.
   *
   * @throws TypeError where `json` is no object of the matrix and the tolerance; the errors of
   * the constructor.
   * @example
   * ```ts
   * import { OrthogonalMatrix } from 'symcrys';
   *
   * const m = new OrthogonalMatrix([[0, 1], [1, 0]]);
   * OrthogonalMatrix.fromJSON(JSON.parse(JSON.stringify(m))).equals(m); // => true
   * ```
   */
  static fromJSON(json: unknown): OrthogonalMatrix {
    const operation = 'OrthogonalMatrix.fromJSON';
    const fields = jsonObject(json, 'OrthogonalMatrix', '{ matrix, tolerance? }', operation);
    const matrix = Input.of(operation, (w) => w.rows(fields['matrix'], 'matrix', 'numbers'));
    const tolerance = jsonTolerance(fields['tolerance'], operation);
    return given(OrthogonalMatrix, call(() => native.orthogonal_matrix_new(matrix, tolerance, true)));
  }

  /**
   * The matrix, its rows.
   *
   * @example
   * ```ts
   * import { OrthogonalMatrix } from 'symcrys';
   *
   * new OrthogonalMatrix([[0, 1], [1, 0]]).matrix(); // => [[0, 1], [1, 0]]
   * ```
   */
  matrix(): readonly (readonly number[])[] {
    return Flat.read(call(() => this.#held.matrix()), (r) => r.rows());
  }

  /**
   * Whether the determinant is +1, a rotation, not −1.
   *
   * @example
   * ```ts
   * import { OrthogonalMatrix } from 'symcrys';
   *
   * new OrthogonalMatrix([[0, 1], [1, 0]]).isProper(); // => false
   * ```
   */
  isProper(): boolean {
    return this.#held.is_proper();
  }

  /**
   * The JSON form: the matrix and the tolerance it was checked with, where one was given, which
   * {@link OrthogonalMatrix.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { OrthogonalMatrix } from 'symcrys';
   *
   * JSON.stringify(new OrthogonalMatrix([[-1]])); // => '{"matrix":[[-1]]}'
   * JSON.stringify(new OrthogonalMatrix([[-1]], { tolerance: 1e-6 })); // => '{"matrix":[[-1]],"tolerance":0.000001}'
   * ```
   */
  toJSON(): { matrix: readonly (readonly number[])[]; tolerance?: number } {
    return { matrix: this.matrix(), ...optional('tolerance', this.#held.tolerance()) };
  }

  /**
   * Whether the two are the same matrix; matrices of different dimensions never are.
   *
   * @throws TypeError where `other` is no `OrthogonalMatrix`.
   * @example
   * ```ts
   * import { OrthogonalMatrix } from 'symcrys';
   *
   * new OrthogonalMatrix([[1, 0], [0, 1]]).equals(new OrthogonalMatrix([[1, 0], [0, 1]])); // => true
   * new OrthogonalMatrix([[1]]).equals(new OrthogonalMatrix([[-1]])); // => false
   * ```
   */
  equals(other: OrthogonalMatrix): boolean {
    const o = instance(other, OrthogonalMatrix, 'other', 'OrthogonalMatrix.equals');
    return this.#held.equals(o.#held);
  }
}

/**
 * The Cartesian operations of a caller as a group, of one, two or three dimensions, magnetic where
 * they carry time reversal: checked for orthogonality, closed within the tolerance and made exact
 * once when it is made, then asked for its point group, the site symmetry and the orbit of a
 * Cartesian direction and the descriptions of its operations. It holds the crate's group in the
 * WebAssembly module, which the garbage collector releases; the group of a setting
 * ({@link Setting.cartesianGroup}) is static data of the crate. `T` is the type of the time
 * reversal of its operations, `undefined` or `boolean`, as of {@link CartesianOp}. It has no
 * equality, as the crate has none.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.CartesianGroup.html | CartesianGroup}
 * of the crate.
 * @example
 * ```ts
 * import { CartesianGroup, CartesianOp } from 'symcrys';
 *
 * // A fourfold rotation and a reflection across the line at 30° from x generate 4mm.
 * const c = Math.cos(Math.PI / 3);
 * const s = Math.sin(Math.PI / 3);
 * const group = new CartesianGroup([
 *   new CartesianOp([[0, -1], [1, 0]]),
 *   new CartesianOp([[c, s], [s, -c]]),
 * ]);
 * group.exactOperations().length; // => 8
 * group.pointGroup()?.key().toString(); // => '4mm'
 * ```
 */
export class CartesianGroup<
  // `T` is `undefined` or `boolean`, the kind of the operations given (`CartesianOp`).
  T = undefined,
> {
  readonly #held: HeldCartesianGroup;

  /**
   * The group the operations generate, two matrices equal where no entry differs by the
   * tolerance or more, made exact: the identity first, then the operations of the list that are
   * new, then products in the order they are found; where the list is the whole group already,
   * each operation once, it keeps its order. The operations are of one dimension, all without or
   * all with time reversal. The list gives the dimension, so that an empty list is refused: the
   * group 1, whose generators are none, is made of the identity, `new CartesianOp([[1, 0], [0, 1]])`
   * in the plane, or of the Cartesian operations of its setting,
   * `PlanePointGroup.of('1').standardSetting().cartesianOperations()`.
   *
   * @throws TypeError where the operations are no array of `CartesianOp`s, mix operations without
   * and with time reversal, or the tolerance is no number; a `RangeError` for an empty list,
   * which gives no dimension, or operations of different dimensions; a {@link SymcrysError} of
   * the kind `InvalidTolerance` for a tolerance that cannot hold, `NotOrthogonal` for a matrix
   * that is not orthogonal within it, `NotCrystallographicOrder` for an operation of an order no
   * crystallographic or icosahedral group has, `OrderExceeded` beyond 240 elements,
   * `NoGroupWithin` where the closure does not settle into a group near the operations.
   * @example
   * ```ts
   * import { CartesianGroup, CartesianOp } from 'symcrys';
   *
   * // The twofold rotation about z and the inversion generate 2/m.
   * const group = new CartesianGroup(
   *   [new CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]), new CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, -1]])],
   *   { tolerance: 1e-6 },
   * );
   * group.exactOperations().length; // => 4
   * ```
   */
  constructor(operations: readonly CartesianOp<T>[], options?: { readonly tolerance?: number | undefined });
  constructor(...args: unknown[]) {
    if (args[0] === GIVEN) {
      this.#held = args[1] as HeldCartesianGroup;
    } else {
      const operation = 'CartesianGroup';
      const ops = operationsArgument(args[0], 'the operations', operation);
      const { tolerance } = optionsOf(args[1] as { tolerance?: unknown } | undefined, operation, ['tolerance']);
      const input = operationsInput(ops, 'the operations', operation);
      this.#held = call(() => native.cartesian_group_new(input, tolerance, false));
    }
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link CartesianGroup.toJSON} writes, `{ operations, tolerance }`,
   * the data the group was made from, and makes the group again, as the constructor does: within
   * the default tolerance where `tolerance` is missing.
   *
   * @throws TypeError where `json` is no object of the operations and the tolerance; the errors
   * of {@link CartesianOp.fromJSON} and of the constructor.
   * @example
   * ```ts
   * import { CartesianGroup, CrystalClass } from 'symcrys';
   *
   * const group = CrystalClass.of('6mm').standardSetting().cartesianGroup();
   * CartesianGroup.fromJSON(JSON.parse(JSON.stringify(group))).pointGroup()?.key().toString(); // => '6mm'
   * ```
   */
  static fromJSON(json: unknown): CartesianGroup<boolean | undefined> {
    const operation = 'CartesianGroup.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(json, 'CartesianGroup', '{ operations, tolerance? }', operation);
      const operations = jsonParts(fields['operations'], 'operations', operation, CartesianOp.fromJSON);
      const ops = operationsInput(operations, 'operations', operation);
      const tolerance = jsonTolerance(fields['tolerance'], operation);
      const held = call(() => native.cartesian_group_new(ops, tolerance, true));
      return given(CartesianGroup, held) as CartesianGroup<boolean | undefined>;
    });
  }

  /**
   * The operations as the caller gave them.
   *
   * @example
   * ```ts
   * import { CartesianGroup, CartesianOp } from 'symcrys';
   *
   * new CartesianGroup([new CartesianOp([[-1]])]).operations().map((op) => op.matrix()); // => [[[-1]]]
   * ```
   */
  operations(): readonly CartesianOp<T>[] {
    return cartesianOperationsOf(call(() => this.#held.operations())) as readonly CartesianOp<T>[];
  }

  /**
   * The elements of the group made exact: in the order of the caller's list where it is the
   * whole group, each operation once, otherwise in the order of the closure.
   *
   * @example
   * ```ts
   * import { CartesianGroup, CartesianOp } from 'symcrys';
   *
   * // The reflection of the line, written with an error of 10⁻⁹, made exact.
   * new CartesianGroup([new CartesianOp([[-1 + 1e-9]])]).exactOperations().map((op) => op.matrix()); // => [[[1]], [[-1]]]
   * ```
   */
  exactOperations(): readonly CartesianOp<T>[] {
    return cartesianOperationsOf(call(() => this.#held.exact_operations())) as readonly CartesianOp<T>[];
  }

  /**
   * The largest difference of an entry of an operation of the caller from its counterpart in
   * the group made exact.
   *
   * @example
   * ```ts
   * import { CartesianGroup, CartesianOp } from 'symcrys';
   *
   * new CartesianGroup([new CartesianOp([[-1 + 1e-9]])]).maxDeviation() < 2e-9; // => true
   * ```
   */
  maxDeviation(): number {
    return this.#held.max_deviation();
  }

  /**
   * The largest distance by which an operation of the caller moves a unit vector from where its
   * counterpart in the group made exact moves it (the operator norm of the difference), the
   * least tolerance of directions the group accepts.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('m-3m').standardSetting().cartesianGroup().operatorDeviation(); // => 0
   * ```
   */
  operatorDeviation(): number {
    return this.#held.operator_deviation();
  }

  /**
   * The tolerance of operations the group was made within: the one given to the constructor,
   * {@link EPSILON} where none was given, and {@link EPSILON} for the Cartesian group of a
   * setting, whose operations are exact. Making the group again of its operations within it
   * gives the same group, as {@link CartesianGroup.fromJSON} does.
   *
   * @example
   * ```ts
   * import { CartesianGroup, CartesianOp, EPSILON } from 'symcrys';
   *
   * // A threefold rotation about z written to three decimals, a group within 10⁻³.
   * const three = new CartesianOp([[-0.5, -0.866, 0], [0.866, -0.5, 0], [0, 0, 1]]);
   * new CartesianGroup([three], { tolerance: 1e-3 }).tolerance(); // => 0.001
   * new CartesianGroup([new CartesianOp([[-1]])]).tolerance() === EPSILON; // => true
   * ```
   */
  tolerance(): number {
    return this.#held.tolerance();
  }

  /**
   * Each operation of the caller, in its order, described by its counterpart in the group made
   * exact, as {@link CartesianOp.describe} describes it: its kind, order and axis are those of
   * the exact element, whatever the tolerance of the group.
   *
   * @throws a {@link SymcrysError} of the kind `NotCrystallographic` for an operation whose exact
   * counterpart is no crystallographic point operation (a fivefold rotation).
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3').standardSetting().cartesianGroup().describeOperations().map((d) => [d.n, d.sense]); // => [[1, undefined], [3, 'Plus'], [3, 'Minus']]
   * ```
   */
  describeOperations(): readonly CartesianOperationDescription[] {
    return Flat.read(call(() => this.#held.describe_operations()), (r) => r.list(readCartesianDescription));
  }

  /**
   * Whether the group holds the inversion, of the space or of the plane, without time reversal.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('m-3m').standardSetting().cartesianGroup().isCentrosymmetric(); // => true
   * ```
   */
  isCentrosymmetric(): boolean {
    return this.#held.is_centrosymmetric();
  }

  /**
   * Whether the group leaves a direction fixed, so that it allows a polar vector (ITA 2016
   * § 3.2.2.1.3, p. 738).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('6mm').standardSetting().cartesianGroup().isPolar(); // => true
   * ```
   */
  isPolar(): boolean {
    return this.#held.is_polar();
  }

  /**
   * Whether every operation of the group is proper, a rotation, so that its crystals can occur in
   * two enantiomorphic forms (ITA 2016 § 3.2.2.1.3, p. 738).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('432').standardSetting().cartesianGroup().isEnantiomorphic(); // => true
   * ```
   */
  isEnantiomorphic(): boolean {
    return this.#held.is_enantiomorphic();
  }

  /**
   * The point group of the catalogue the operations generate: a crystal class, a plane point
   * group or a point group of the line, and of operations of space with time reversal a magnetic
   * point group, with its setting where the operations lie in the Cartesian frame of the crate,
   * the orientation that turns the standard setting onto them and the correspondence of the
   * caller's operations; `undefined` for a finite group that is not crystallographic (a fivefold
   * rotation).
   *
   * @throws a `RangeError` for a group of the line or the plane with time reversal, of which the
   * crate has no magnetic family.
   * @example
   * ```ts
   * import { CartesianGroup, CrystalClass } from 'symcrys';
   *
   * // The Cartesian operations of m-3m as a caller's list.
   * const ops = CrystalClass.of('m-3m').standardSetting().cartesianOperations();
   * const found = new CartesianGroup(ops).pointGroup();
   * found?.key().toString(); // => 'm-3m'
   * found?.setting()?.isStandard(); // => true
   * ```
   * @example
   * ```ts
   * import { CartesianGroup, CartesianOp } from 'symcrys';
   *
   * // A twofold rotation about z combined with time reversal: the magnetic point group 2' with
   * // its axis along z, the setting 1 1 2'.
   * const found = new CartesianGroup([new CartesianOp([[-1, 0, 0], [0, -1, 0], [0, 0, 1]], { timeReversal: true })]).pointGroup();
   * [found?.key().toString(), found?.setting()?.toString()]; // => ["2'", "1 1 2'"]
   * ```
   */
  pointGroup(
    this: CartesianGroup<undefined>,
  ): CartesianIdentified<LinePointGroup> | CartesianIdentified<PlanePointGroup> | CartesianIdentified<CrystalClass> | undefined;
  pointGroup(this: CartesianGroup<boolean>): CartesianIdentified<MagneticPointGroup> | undefined;
  pointGroup(
    this: CartesianGroup<boolean | undefined>,
  ):
    | CartesianIdentified<LinePointGroup>
    | CartesianIdentified<PlanePointGroup>
    | CartesianIdentified<CrystalClass>
    | CartesianIdentified<MagneticPointGroup>
    | undefined;
  pointGroup():
    | CartesianIdentified<LinePointGroup>
    | CartesianIdentified<PlanePointGroup>
    | CartesianIdentified<CrystalClass>
    | CartesianIdentified<MagneticPointGroup>
    | undefined {
    return cartesianIdentifiedOf(call(() => this.#held.point_group())) as
      | CartesianIdentified<LinePointGroup>
      | CartesianIdentified<PlanePointGroup>
      | CartesianIdentified<CrystalClass>
      | CartesianIdentified<MagneticPointGroup>
      | undefined;
  }

  /**
   * The form of a tensor under a group of space, in the frame of its operations: of a
   * {@link TensorSpec} under a group without time reversal, of a {@link MagneticTensorSpec} under
   * one with it, whose time-odd tensor changes sign under an operation with time reversal.
   *
   * @throws TypeError where `spec` is no specification of the kind the group takes; a
   * `RangeError` for a group of the line or the plane, as the tensor forms are those of space; a
   * {@link SymcrysError} of the kind `FormUnresolved` where the form does not resolve within the
   * deviation of the group.
   * @example
   * ```ts
   * import { CartesianGroup, CartesianOp, CrystalClass, TensorProperty } from 'symcrys';
   *
   * // The operations of -43m written to six decimals: d14 = d25 = d36 alone (Yariv 1975, Table
   * // 16.1, pp. 410–411).
   * const ops = CrystalClass.of('-43m').standardSetting().cartesianOperations();
   * const group = new CartesianGroup(ops.map((op) => new CartesianOp(op.matrix().map((r) => r.map((x) => Math.round(x * 1e6) / 1e6)))), { tolerance: 1e-5 });
   * group.tensorForm(TensorProperty.spec('Piezoelectric')).parameters(); // => [[0, 1, 2]]
   * ```
   */
  tensorForm(this: CartesianGroup<undefined>, spec: TensorSpec): TensorForm;
  tensorForm(this: CartesianGroup<boolean>, spec: MagneticTensorSpec): TensorForm;
  tensorForm(spec: TensorSpec | MagneticTensorSpec): TensorForm {
    const [rank, kind, intrinsic, parity] = specArgument(spec, 'the specification', 'CartesianGroup.tensorForm');
    return tensorFormOf(call(() => this.#held.tensor_form(rank, kind, intrinsic, parity)));
  }

  /**
   * Whether a group of space allows a tensor property: the tensor form of the property has a
   * non-zero component. A {@link TensorProperty} of a group without time reversal, a
   * {@link MagneticTensorProperty} of one with it.
   *
   * @throws TypeError where `property` is no property of the kind the group takes; a `RangeError`
   * for a group of the line or the plane.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4mm').standardSetting().cartesianGroup().allowsProperty('Pyroelectric'); // => true
   * ```
   */
  allowsProperty(this: CartesianGroup<undefined>, property: TensorProperty): boolean;
  allowsProperty(this: CartesianGroup<boolean>, property: MagneticTensorProperty): boolean;
  allowsProperty(property: TensorProperty | MagneticTensorProperty): boolean {
    return call(() => this.#held.allows_property(property));
  }

  /**
   * The tensor properties a group of space allows, in the order of the properties of its kind.
   *
   * @throws a `RangeError` for a group of the line or the plane.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('6mm').standardSetting().cartesianGroup().allowedProperties(); // => ['Pyroelectric', 'Piezoelectric']
   * ```
   */
  allowedProperties(this: CartesianGroup<undefined>): readonly TensorProperty[];
  allowedProperties(this: CartesianGroup<boolean>): readonly MagneticTensorProperty[];
  allowedProperties(this: CartesianGroup<boolean | undefined>): readonly TensorProperty[] | readonly MagneticTensorProperty[];
  allowedProperties(): readonly (TensorProperty | MagneticTensorProperty)[] {
    return Object.freeze(call(() => this.#held.allowed_properties()) as (TensorProperty | MagneticTensorProperty)[]);
  }

  /**
   * The site symmetry of a Cartesian direction (any non-zero vector, a face normal): of the
   * symmetry elements of the group made exact whose distance to the unit vector is below the
   * tolerance, the one fixed by the most elements, the direction set onto it. Time reversal does
   * not move a direction.
   *
   * @throws TypeError where the direction is no array of numbers or the tolerance no number; a
   * `RangeError` for a direction of another dimension; a {@link SymcrysError} of the kind
   * `ZeroVector` for the zero vector, `NotFinite` for a component that is not finite,
   * `InvalidTolerance` for a tolerance that cannot hold, `ToleranceBelowDeviation` for a
   * tolerance below the deviation of the caller's operations.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * // 10⁻⁶ from the twofold axis along z of mmm.
   * const site = CrystalClass.of('mmm').standardSetting().cartesianGroup().siteSymmetry([1e-6, 0, 1]);
   * [site.operations.length, site.multiplicity, site.site]; // => [4, 2, [0, 0, 1]]
   * ```
   */
  siteSymmetry(
    direction: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): SiteSymmetry<readonly number[], CartesianOp<T>> {
    const operation = 'CartesianGroup.siteSymmetry';
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    const input = Input.of(operation, (w) => w.numbers(direction, 'the direction'));
    return cartesianSiteSymmetryOf(
      call(() => this.#held.site_symmetry(input, tolerance)),
    ) as SiteSymmetry<readonly number[], CartesianOp<T>>;
  }

  /**
   * The orbit of a Cartesian direction: one entry per image, the given direction, set onto its
   * symmetry element within the tolerance and made a unit vector, first, each with the operations
   * of the group made exact that map it onto the entry.
   *
   * @throws The errors of {@link CartesianGroup.siteSymmetry}.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * // The six directions of the cube faces of m-3m.
   * CrystalClass.of('m-3m').standardSetting().cartesianGroup().orbit([0, 0, 2]).map((e) => e.image); // => [[0, 0, 1], [0, 0, -1], [1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0]]
   * ```
   */
  orbit(direction: readonly number[], options?: { readonly tolerance?: number | undefined }): readonly OrbitEntry<readonly number[]>[] {
    const operation = 'CartesianGroup.orbit';
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    const input = Input.of(operation, (w) => w.numbers(direction, 'the direction'));
    return orbitOf('float', call(() => this.#held.orbit(input, tolerance))) as readonly OrbitEntry<readonly number[]>[];
  }

  /**
   * The JSON form: the operations as the caller gave them, and the tolerance the group was made
   * within ({@link CartesianGroup.tolerance}), which {@link CartesianGroup.fromJSON} reads; the
   * group of a setting writes the Cartesian operations of the setting and its tolerance.
   *
   * @example
   * ```ts
   * import { CartesianGroup, CartesianOp } from 'symcrys';
   *
   * JSON.stringify(new CartesianGroup([new CartesianOp([[-1]])], { tolerance: 0.001 })); // => '{"operations":[{"matrix":[[-1]]}],"tolerance":0.001}'
   * JSON.stringify(new CartesianGroup([new CartesianOp([[-1]])])); // => '{"operations":[{"matrix":[[-1]]}],"tolerance":0.00001}'
   * ```
   */
  toJSON(): { operations: readonly CartesianOp<T>[]; tolerance: number } {
    return { operations: this.operations(), tolerance: this.tolerance() };
  }
}

/** The Cartesian group the native module holds (`HeldCartesianGroup`), the result of a call of
 * the crate, taken as `unknown`, so that the declarations name no type of the native module. */
export function cartesianGroupOf(held: unknown): CartesianGroup {
  return given(CartesianGroup, held as HeldCartesianGroup);
}

/** The point group identified of a result of the crate, or `undefined` for none: its family, the
 * ordinal of its key, the number of its setting where it has one, the orientation and the
 * correspondence. */
export function cartesianIdentifiedOf(data: Float64Array): CartesianIdentified<PointGroupKey> | undefined {
  return Flat.read(data, (r) =>
    r.option((t) => {
      const key = keyOf(t.text(), t.number()) as PointGroupKey;
      const setting = t.option((u) => u.number());
      const orientation = t.rows();
      return given(
        CartesianIdentified,
        key,
        setting === undefined ? undefined : settingOf(key, setting),
        orientation,
        t.numbers(),
      ) as CartesianIdentified<PointGroupKey>;
    }),
  );
}

/**
 * A point group of the catalogue identified from Cartesian operations: its key, the setting whose
 * operations the operations equal in the Cartesian frame of the crate, the orientation that
 * turns the standard setting onto them, and the correspondence of the operations. `K` is the type
 * of the key. A result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.CartesianIdentified.html |
 * CartesianIdentified} of the crate.
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * // The direction [111] of m-3m has the site symmetry 3m (ITA 2016 Table 3.2.3.2, p. 769).
 * const site = CrystalClass.of('m-3m').standardSetting().cartesianGroup().siteSymmetry([1, 1, 1]);
 * site.pointGroup()?.key().toString(); // => '3m'
 * ```
 */
export class CartesianIdentified<K extends PointGroupKey> {
  readonly #key: K;
  readonly #setting: Setting<K> | undefined;
  readonly #orientation: readonly (readonly number[])[];
  readonly #correspondence: readonly number[];

  private constructor(
    token: typeof GIVEN,
    key: K,
    setting: Setting<K> | undefined,
    orientation: readonly (readonly number[])[],
    correspondence: readonly number[],
  ) {
    if (token !== GIVEN) {
      throw new TypeError(
        'CartesianIdentified: a group is identified by the crate, as pointGroup() of a CartesianGroup ' +
          'or of the site symmetry of a Cartesian direction',
      );
    }
    this.#key = key;
    this.#setting = setting;
    this.#orientation = orientation;
    this.#correspondence = correspondence;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link CartesianIdentified.toJSON} writes, `{ key, setting?,
   * orientation, correspondence }`, in the family `type`: the key and the setting as their JSON
   * forms, the orientation as its rows.
   *
   * @throws TypeError where `type` is no class of keys of point groups or `json` no object of the
   * fields of their types; a `RangeError` for an orientation that is not square of the dimension of
   * the family or has an entry that is not finite, a setting of another key, a correspondence
   * without an entry, of an index of no operation of the standard setting or of operations that
   * generate another group; a {@link SymcrysError} of the kind `Overflow` for an index beyond ±(2⁵³
   * − 1); the errors of the `fromJSON` of the key and of {@link Setting.fromJSON}.
   * @example
   * ```ts
   * import { CartesianIdentified, CrystalClass } from 'symcrys';
   *
   * const found = CrystalClass.of('4mm').standardSetting().cartesianGroup().pointGroup();
   * CartesianIdentified.fromJSON(CrystalClass, JSON.parse(JSON.stringify(found))).equals(found!); // => true
   * ```
   */
  static fromJSON<K extends PointGroupKey>(type: { readonly prototype: K }, json: unknown): CartesianIdentified<K> {
    const operation = 'CartesianIdentified.fromJSON';
    return within(operation, () => {
      const family = familyOfType(type, POINT_FAMILIES, operation);
      const fields = jsonObject(
        json,
        'CartesianIdentified',
        '{ key, setting?, orientation, correspondence }',
        operation,
      );
      const { key, setting } = keyAndSetting<K>(type, family, fields, operation);
      const dimension = DIMENSIONS[family];
      const orientation = jsonRows(fields['orientation'], 'orientation', operation);
      jsonOfDimension(orientation.length, 'orientation', dimension, 'the family', operation);
      orientation.forEach((row, i) =>
        jsonOfDimension(row.length, `row ${i} of orientation`, dimension, 'the family', operation),
      );
      const correspondence = generatorsOf(fields['correspondence'], key, operation);
      return given(CartesianIdentified, key, setting, orientation, correspondence) as CartesianIdentified<K>;
    });
  }

  /**
   * The point group of the catalogue.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').standardSetting().cartesianGroup().pointGroup()?.key().toString(); // => 'm'
   * ```
   */
  key(): K {
    return this.#key;
  }

  /**
   * The setting whose operations the operations identified equal in the Cartesian frame of the
   * crate; `undefined` for the group in another orientation.
   *
   * @example
   * ```ts
   * import { CartesianGroup, CartesianOp } from 'symcrys';
   *
   * // The reflection across the line at 30° from x: m, in no orientation of a setting.
   * const c = Math.cos(Math.PI / 3);
   * const s = Math.sin(Math.PI / 3);
   * new CartesianGroup([new CartesianOp([[c, s], [s, -c]])]).pointGroup()?.setting(); // => undefined
   * ```
   */
  setting(): Setting<K> | undefined {
    return this.#setting;
  }

  /**
   * An orthogonal matrix R, of determinant 1, that turns the standard setting onto the caller's
   * frame: each operation of the group made exact is R·C·Rᵀ for an operation C of the standard
   * setting's Cartesian operations; unique only up to an element of the normaliser of the group.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('2/m').standardSetting().cartesianGroup().pointGroup()?.orientation(); // => [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
   * ```
   */
  orientation(): readonly (readonly number[])[] {
    return this.#orientation;
  }

  /**
   * For each operation of the caller, in its order, the 0-based index of the operation of the
   * standard setting that the orientation turns onto it.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('2/m').standardSetting().cartesianGroup().pointGroup()?.correspondence(); // => [0, 1, 2, 3]
   * ```
   */
  correspondence(): readonly number[] {
    return this.#correspondence;
  }

  /**
   * The JSON form: the key and the setting as their JSON forms, the orientation and the
   * correspondence, which {@link CartesianIdentified.fromJSON} reads in the family of the key.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * JSON.stringify(LinePointGroup.of('m').standardSetting().cartesianGroup().pointGroup()); // => '{"key":"m","setting":"m","orientation":[[1]],"correspondence":[0,1]}'
   * ```
   */
  toJSON(): {
    key: K;
    setting?: Setting<K>;
    orientation: readonly (readonly number[])[];
    correspondence: readonly number[];
  } {
    return {
      key: this.#key,
      ...optional('setting', this.#setting),
      orientation: this.#orientation,
      correspondence: this.#correspondence,
    };
  }

  /**
   * Whether the two are the same identification, field by field; groups of different families
   * never are.
   *
   * @throws TypeError where `other` is no `CartesianIdentified`.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * const a = CrystalClass.of('m-3m').standardSetting().cartesianGroup().pointGroup();
   * const b = CrystalClass.of('432').standardSetting().cartesianGroup().pointGroup();
   * a?.equals(a); // => true
   * a?.equals(b!); // => false
   * ```
   */
  equals(other: CartesianIdentified<PointGroupKey>): boolean {
    const o = instance(other, CartesianIdentified, 'other', 'CartesianIdentified.equals') as CartesianIdentified<PointGroupKey>;
    return (
      familyOf(o.#key) === familyOf(this.#key) &&
      o.#key === this.#key &&
      sameOptional(this.#setting, o.#setting, (a, b) => a.equals(b)) &&
      sameNumbers(this.#orientation, o.#orientation) &&
      sameNumbers(this.#correspondence, o.#correspondence)
    );
  }
}

/** The key and the setting of the JSON form of an identification in the family of `type`, which
 * `operation` reads: a `RangeError` for a setting of another key. */
export function keyAndSetting<K extends PointGroupKey | AffineGroupKey>(
  type: { readonly prototype: K },
  family: Family,
  fields: Record<string, unknown>,
  operation: string,
): { key: K; setting: Setting<K> | undefined } {
  const key = jsonPart(fields['key'], 'key', operation, (k) =>
    keyOf(family, call(() => native.key_of_result_from_json(family, k))),
  ) as K;
  const setting = jsonOptional(fields['setting'], (s) =>
    jsonPart(s, 'setting', operation, (json) => Setting.fromJSON(type, json)),
  );
  if (setting !== undefined && setting.key() !== key) {
    throw new RangeError(
      `${operation}: setting, ${String(setting)}, is one of ${String(setting.key())}, not of key, ${String(key)}`,
    );
  }
  return { key, setting };
}

/** The change of the JSON form of an identification in `family`, `value`, that `operation` reads,
 * of the dimension of the family: a `RangeError` for another, in the one text of every reader for
 * parts of different dimensions (`jsonOfDimension`). Every reader of an identification with a
 * change reads it here. */
export function changeOfFamily(value: unknown, family: Family, operation: string): CoordinateChange {
  const change = jsonPart(value, 'changeFromStandard', operation, CoordinateChange.fromJSON);
  jsonOfDimension(change.linearPart().length, 'changeFromStandard', DIMENSIONS[family], 'the family', operation);
  return change;
}

/** The correspondence of a JSON form of a group identified that `operation` reads, for each
 * operation of the group the index of one of the standard setting of `key`: a `TypeError` for a
 * value that is no list of integers, a `RangeError` for an index of no operation, another number
 * than that of the operations, or an operation without an index. A point group and a group with
 * translations are identified by all their operations, a Cartesian group by those of the caller
 * ({@link generatorsOf}). */
export function correspondenceOf(value: unknown, key: PointGroupKey | AffineGroupKey, operation: string): readonly number[] {
  // Typed as those of a crystal class, as the overloads type them per family.
  const order = (key.standardSetting() as Setting<CrystalClass>).operations().length;
  const correspondence = jsonIndices(value, 'correspondence', order, operation);
  if (correspondence.length !== order) {
    throw new RangeError(
      `${operation}: correspondence holds one index per operation of ${String(key)}, ${order}, not ${correspondence.length}`,
    );
  }
  jsonOnto(correspondence, order, String(key), operation);
  return correspondence;
}

/** The correspondence of a JSON form of a `CartesianIdentified` that `operation` reads: for each
 * operation of the caller, any that generate the group, the index of an operation of the standard
 * setting of `key`: a `TypeError` for a value that is no list of integers, a `RangeError` for an
 * empty list, an index of no operation or operations that generate another group, which the crate
 * is asked. */
function generatorsOf(value: unknown, key: PointGroupKey, operation: string): readonly number[] {
  // Typed as the operations without time reversal, as the overloads type them per kind.
  const operations = (key.standardSetting() as Setting<CrystalClass>).cartesianOperations();
  const correspondence = jsonFilled(
    jsonIndices(value, 'correspondence', operations.length, operation),
    'correspondence',
    operation,
  );
  const generated = new CartesianGroup(correspondence.map((i) => operations[i] as CartesianOp)).pointGroup()?.key();
  if (generated !== key) {
    throw new RangeError(
      `${operation}: correspondence holds operations that generate ${String(key)}, not ${String(generated)}`,
    );
  }
  return correspondence;
}

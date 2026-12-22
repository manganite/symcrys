// The class `SymOp` (`crates/MAPPING.md`, "Operations", rule G, decision 4): a symmetry operation
// (W, w) in a lattice basis, an immutable value of its linear part, its translation part (of an
// affine operation) and its time reversal (of an operation of a magnetic group), which it passes
// to the native module with each question. Every value is made, read, written, compared and
// answered by the crate.

import * as native from '../pkg/symcrys_wasm.js';
import { entriesOf, options as optionsOf } from './arguments.js';
import { CoordinateChange, changeInput } from './change.js';
import { affineDescriptionOf } from './descriptions.js';
import type { AffineOperationDescription } from './descriptions.js';
import { call } from './errors.js';
import { Flat, Input } from './flat.js';
import { Hkl, Uvw } from './indices.js';
import type { Rational } from './rational.js';
import { GIVEN, describe, given, instance, jsonObject, optional } from './values.js';
import { imageOf, pointInput, vectorInput } from './vectors.js';

// The layer's own name: a published declaration writes the type out (`crates/MAPPING.md`,
// decision 24).
/** Any operation: of any kind of time reversal and translation part. */
type AnyOp = SymOp<boolean | undefined, readonly Rational[] | undefined>;

// The functions that make the values of the parts the crate gave take them as `unknown`, so that
// the declarations of the package name no type of the native module.

/** The fields of an operation as the crate gave them: the rows of its linear part, its
 * translation part and its time reversal, frozen. */
type OperationFields = readonly [
  readonly (readonly number[])[],
  readonly Rational[] | undefined,
  boolean | undefined,
];

/** The fields of the operation that the crate wrote next. */
function operationFields(r: Flat): OperationFields {
  const linear = r.rows();
  const translation = r.option((t) => t.rationals());
  return [linear, translation, r.option((t) => t.boolean())];
}

/** The operation that the crate wrote next. */
export function readOperation(r: Flat): AnyOp {
  return given(SymOp, operationFields(r)) as AnyOp;
}

/** The operations of a result of the crate, a list of operations. */
export function operationsOf(data: Float64Array): readonly AnyOp[] {
  return Flat.read(data, (r) => r.list(readOperation));
}

/** The operation of a result of the crate. */
export function operationOf(data: Float64Array): AnyOp {
  return Flat.read(data, readOperation);
}

/**
 * Writes an operation of its parts, named `name`, as the native module reads it (`Given` of
 * `src/operations.rs`): the rows of its linear part, its translation part and its time reversal,
 * each an option; the translation part of `Rational`s that a caller passes, or of the rationals
 * of a JSON form (`rationalForms`).
 */
function writeOperation(
  w: Input,
  linear: unknown,
  translation: unknown,
  timeReversal: unknown,
  name: string,
): void {
  w.rows(linear, `the linear part of ${name}`, 'integers');
  w.option(translation, (w, t) => w.rationals(t, `the translation part of ${name}`));
  w.option(timeReversal, (w, t) => w.boolean(t, `the time reversal of ${name}`));
}

/** Writes the operation `op`, named `name`. */
export function writeOp(w: Input, op: AnyOp, name: string): void {
  writeOperation(w, op.linearPart(), op.translationPart(), op.timeReversal(), name);
}

/** The input of the operation `op`, named `name`, an argument of `operation`. */
function operationInput(op: AnyOp, name: string, operation: string): Float64Array {
  return Input.of(operation, (w) => writeOp(w, op, name));
}

/** The input of the operations `ops`, named `name`, an argument of `operation`: their list. */
export function operationsInput(ops: readonly AnyOp[], name: string, operation: string): Float64Array {
  return Input.of(operation, (w) => w.list(ops, name, writeOp, 'operation'));
}

/** The list of operations `name` that a caller passes to `operation`, as the native module reads
 * it: a `TypeError` for a value that is no array or an entry that is no `SymOp`. */
export function operationsArgument(value: unknown, name: string, operation: string): Float64Array {
  if (!Array.isArray(value)) {
    throw new TypeError(`${operation}: ${name} must be an array of SymOps, not ${describe(value)}`);
  }
  const ops = entriesOf(value).map((op, i) => instance(op, SymOp, `operation ${i} of ${name}`, operation) as AnyOp);
  return operationsInput(ops, name, operation);
}

/** The argument `name` of `operation` that is to be a `SymOp`. */
function operationArgument(value: unknown, name: string, operation: string): AnyOp {
  return instance(value, SymOp, name, operation) as AnyOp;
}

/** The time reversal of the options of the constructor of `operation`: `undefined` for none. */
function timeReversalOption(value: unknown, operation: string): unknown {
  return optionsOf(value as { timeReversal?: unknown } | undefined, operation, ['timeReversal']).timeReversal;
}

/**
 * A symmetry operation (W, w) of one, two or three dimensions in a lattice basis: W an integer
 * matrix of determinant ±1, w the translation part of an affine operation (`undefined` for a
 * point operation), with the time reversal of an operation of a magnetic group (`undefined` for
 * an operation without time reversal). `T` is the type of the time reversal, `W` that of the
 * translation part. Immutable; written as ITA writes a general position, `-x,-y,z+1/2`, with the
 * image of the magnetic moment of an operation of a magnetic group, `-x,y,-z [u,-v,w]`.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.SymOp.html | SymOp} of the crate.
 * @example
 * ```ts
 * import { SymOp } from 'symcrys';
 *
 * const screw = SymOp.parse('-x,-y,z+1/2', { affine: true });
 * screw.linearPart(); // => [[-1, 0, 0], [0, -1, 0], [0, 0, 1]]
 * screw.translationPart().map(String); // => ['0', '0', '1/2']
 * screw.compose(screw).toString(); // => 'x,y,z+1'
 * ```
 */
export class SymOp<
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
  W extends readonly Rational[] | undefined = undefined,
> {
  readonly #linear: readonly (readonly number[])[];
  readonly #translation: W;
  readonly #timeReversal: boolean | undefined;

  /**
   * The operation (W, w), with its time reversal: a point operation without a translation part, an
   * operation of a magnetic group with the option `timeReversal`: the values given make the types
   * `W` and `T`, `T` `boolean` for `true` or `false`.
   *
   * @throws TypeError where an entry is no integer, the translation part not of `Rational`s or
   * the time reversal no boolean; a `RangeError` for a matrix that is not square of 1, 2 or 3
   * rows or a translation part of another length; a {@link SymcrysError} of the kind
   * `NotUnimodular` where W does not have determinant ±1, `Overflow` for an entry beyond
   * ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Rational, SymOp } from 'symcrys';
   *
   * const half = new Rational(1, 2);
   * new SymOp([[0, -1], [1, 0]]).toString(); // => '-y,x'
   * new SymOp([[-1, 0], [0, 1]], [half, Rational.ZERO]).toString(); // => '-x+1/2,y'
   * new SymOp([[1, 0], [0, -1]], undefined, { timeReversal: true }).toString(); // => 'x,-y [u,-v]'
   * ```
   */
  constructor(
    linear: readonly (readonly number[])[],
    translation: W | undefined,
    options: { readonly timeReversal: T } & ([T] extends [boolean | undefined] ? unknown : { readonly timeReversal: never }),
  );
  constructor(
    linear: readonly (readonly number[])[],
    translation?: W,
    options?: { readonly timeReversal?: undefined },
  );
  constructor(
    linear: readonly (readonly number[])[],
    translation: W | undefined,
    options?: ({ readonly timeReversal: T } | { readonly timeReversal?: T | undefined }) & ([T] extends [boolean | undefined] ? unknown : { readonly timeReversal: never }),
  );
  constructor(...args: unknown[]) {
    const [linear, translation, timeReversal] =
      args[0] === GIVEN
        ? (args[1] as OperationFields)
        : Flat.read(
            call(() => {
              const reversal = timeReversalOption(args[2], 'SymOp');
              return native.sym_op_new(
                Input.of('SymOp', (w) =>
                  writeOperation(w, args[0], args[1], reversal, 'the operation'),
                ),
              );
            }),
            operationFields,
          );
    this.#linear = linear;
    this.#translation = translation as W;
    this.#timeReversal = timeReversal;
    Object.freeze(this);
  }

  /**
   * The affine operation (W, w) with its time reversal, the translation part w read from numbers in
   * floating point, as other programs give the operations of a space group: each component is a
   * multiple of 1/24, exactly (0.5) or rounded to three decimals or more (0.333 and
   * 0.3333333333333333 are 1/3). Any other translation is given exactly, as a {@link Rational}, to
   * the constructor. With the option `timeReversal` an operation of a magnetic group, as in the
   * constructor.
   *
   * @throws TypeError where an entry of W is no integer, one of w no number or the time reversal no
   * boolean; a `RangeError` for a matrix that is not square of 1, 2 or 3 rows or a translation part
   * of another length; a {@link SymcrysError} of the kind `NotUnimodular` where W does not have
   * determinant ±1, `NotWrittenTranslation` for a component of w that is no such multiple,
   * `NotFinite` for one that is not finite, `Overflow` for one that does not fit.
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * SymOp.read([[0, -1, 0], [1, -1, 0], [0, 0, 1]], [0, 0, 0.333333]).toString(); // => '-y,x-y,z+1/3'
   * SymOp.read([[-1]], [0.5], { timeReversal: true }).toString(); // => '-x+1/2 [-u]'
   * ```
   */
  static read(
    linear: readonly (readonly number[])[],
    translation: readonly number[],
    options: { readonly timeReversal: boolean },
  ): AffineOp<boolean>;
  static read(
    linear: readonly (readonly number[])[],
    translation: readonly number[],
    options?: { readonly timeReversal?: undefined },
  ): AffineOp;
  static read(
    linear: readonly (readonly number[])[],
    translation: readonly number[],
    options?: { readonly timeReversal?: boolean | undefined },
  ): AffineOp<boolean | undefined>;
  static read(
    linear: readonly (readonly number[])[],
    translation: readonly number[],
    options?: { readonly timeReversal?: boolean | undefined },
  ): AffineOp<boolean | undefined> {
    const operation = 'SymOp.read';
    const timeReversal = timeReversalOption(options, operation);
    const op = Input.of(operation, (w) => {
      w.rows(linear, 'the linear part of the operation', 'integers');
      w.numbers(translation, 'the translation part of the operation');
      w.option(timeReversal, (w, t) => w.boolean(t, 'the time reversal of the operation'));
    });
    return operationOf(call(() => native.sym_op_read(op))) as AffineOp<boolean | undefined>;
  }

  /**
   * The identity of the dimension given, of the kind the options state: a point operation, with
   * `affine` the affine identity, with `magnetic` the identity of a magnetic group, which
   * does not reverse time.
   *
   * @throws TypeError where `dimension` is no integer or an option no boolean; a `RangeError`
   * for a dimension other than 1, 2 or 3.
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * SymOp.identity(3).toString(); // => 'x,y,z'
   * SymOp.identity(2, { affine: true }).translationPart().map(String); // => ['0', '0']
   * SymOp.identity(1, { magnetic: true }).toString(); // => 'x [u]'
   * SymOp.identity(1, { magnetic: true }).timeReversal(); // => false
   * ```
   */
  static identity(
    dimension: number,
    options: { readonly affine: true; readonly magnetic: true },
  ): AffineOp<boolean>;
  static identity(
    dimension: number,
    options: { readonly affine: true; readonly magnetic?: false | undefined },
  ): AffineOp;
  static identity(
    dimension: number,
    options: { readonly affine: true; readonly magnetic?: boolean | undefined },
  ): AffineOp<boolean | undefined>;
  static identity(
    dimension: number,
    options: { readonly affine?: false | undefined; readonly magnetic: true },
  ): PointOp<boolean>;
  static identity(
    dimension: number,
    options?: { readonly affine?: false | undefined; readonly magnetic?: false | undefined },
  ): PointOp;
  static identity(
    dimension: number,
    options: { readonly affine?: false | undefined; readonly magnetic?: boolean | undefined },
  ): PointOp<boolean | undefined>;
  static identity(
    dimension: number,
    options: { readonly affine?: boolean | undefined; readonly magnetic: true },
  ): SymOp<boolean, readonly Rational[] | undefined>;
  static identity(
    dimension: number,
    options: { readonly affine?: boolean | undefined; readonly magnetic?: false | undefined },
  ): SymOp<undefined, readonly Rational[] | undefined>;
  static identity(
    dimension: number,
    options?: { readonly affine?: boolean | undefined; readonly magnetic?: boolean | undefined },
  ): SymOp<boolean | undefined, readonly Rational[] | undefined>;
  static identity(
    dimension: number,
    options?: { readonly affine?: boolean | undefined; readonly magnetic?: boolean | undefined },
  ): SymOp<boolean | undefined, readonly Rational[] | undefined> {
    const { affine, magnetic } = optionsOf(options, 'SymOp.identity', ['affine', 'magnetic']);
    return operationOf(call(() => native.sym_op_identity(dimension, affine, magnetic)));
  }

  /**
   * The operation a text writes, as the crate reads it, of the kind the options state: the
   * coordinates of the image of a point, as ITA writes a general position, of 1, 2 or 3
   * dimensions, which the text gives; with `affine` an affine operation, whose coordinates
   * may have constant terms; with `magnetic` an operation of a magnetic group, its coordinates
   * followed by the image of the moment, `-x,y,-z [u,-v,w]`, or by a last entry `+1` or `-1`. An
   * overbar for a minus sign (`x̄,y,z̄`) and spaces are read, and constant terms as decimals by the
   * rule of {@link SymOp.read} (`z+0.333` is `z+1/3`). A text of another kind is refused,
   * as the crate refuses it: one with a moment or a last entry ±1 without `magnetic`, one without
   * them with `magnetic`, one with constant terms without `affine`.
   *
   * @throws TypeError where `text` is no string or an option no boolean; a {@link SymcrysError}
   * of the kind `Parse` for a text of no operation of the kind, `DivisionByZero` for a denominator
   * of 0 (`x+1/0`), `Overflow` for a number that does not fit, `NotUnimodular` for a linear part
   * that does not have determinant ±1.
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * SymOp.parse('-y,x,z').linearPart(); // => [[0, -1, 0], [1, 0, 0], [0, 0, 1]]
   * SymOp.parse('x̄, y, z̄ [u, v̄, w]', { magnetic: true }).timeReversal(); // => true
   * SymOp.parse('-x,y,-z,-1', { magnetic: true }).toString(); // => '-x,y,-z [u,-v,w]'
   * SymOp.parse('x+1/2,-y', { affine: true }).toString(); // => 'x+1/2,-y'
   * SymOp.parse('x+0.5,-y', { affine: true }).toString(); // => 'x+1/2,-y'
   * SymOp.parse('-x,y+1/2', { affine: true }).describe().kind; // => 'GlideReflection'
   * ```
   */
  static parse(
    text: string,
    options: { readonly affine: true; readonly magnetic: true },
  ): AffineOp<boolean>;
  static parse(
    text: string,
    options: { readonly affine: true; readonly magnetic?: false | undefined },
  ): AffineOp;
  static parse(
    text: string,
    options: { readonly affine: true; readonly magnetic?: boolean | undefined },
  ): AffineOp<boolean | undefined>;
  static parse(
    text: string,
    options: { readonly affine?: false | undefined; readonly magnetic: true },
  ): PointOp<boolean>;
  static parse(
    text: string,
    options?: { readonly affine?: false | undefined; readonly magnetic?: false | undefined },
  ): PointOp;
  static parse(
    text: string,
    options: { readonly affine?: false | undefined; readonly magnetic?: boolean | undefined },
  ): PointOp<boolean | undefined>;
  static parse(
    text: string,
    options: { readonly affine?: boolean | undefined; readonly magnetic: true },
  ): SymOp<boolean, readonly Rational[] | undefined>;
  static parse(
    text: string,
    options: { readonly affine?: boolean | undefined; readonly magnetic?: false | undefined },
  ): SymOp<undefined, readonly Rational[] | undefined>;
  static parse(
    text: string,
    options?: { readonly affine?: boolean | undefined; readonly magnetic?: boolean | undefined },
  ): SymOp<boolean | undefined, readonly Rational[] | undefined>;
  static parse(
    text: string,
    options?: { readonly affine?: boolean | undefined; readonly magnetic?: boolean | undefined },
  ): SymOp<boolean | undefined, readonly Rational[] | undefined> {
    const { affine, magnetic } = optionsOf(options, 'SymOp.parse', ['affine', 'magnetic']);
    return operationOf(call(() => native.sym_op_parse(text, affine, magnetic)));
  }

  /**
   * Reads the JSON form that {@link SymOp.toJSON} writes, `{ linear, translation?,
   * timeReversal? }`, as the constructor reads its arguments.
   *
   * @throws TypeError where `json` is no object of the parts of an operation; the errors of the
   * constructor.
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * SymOp.fromJSON(JSON.parse('{"linear":[[0,1],[1,0]]}')).toString(); // => 'y,x'
   * ```
   */
  static fromJSON(json: unknown): SymOp<boolean | undefined, readonly Rational[] | undefined> {
    const operation = 'SymOp.fromJSON';
    const fields = jsonObject(json, 'SymOp', '{ linear, translation?, timeReversal? }', operation);
    const input = Input.of(operation, (w) => {
      w.rows(fields['linear'], 'linear', 'integers');
      w.option(fields['translation'], (w, t) => w.entries(t, 'translation', 'rationalForms'));
      w.option(fields['timeReversal'], (w, t) => w.boolean(t, 'timeReversal'));
    });
    return operationOf(call(() => native.sym_op_from_json(input)));
  }

  /**
   * The linear part W, its rows.
   *
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * SymOp.parse('-x').linearPart(); // => [[-1]]
   * ```
   */
  linearPart(): readonly (readonly number[])[] {
    return this.#linear;
  }

  /**
   * The translation part w of an affine operation; `undefined` for a point operation.
   *
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * SymOp.parse('-x+1/2', { affine: true }).translationPart().map(String); // => ['1/2']
   * SymOp.parse('-x').translationPart(); // => undefined
   * ```
   */
  translationPart(): W {
    return this.#translation;
  }

  /**
   * The time reversal of an operation of a magnetic group, whether it reverses time; `undefined`
   * for an operation without a time-reversal part.
   *
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * SymOp.parse('-x,-y,z,-1', { magnetic: true }).timeReversal(); // => true
   * SymOp.parse('-x,-y,z').timeReversal(); // => undefined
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
   * import { SymOp } from 'symcrys';
   *
   * SymOp.parse('x,y,-z [-u,-v,w]', { magnetic: true }).hasTimeReversal(); // => false
   * SymOp.parse('x,y,-z [u,v,-w]', { magnetic: true }).hasTimeReversal(); // => true
   * ```
   */
  hasTimeReversal(): boolean {
    return call(() => native.sym_op_has_time_reversal(this.#input('SymOp.hasTimeReversal')));
  }

  /**
   * The product: this operation after `other`, (W₁, w₁)(W₂, w₂) = (W₁W₂, W₁w₂ + w₁), with the
   * product of their time reversals.
   *
   * @throws TypeError where `other` is no `SymOp` or one of another kind; a `RangeError` for one
   * of another dimension; a {@link SymcrysError} of the kind `Overflow` where an entry does not
   * fit.
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * const four = SymOp.parse('-y,x,z');
   * four.compose(four).toString(); // => '-x,-y,z'
   * ```
   */
  compose(other: SymOp<T, W>): SymOp<T, W> {
    const operation = 'SymOp.compose';
    const o = operationArgument(other, 'other', operation);
    return operationOf(
      call(() => native.sym_op_compose(this.#input(operation), operationInput(o, 'the other operation', operation))),
    ) as SymOp<T, W>;
  }

  /**
   * The inverse (W⁻¹, −W⁻¹w), with the same time reversal.
   *
   * @throws a {@link SymcrysError} of the kind `Overflow` where an entry does not fit.
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * SymOp.parse('-y,x,z').inverse().toString(); // => 'y,-x,z'
   * ```
   */
  inverse(): SymOp<T, W> {
    return operationOf(call(() => native.sym_op_inverse(this.#input('SymOp.inverse')))) as SymOp<T, W>;
  }

  /**
   * The image Wx + w of a point: exact for an array of `Rational`s, in floating point for an
   * array of numbers.
   *
   * @throws TypeError where the point is no array of `Rational`s or of numbers, or a mix; a
   * `RangeError` for a point of another dimension; a {@link SymcrysError} of the kind `Overflow`
   * where an exact coordinate does not fit, `NotFinite` for a coordinate that is not finite,
   * `OutOfRange` where one in floating point exceeds the range of a number.
   * @example
   * ```ts
   * import { Rational, SymOp } from 'symcrys';
   *
   * const op = SymOp.parse('-y,x-y,z');
   * op.point([new Rational(1, 3), new Rational(2, 3), Rational.ZERO]).map(String); // => ['-2/3', '-1/3', '0']
   * op.point([0.5, 0.25, 1]); // => [-0.25, 0.25, 1]
   * ```
   */
  point(x: readonly Rational[]): readonly Rational[];
  point(x: readonly number[]): readonly number[];
  point(x: readonly Rational[] | readonly number[]): readonly Rational[] | readonly number[] {
    const operation = 'SymOp.point';
    const [kind, point] = pointInput(x, operation);
    return imageOf(kind, call(() => native.sym_op_point(this.#input(operation), kind, point)));
  }

  /**
   * The image W·[uvw] of a lattice direction.
   *
   * @throws TypeError where `uvw` is no `Uvw`; a `RangeError` for a direction of another
   * dimension; a {@link SymcrysError} of the kind `Overflow` where an index does not fit.
   * @example
   * ```ts
   * import { SymOp, Uvw } from 'symcrys';
   *
   * SymOp.parse('-y,x,z').direction(new Uvw(1, 1, 0)).toString(); // => '[-110]'
   * ```
   */
  direction(uvw: Uvw): Uvw {
    const operation = 'SymOp.direction';
    const d = instance(uvw, Uvw, 'uvw', operation);
    const indices = vectorInput('indices', d.indices, 'the indices of the direction', operation);
    return given(
      Uvw,
      Flat.read(call(() => native.sym_op_direction(this.#input(operation), indices)), (r) => r.numbers()),
    );
  }

  /**
   * The image of a face (hkl), whose normal transforms with W⁻ᵀ.
   *
   * @throws TypeError where `hkl` is no `Hkl`; a `RangeError` for a face of another dimension;
   * a {@link SymcrysError} of the kind `Overflow` where an index does not fit.
   * @example
   * ```ts
   * import { Hkl, SymOp } from 'symcrys';
   *
   * SymOp.parse('-y,x-y,z').face(new Hkl(1, 0, 0)).toString(); // => '(-110)'
   * ```
   */
  face(hkl: Hkl): Hkl {
    const operation = 'SymOp.face';
    const f = instance(hkl, Hkl, 'hkl', operation);
    const indices = vectorInput('indices', f.indices, 'the indices of the face', operation);
    return given(
      Hkl,
      Flat.read(call(() => native.sym_op_face(this.#input(operation), indices)), (r) => r.numbers()),
    );
  }

  /**
   * The operation in the coordinates of a change (P, p) (ITA 2016 § 1.5.2.3, p. 84): W′ =
   * P⁻¹WP, of an affine operation w′ = P⁻¹(w + (W − I)p); a point operation only under a change
   * of basis, without a shift of origin.
   *
   * @throws TypeError where `change` is no `CoordinateChange`; a `RangeError` for a change of
   * another dimension; a {@link SymcrysError} of the kind `NotChangeOfBasis` for a point
   * operation and a change with a shift, `InvalidInput` where W′ is no integer matrix,
   * `Overflow` where an entry does not fit.
   * @example
   * ```ts
   * import { CoordinateChange, Rational, SymOp } from 'symcrys';
   *
   * const [zero, one] = [Rational.ZERO, Rational.ONE];
   * const swap = CoordinateChange.fromLinear([[zero, one], [one, zero]]);
   * SymOp.parse('-x,y').transformed(swap).toString(); // => 'x,-y'
   * ```
   */
  transformed(change: CoordinateChange): SymOp<T, W> {
    const operation = 'SymOp.transformed';
    const c = instance(change, CoordinateChange, 'change', operation);
    return operationOf(
      call(() => native.sym_op_transformed(this.#input(operation), changeInput(c, operation))),
    ) as SymOp<T, W>;
  }

  /**
   * The description of an affine operation without time reversal as ITA describes it under
   * "Symmetry operations" (ITA 2016 § 2.1.3.9, pp. 160–161), without a setting: its kind, the
   * description of its linear part, with its own axis or normal, the location of its symmetry
   * element as it is given (not of another member of its coset modulo the lattice), its
   * intrinsic translation and the inversion point of a rotoinversion.
   *
   * @throws TypeError for a point operation or one with time reversal; a {@link SymcrysError} of
   * the kind `InvalidInput` where W is no operation of a crystallographic point group, `Overflow`
   * where a part of the description does not fit.
   * @example
   * ```ts
   * import { Rational, SymOp } from 'symcrys';
   *
   * // The glide reflection of pg, shifted by one cell along a, -x+1,y+1/2: its line is x = 1/2.
   * const d = new SymOp([[-1, 0], [0, 1]], [Rational.ONE, new Rational(1, 2)]).describe();
   * [d.kind, String(d.location)]; // => ['GlideReflection', '1/2,y']
   * ```
   */
  describe(this: AffineOp): AffineOperationDescription {
    // The native module refuses an operation of another kind, as it knows the kind of the parts.
    return affineDescriptionOf(call(() => native.sym_op_describe(this.#input('SymOp.describe'))));
  }

  /**
   * The text form, as ITA writes a general position, the image of the moment after the
   * coordinates for an operation of a magnetic group, which {@link SymOp.parse} reads with the
   * options of the kind of the operation.
   *
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * SymOp.parse('-x , y , -z , -1', { magnetic: true }).toString(); // => '-x,y,-z [u,-v,w]'
   * ```
   */
  toString(): string {
    return call(() => native.sym_op_to_string(this.#input('SymOp.toString')));
  }

  /**
   * The JSON form, the linear part, and the translation part and the time reversal where the
   * operation has them, which {@link SymOp.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * JSON.stringify(SymOp.parse('-x,y,z+1/2', { affine: true })); // => '{"linear":[[-1,0,0],[0,1,0],[0,0,1]],"translation":[{"numerator":0,"denominator":1},{"numerator":0,"denominator":1},{"numerator":1,"denominator":2}]}'
   * ```
   */
  toJSON(): {
    linear: readonly (readonly number[])[];
    translation?: readonly Rational[];
    timeReversal?: boolean;
  } {
    return {
      linear: this.#linear,
      ...optional<'translation', readonly Rational[]>('translation', this.#translation),
      ...optional('timeReversal', this.#timeReversal),
    };
  }

  /**
   * Whether the two are the same operation; operations of different dimensions or kinds never
   * are.
   *
   * @throws TypeError where `other` is no `SymOp`.
   * @example
   * ```ts
   * import { SymOp } from 'symcrys';
   *
   * SymOp.parse('-y,x').equals(SymOp.parse('x,y').compose(SymOp.parse('-y,x'))); // => true
   * SymOp.parse('x').equals(SymOp.parse('x', { affine: true })); // => false
   * ```
   */
  equals(other: SymOp<boolean | undefined, readonly Rational[] | undefined>): boolean {
    const operation = 'SymOp.equals';
    const o = operationArgument(other, 'other', operation);
    return call(() => native.sym_op_equals(this.#input(operation), operationInput(o, 'the other operation', operation)));
  }

  /** The input of the operation, an argument of `operation`. */
  #input(operation: string): Float64Array {
    return operationInput(this as AnyOp, 'the operation', operation);
  }
}

/**
 * A point operation: a linear part, without a translation part, with the time reversal `T`,
 * `undefined` for an operation without time reversal, `boolean` for one of a magnetic group.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/type.PointOp.html | PointOp} of the crate.
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 * import type { PointOp } from 'symcrys';
 *
 * const ops: readonly PointOp[] = CrystalClass.of('2/m').standardSetting().operations();
 * ops.map(String); // => ['x,y,z', '-x,y,-z', '-x,-y,-z', 'x,-y,z']
 * ```
 */
export type PointOp<T extends boolean | undefined = undefined> = SymOp<T, undefined>;

/**
 * An affine operation: a linear part and a rational translation part, with the time reversal
 * `T`, `undefined` for an operation without time reversal, `boolean` for one of a magnetic group.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/type.AffineOp.html | AffineOp} of the crate.
 * @example
 * ```ts
 * import { SymOp } from 'symcrys';
 * import type { AffineOp } from 'symcrys';
 *
 * const identity: AffineOp = SymOp.identity(2, { affine: true });
 * identity.toString(); // => 'x,y'
 * ```
 */
export type AffineOp<T extends boolean | undefined = undefined> = SymOp<T, readonly Rational[]>;

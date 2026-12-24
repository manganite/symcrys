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
import { GIVEN, given, instance, jsonObject, optional, typed } from './values.js';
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
  const ops = entriesOf(typed(value, 'array', name, operation)).map((op, i) => instance(op, SymOp, `operation ${i} of ${name}`, operation) as AnyOp);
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
 * A symmetry operation (W, w) in the basis of a lattice, which carries the point x to Wx + w.
 *
 * The linear part W is an integer matrix of determinant 1 or −1, the translation part w a column of
 * fractions. An operation of a point group ({@link PointOp}) has no translation part; one of a
 * group with translations ({@link AffineOp}) always has one, also where it is zero. An operation of
 * a magnetic group also states whether it is combined with time reversal. Products are exact, and
 * so are the images of directions, faces and points in fractions.
 *
 * `T` is the type of the time reversal, `undefined` or `boolean`, `W` that of the translation part,
 * `undefined` or an array of {@link Rational}. Immutable.
 *
 * An operation is written and read as a general position, the coordinates of the image of the point
 * x, y, z: `-x,-y,z+1/2`. That of a magnetic group adds the image of the magnetic moment, in whose
 * signs time reversal shows: `-x,y,-z [u,-v,w]` for 2′ along b.
 *
 * Guide: {@link https://manganite.github.io/symcrys/operations.html#operations | Operations}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#text-form-of-operations | Text form of operations}.
 *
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
  // `undefined`, makes `undefined`; options or a time reversal that may be absent make
  // `boolean | undefined`, where TypeScript can infer the `undefined`: from the property required of
  // the union, taking the options value as the optional one, and from `Extract` where the options may
  // be absent. It has none to infer from other options, such as `flag ? { timeReversal: true } : {}`
  // in the call or, for a caller with `exactOptionalPropertyTypes`, options declared
  // `{ timeReversal?: boolean }`: the last signature takes them where the caller states the kind
  // `boolean | undefined`.
  //
  // Each signature by which a part may be absent takes no matrix (`never`) where the caller states a
  // kind that has it, by a type argument or by the type of the variable: TypeScript would otherwise
  // take the kind from there. A type other than a boolean is refused by the last part of the options.
  T = undefined,
  W extends readonly Rational[] | undefined = undefined,
> {
  readonly #linear: readonly (readonly number[])[];
  readonly #translation: W;
  readonly #timeReversal: boolean | undefined;

  /**
   * The operation made of its parts, where a part that is left out does not exist: without
   * `translation` it is a point operation, without the option `timeReversal` an operation of a
   * group without time reversal. Options of which TypeScript does not see that the time reversal may
   * be absent, such as `flag ? { timeReversal: true } : {}` in the call, need the kind stated:
   * `new SymOp<boolean | undefined>(linear, undefined, options)`, with a translation part
   * `new SymOp<boolean | undefined, Rational[]>(linear, translation, options)`.
   *
   * @throws TypeError where an entry of `linear` is no integer, `translation` no array of
   * {@link Rational} or `timeReversal` no boolean; a `RangeError` for a matrix that is not square
   * of 1, 2 or 3 rows or a translation part of another length; a {@link SymcrysError} of the kind
   * `NotUnimodular` for a determinant other than 1 and −1, `Overflow` for an entry beyond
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
    translation: W,
    options: { readonly timeReversal: T } & ([T] extends [boolean | undefined] ? unknown : { readonly timeReversal: never }),
  );
  constructor(linear: readonly (readonly number[])[] & ([undefined] extends [T] ? unknown : never) & ([undefined] extends [W] ? unknown : never));
  constructor(
    linear: readonly (readonly number[])[] & ([undefined] extends [T] ? unknown : never),
    translation: W,
    options?: { readonly timeReversal?: undefined },
  );
  constructor(
    linear: readonly (readonly number[])[] & ([undefined] extends [T] ? unknown : never),
    translation: W,
    options: (({ readonly timeReversal: T } | { readonly timeReversal?: T | undefined }) & ([T] extends [boolean | undefined] ? unknown : { readonly timeReversal: never })) | Extract<T, undefined>,
  );
  constructor(
    linear: readonly (readonly number[])[] & ([boolean | undefined] extends [T] ? unknown : never),
    translation: W,
    options: { readonly timeReversal?: boolean | undefined } | undefined,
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
   * The operation of a linear part and a translation part in floating point, as other programs give
   * the operations of a space group.
   *
   * Each component of `translation` is read as a multiple of 1/24, given exactly (0.5), rounded to
   * three decimals or more, or computed in double precision: 0.333 and 0.3333333333333333 are 1/3.
   * Any other number is refused; such a translation is given as a {@link Rational} to the
   * constructor. `linear` and the option `timeReversal` are as in the constructor.
   *
   * @throws TypeError where an entry of `linear` is no integer, one of `translation` no number or
   * `timeReversal` no boolean; a `RangeError` for a matrix that is not square of 1, 2 or 3 rows or
   * a translation part of another length; a {@link SymcrysError} of the kind
   * `NotWrittenTranslation` for a component that is no such multiple, such as 0.33 or 0.1,
   * `NotFinite` for one that is not finite, `Overflow` for one that does not fit, `NotUnimodular`
   * for a determinant other than 1 and −1.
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
   * The identity of a dimension, 1, 2 or 3, without time reversal.
   *
   * It is a point operation; with the option `affine` it has a translation part, which is zero, and
   * with `magnetic` it is an operation of a magnetic group.
   *
   * @throws TypeError where `dimension` is no integer or an option no boolean; a `RangeError` for a
   * dimension other than 1, 2 and 3.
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
   * Reads an operation from the coordinates of the image of a point, as {@link SymOp.toString}
   * writes it, `x,-y,z+1/2`, and in the spellings of print and of other programs.
   *
   * The text gives the dimension, and the options say which parts are read: a point operation, with
   * `affine` an operation with a translation part, with `magnetic` one of a magnetic group. These
   * spellings are read as well, and change no value:
   *
   * - an overbar over a letter for a minus sign (`x̄+1/2,ȳ,z`), a typographic minus sign, and the
   *   terms of a coordinate in any order (`1/2-x`);
   * - white space, but not between two digits, between a digit and a letter, beside a decimal point
   *   or before an overbar;
   * - a constant term that is zero (`x+0,y+0.000`), in a point operation too;
   * - a decimal in the translation part that is a multiple of 1/24, exact (`x+0.5`) or rounded to
   *   three places or more (`z+0.333` is `z+1/3`), as {@link SymOp.read} reads it;
   * - for an operation of a magnetic group, a last entry in place of the moment, `-1` with time
   *   reversal and `+1` without (`-x,y,-z,-1`).
   *
   * @throws TypeError where `text` is no string or an option no boolean; a {@link SymcrysError} of
   * the kind `Parse` for a text that is no operation with these parts, whose message names the
   * options to pass where it is one with others, `NotUnimodular` for a linear part of a determinant
   * other than 1 and −1, `DivisionByZero` for a denominator of 0, `Overflow` for a number that does
   * not fit.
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
   * Reads the JSON form that {@link SymOp.toJSON} writes,
   * `{ linear, translation?, timeReversal? }`.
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
   * The translation part w; `undefined` for a point operation.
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
   * Whether an operation of a magnetic group is combined with time reversal; `undefined` for an
   * operation of a group without time reversal.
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
   * Whether the operation is combined with time reversal; `false` for an operation of a group
   * without time reversal.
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
   * The product of two operations, `other` applied first: (W₁, w₁)(W₂, w₂) = (W₁W₂, W₁w₂ + w₁).
   *
   * It is combined with time reversal where one of the two is and the other is not. The translation
   * part is not reduced modulo the lattice.
   *
   * @throws TypeError where `other` is no `SymOp` or one with other parts (with a translation part
   * and without, of a magnetic group and not); a `RangeError` for one of another dimension; a
   * {@link SymcrysError} of the kind `Overflow` where an entry of the product does not fit.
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
   * The translation part is not reduced modulo the lattice.
   *
   * @throws a {@link SymcrysError} of the kind `Overflow` where an entry of the inverse does not
   * fit.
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
   * The image Wx + w of the point x: exact for an array of {@link Rational}, in floating point for
   * an array of numbers.
   *
   * @throws TypeError where the point is no array of `Rational`s or of numbers, or a mix; a
   * `RangeError` for a point of another dimension; a {@link SymcrysError} of the kind `Overflow`
   * where an exact coordinate does not fit, `NotFinite` for a coordinate that is not finite,
   * `OutOfRange` where a coordinate of the image in floating point exceeds the range of a `number`,
   * or is not zero and would round to zero.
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
   * The image W[uvw] of a lattice direction; the translation part does not act on it.
   *
   * @throws TypeError where `uvw` is no `Uvw`; a `RangeError` for a direction of another dimension;
   * a {@link SymcrysError} of the kind `Overflow` where an index of the image does not fit.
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
   * The image of a face, (hkl)W⁻¹.
   *
   * Miller indices are coordinates in the reciprocal basis, so that they change with the inverse of
   * W, not with W: a direction that lies in the face lies in its image after the operation. The
   * translation part does not act on a face.
   *
   * @throws TypeError where `hkl` is no `Hkl`; a `RangeError` for a face of another dimension; a
   * {@link SymcrysError} of the kind `Overflow` where an index of the image does not fit.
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
   * The operation in the coordinate system to which a change (P, p) leads: W′ = P⁻¹WP and
   * w′ = P⁻¹(w + (W − I)p), with the same time reversal.
   *
   * The translation part is not reduced modulo the lattice. A point operation takes a change
   * without a shift of origin: it fixes the origin, and from another one it would have a
   * translation part.
   *
   * @throws TypeError where `change` is no `CoordinateChange`; a `RangeError` for a change of
   * another dimension; a {@link SymcrysError} of the kind `InvalidInput` where W′ is no integer
   * matrix, as the operation does not keep the lattice of the new basis vectors, `NotChangeOfBasis`
   * for a point operation and a change with a shift of origin, `Overflow` where an entry does not
   * fit.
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
   * What the operation is: its kind, its linear part, the location of its symmetry element, and its
   * screw or glide vector.
   *
   * Any operation with a translation part and without time reversal is described, such as a product
   * or an operation of a site-symmetry group, as it is given and not modulo the lattice: `x+1,y` is
   * a translation, not the identity. It belongs to no setting, so that the sign of its axis can
   * differ from that in a setting ({@link OperationDescription.axis}).
   *
   * @throws TypeError for a point operation or an operation of a magnetic group; a
   * {@link SymcrysError} of the kind `InvalidInput` where the linear part is no operation of a
   * crystallographic point group, such as `x+y,y`, `Overflow` where a field of the description does
   * not fit.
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
   * The operation as a general position, the coordinates of the image of the point x, y, z, which
   * {@link SymOp.parse} reads.
   *
   * An operation of a magnetic group, with time reversal or without, adds the image of the magnetic
   * moment `[u,v,w]`, `-x,y,-z [u,-v,w]` for 2′ along b. Its components are those along the basis
   * vectors, and time reversal shows in their signs only.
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
   * Whether the two are the same operation; operations of different dimensions or with different
   * parts never are.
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
 * An operation of a point group: a linear part, and no translation part.
 *
 * `T` is `undefined` for an operation of a group without time reversal, `boolean` for one of a
 * magnetic group.
 *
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
 * An operation with a translation part, as the groups with translations have them; the translation
 * part may be zero.
 *
 * `T` is `undefined` for an operation of a group without time reversal, `boolean` for one of a
 * magnetic group.
 *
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

// The class `CoordinateChange` (`crates/MAPPING.md`, "Changes of coordinates"): an exact change of
// the coordinate system (P, p), an immutable value that holds P and p as plain values (rule Q).
// Every value is made, read and answered by the crate.
//
// The examples show printed values of ITA 2016: the change from F to P § 1.5.1.2, pp. 76 and 83, the
// origin of zircon § 1.5.1.1, p. 76, the settings of P2₁/c § 1.5.3.2.1, pp. 89–90, and GeTe
// § 1.5.2.5, pp. 86–87, its metric eq. (1.5.2.21), p. 87.

import * as native from '../pkg/symcrys_wasm.js';
import { options as optionsOf } from './arguments.js';
import { call } from './errors.js';
import { Flat, Input } from './flat.js';
import type { Hkl, Uvw } from './indices.js';
import { directInput, imageOf, pointInput, reciprocalInput } from './vectors.js';
import type { Rational } from './rational.js';
import { GIVEN, given, instance, jsonObject } from './values.js';

/** Writes the change (P, p) of its parts as the native module reads it (`Given` of
 * `src/change.rs`): the rows of P and the components of p, rationals of the kind `entries`. */
function writeChange(
  w: Input,
  linear: unknown,
  shift: unknown,
  names: readonly [string, string],
  entries: 'rationals' | 'rationalForms',
): void {
  w.rows(linear, names[0], entries);
  w.entries(shift, names[1], entries);
}

/** The input of the change `change`, an argument of `operation`. */
export function changeInput(change: CoordinateChange, operation: string): Float64Array {
  return Input.of(operation, (w) =>
    writeChange(w, change.linearPart(), change.originShift(), ['the linear part', 'the origin shift'], 'rationals'),
  );
}

/** The change of the parts the crate gave. */
function changeOf(data: Float64Array): CoordinateChange {
  return Flat.read(data, readChange);
}

/** The fields of a change as the crate gave them: the rows of P and p, frozen. */
type ChangeFields = readonly [readonly (readonly Rational[])[], readonly Rational[]];

/** The fields of the change that the crate wrote next. */
function changeFields(r: Flat): ChangeFields {
  const linear = r.rationalRows();
  return [linear, r.rationals()];
}

/** The change that the crate wrote next. */
export function readChange(r: Flat): CoordinateChange {
  return given(CoordinateChange, changeFields(r));
}

/**
 * A change of the coordinate system (P, p): to the new basis (a′, b′, c′) = (a, b, c)·P, and to the
 * new origin at p in the old coordinates.
 *
 * The columns of P are the new basis vectors in the old basis. The change gives the new coordinates
 * of points, directions, faces and metric tensors, and an operation is changed by
 * {@link SymOp.transformed}. P and p are exact fractions, since a change leads from one description
 * of a lattice to another. A shift computed from a structure, such as √2 − 1, is no such fraction;
 * it is subtracted from the points before the change. The determinant of P is not zero; where it is
 * negative, the handedness changes.
 *
 * A change is written and read as the new basis vectors in the old ones, followed by the shift of
 * origin: `a-b,a+b,2c;0,0,1/2`. Immutable.
 *
 * Guide: {@link https://manganite.github.io/symcrys/operations.html#changes-of-coordinates | Changes of coordinates}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
 * @example
 * ```ts
 * import { CoordinateChange, Rational } from 'symcrys';
 *
 * // From a face-centred cell to its primitive cell: the old basis vectors in the new ones.
 * const [o, h] = [Rational.ZERO, new Rational(1, 2)];
 * const fToP = CoordinateChange.fromLinear([[o, h, h], [h, o, h], [h, h, o]]);
 * fToP.inverseLinearPart().map((row) => row.map(String)); // => [['-1', '1', '1'], ['1', '-1', '1'], ['1', '1', '-1']]
 * ```
 */
export class CoordinateChange {
  readonly #linear: readonly (readonly Rational[])[];
  readonly #shift: readonly Rational[];

  /**
   * The change of the matrix P, `linear`, by its rows, and the shift of origin p, `shift`.
   *
   * @throws TypeError where an entry is no {@link Rational}; a `RangeError` for a matrix that is
   * not square of 1, 2 or 3 rows or a shift of another length; a {@link SymcrysError} of the kind
   * `Singular` where det P = 0, `Overflow` where an entry of P⁻¹ does not fit.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // The shift between the two origin choices of zircon, I4₁/amd.
   * const [o, i] = [Rational.ZERO, Rational.ONE];
   * const shift = [o, new Rational(-1, 4), new Rational(1, 8)];
   * const change = new CoordinateChange([[i, o, o], [o, i, o], [o, o, i]], shift);
   * change.point([o, o, o]).map(String); // => ['0', '1/4', '-1/8']
   * ```
   */
  constructor(linear: readonly (readonly Rational[])[], shift: readonly Rational[]);
  constructor(...args: unknown[]) {
    const operation = 'CoordinateChange';
    const [linear, shift] =
      args[0] === GIVEN
        ? (args[1] as ChangeFields)
        : Flat.read(
            call(() =>
              native.coordinate_change_new(
                Input.of(operation, (w) => writeChange(w, args[0], args[1], ['linear', 'shift'], 'rationals')),
              ),
            ),
            changeFields,
          );
    this.#linear = linear;
    this.#shift = shift;
    Object.freeze(this);
  }

  /**
   * The change of basis (P, 0), which keeps the origin.
   *
   * @throws TypeError where an entry is no {@link Rational}; a `RangeError` for a matrix that is
   * not square of 1, 2 or 3 rows; a {@link SymcrysError} of the kind `Singular` where det P = 0,
   * `Overflow` where an entry of P⁻¹ does not fit.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // P2₁/c, from the unique axis b to the unique axis c: (hkl) becomes (lhk).
   * const [o, i] = [Rational.ZERO, Rational.ONE];
   * const change = CoordinateChange.fromLinear([[o, i, o], [o, o, i], [i, o, o]]);
   * change.originShift().map(String); // => ['0', '0', '0']
   * ```
   */
  static fromLinear(linear: readonly (readonly Rational[])[]): CoordinateChange {
    const operation = 'CoordinateChange.fromLinear';
    return changeOf(
      call(() =>
        native.coordinate_change_from_linear(Input.of(operation, (w) => w.rows(linear, 'linear', 'rationals'))),
      ),
    );
  }

  /**
   * The change of a matrix P and a shift of origin in floating point, read as fractions, the
   * entries of P within a tolerance.
   *
   * - An entry of P, `linear`, is the fraction it is written to rounding, within 10⁻⁹ and with a
   *   denominator of at most 1000: 0.6666666667 is 2/3. Otherwise it is the simplest fraction
   *   within `tolerance`, 10⁻⁵ (`EPSILON`) where it is not given, with a denominator of at most
   *   tolerance^(−1/3), 46 at 10⁻⁵: 0.666667 is 2/3 as well. A number that is no such fraction,
   *   such as 0.8660254, the cosine of 30°, is refused.
   * - A component of the `shift` is the fraction it is written to rounding, 0.25 or 0.3333333333,
   *   and any other number is refused.
   * - A third or a sixth rounded to two or three decimals, such as 0.33 or 0.167, could be meant as
   *   the decimal. In P it is the third or the sixth where that lies within `tolerance`, 0.333 at
   *   10⁻³, and is refused otherwise; in the shift it is refused.
   *
   * @throws TypeError where a part is no array, an entry no number or the options no object; a
   * `RangeError` for a matrix that is not square of 1, 2 or 3 rows or a shift of another length; a
   * {@link SymcrysError} of the kind `NotRational` for an entry of P that is no such fraction,
   * `NotWrittenFraction` for such a component of the shift, `NotFinite` for a number that is not
   * finite, `Singular` where det P = 0, `Overflow` for an entry that does not fit,
   * `InvalidTolerance` for a tolerance that is not above 0 and below √2/6 ≈ 0.236
   * (`tolerances.OPERATIONS_TOLERANCE_BOUND`).
   * @example
   * ```ts
   * import { CoordinateChange } from 'symcrys';
   *
   * const change = CoordinateChange.read([[0, 0.5, 0.5], [0.5, 0, 0.5], [0.5, 0.5, 0]], [0, 0, 0]);
   * change.linearPart()[0]?.map(String); // => ['0', '1/2', '1/2']
   * CoordinateChange.read([[0.3333333, 0], [0, 1]], [0, 0]).linearPart()[0]?.map(String); // => ['1/3', '0']
   * ```
   */
  static read(
    linear: readonly (readonly number[])[],
    shift: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): CoordinateChange {
    const operation = 'CoordinateChange.read';
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    const change = Input.of(operation, (w) => {
      w.rows(linear, 'linear', 'numbers');
      w.numbers(shift, 'shift');
    });
    return changeOf(call(() => native.coordinate_change_read(change, tolerance)));
  }

  /**
   * The identity of a dimension, 1, 2 or 3, which changes neither the basis nor the origin.
   *
   * @throws TypeError where `dimension` is no integer; a `RangeError` for a dimension other than 1,
   * 2 and 3.
   * @example
   * ```ts
   * import { CoordinateChange } from 'symcrys';
   *
   * CoordinateChange.identity(2).linearPart().map((row) => row.map(String)); // => [['1', '0'], ['0', '1']]
   * ```
   */
  static identity(dimension: number): CoordinateChange {
    return changeOf(call(() => native.coordinate_change_identity(dimension)));
  }

  /**
   * Reads a change as {@link CoordinateChange.toString} writes it, `a-b,a+b,2c;0,0,1/2`, and in the
   * spellings of print. The number of basis vectors gives the dimension.
   *
   * These spellings are read as well, and change no value:
   *
   * - the whole in parentheses, `(a-b,a+b,2c;0,0,1/2)`, and a text without the shift, which is then
   *   zero, `a-b,a+b,2c`;
   * - a fraction on each term, `1/2a+b`, and a factor before parentheses or a divisor after them,
   *   `1/3(2a+b+c)`, `-(a+b)`, `(b+c)/2`;
   * - an overbar over a letter for a minus sign (`b,a,c̄`), a typographic minus sign, and the terms
   *   of a basis vector in any order;
   * - white space, but not between two digits, between a digit and a letter, beside a decimal point
   *   or before an overbar;
   * - a decimal in the shift, `a,b;0.25,0`, by the rule of {@link CoordinateChange.read}, but
   *   decided on the digits written: `0.330` is 33/100, while the number 0.33 is refused there. A
   *   basis vector has no decimals.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for any
   * other text, `Singular` for basis vectors that are linearly dependent, `DivisionByZero` for a
   * denominator or a divisor of 0, `Overflow` for a number that does not fit.
   * @example
   * ```ts
   * import { CoordinateChange } from 'symcrys';
   *
   * const change = CoordinateChange.parse('(a - b, a + b, 2c; 0, 0, 1/2)');
   * change.linearPart().map((row) => row.map(String)); // => [['1', '1', '0'], ['-1', '1', '0'], ['0', '0', '2']]
   * CoordinateChange.parse('(b+c)/2,a,b').toString(); // => '1/2(b+c),a,b;0,0,0'
   * CoordinateChange.parse('a,b;0.25,0.330').toString(); // => 'a,b;1/4,33/100'
   * ```
   */
  static parse(text: string): CoordinateChange {
    return changeOf(call(() => native.coordinate_change_parse(text)));
  }

  /**
   * Reads the JSON form that {@link CoordinateChange.toJSON} writes, `{ linear, shift }`.
   *
   * @throws TypeError where `json` is no object or an entry no rational; the errors of the
   * constructor.
   * @example
   * ```ts
   * import { CoordinateChange } from 'symcrys';
   *
   * const json = JSON.stringify(CoordinateChange.identity(1));
   * CoordinateChange.fromJSON(JSON.parse(json)).equals(CoordinateChange.identity(1)); // => true
   * ```
   */
  static fromJSON(json: unknown): CoordinateChange {
    const operation = 'CoordinateChange.fromJSON';
    const { linear, shift } = jsonObject(json, 'CoordinateChange', '{ linear, shift }', operation);
    const change = Input.of(operation, (w) => writeChange(w, linear, shift, ['linear', 'shift'], 'rationalForms'));
    return changeOf(call(() => native.coordinate_change_from_json(change)));
  }

  /**
   * The matrix P, by its rows; its columns are the new basis vectors in the old basis.
   *
   * @example
   * ```ts
   * import { CoordinateChange } from 'symcrys';
   *
   * CoordinateChange.identity(1).linearPart().map((row) => row.map(String)); // => [['1']]
   * ```
   */
  linearPart(): readonly (readonly Rational[])[] {
    return this.#linear;
  }

  /**
   * The matrix P⁻¹, by its rows; its columns are the old basis vectors in the new basis.
   *
   * @throws a {@link SymcrysError} of the kind `Overflow` where an entry does not fit.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * const change = CoordinateChange.fromLinear([[Rational.from(2)]]);
   * change.inverseLinearPart().map((row) => row.map(String)); // => [['1/2']]
   * ```
   */
  inverseLinearPart(): readonly (readonly Rational[])[] {
    return Flat.read(
      call(() => native.coordinate_change_inverse_linear_part(changeInput(this, 'CoordinateChange.inverseLinearPart'))),
      (r) => r.rationalRows(),
    );
  }

  /**
   * The shift of origin p, the new origin in the old coordinates.
   *
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * new CoordinateChange([[Rational.ONE]], [new Rational(1, 4)]).originShift().map(String); // => ['1/4']
   * ```
   */
  originShift(): readonly Rational[] {
    return this.#shift;
  }

  /**
   * The change back, (P⁻¹, −P⁻¹p).
   *
   * @throws a {@link SymcrysError} of the kind `Overflow` where an entry does not fit.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // GeTe, from the cubic cell to hexagonal axes with another origin, and back.
   * const r = (n: number, d = 1) => new Rational(n, d);
   * const p = [[r(-1, 2), r(0), r(1)], [r(1, 2), r(-1, 2), r(1)], [r(0), r(1, 2), r(1)]];
   * const change = new CoordinateChange(p, [r(-1, 4), r(-1, 4), r(-1, 4)]);
   * change.inverse().originShift().map(String); // => ['0', '0', '1/4']
   * ```
   */
  inverse(): CoordinateChange {
    return changeOf(call(() => native.coordinate_change_inverse(changeInput(this, 'CoordinateChange.inverse'))));
  }

  /**
   * This change followed by `next`, which is given in the coordinates to which this one leads: (P,
   * p) followed by (P′, p′) is (PP′, p + Pp′).
   *
   * Changes are composed from left to right, the first step first, whereas the product of two
   * operations ({@link SymOp.compose}) applies the right one first.
   *
   * @throws TypeError where `next` is no `CoordinateChange`; a `RangeError` for a change of another
   * dimension; a {@link SymcrysError} of the kind `Overflow` where an entry does not fit.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // From P112₁/b to P12₁/c1 in two steps: to cell choice 1, then to the unique axis b.
   * const r = (n: number) => Rational.from(n);
   * const p1 = CoordinateChange.fromLinear([[r(0), r(-1), r(0)], [r(1), r(-1), r(0)], [r(0), r(0), r(1)]]);
   * const p2 = CoordinateChange.fromLinear([[r(0), r(0), r(1)], [r(1), r(0), r(0)], [r(0), r(1), r(0)]]);
   * p1.then(p2).linearPart().map((row) => row.map(String)); // => [['-1', '0', '0'], ['-1', '0', '1'], ['0', '1', '0']]
   * ```
   */
  then(next: CoordinateChange): CoordinateChange {
    const operation = 'CoordinateChange.then';
    const n = instance(next, CoordinateChange, 'next', operation);
    return changeOf(call(() => native.coordinate_change_then(changeInput(this, operation), changeInput(n, operation))));
  }

  /**
   * The new coordinates of a point, x′ = P⁻¹(x − p): exact for an array of {@link Rational}, in
   * floating point for an array of numbers.
   *
   * @throws TypeError where `x` is no array of numbers or of `Rational`s; a `RangeError` for a
   * point of another dimension; a {@link SymcrysError} of the kind `Overflow` where an exact
   * coordinate does not fit, `NotFinite` for a coordinate that is not finite, `OutOfRange` where a
   * new coordinate in floating point exceeds the range of a `number`, or is not zero and would
   * round to zero.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // From a face-centred cell to its primitive cell: the centring point 1/2,1/2,0 becomes 0,0,1.
   * const [o, h] = [Rational.ZERO, new Rational(1, 2)];
   * const fToP = CoordinateChange.fromLinear([[o, h, h], [h, o, h], [h, h, o]]);
   * fToP.point([h, h, o]).map(String); // => ['0', '0', '1']
   * fToP.point([1, 0, 0]); // => [-1, 1, 1]
   * ```
   */
  point(x: readonly Rational[]): readonly Rational[];
  point(x: readonly number[]): readonly number[];
  point(x: readonly Rational[] | readonly number[]): readonly Rational[] | readonly number[] {
    const operation = 'CoordinateChange.point';
    const [kind, point] = pointInput(x, operation);
    return imageOf(kind, call(() => native.coordinate_change_point(changeInput(this, operation), kind, point)));
  }

  /**
   * The coefficients of a direction in the new basis, [uvw]′ = P⁻¹[uvw], which a shift of origin
   * does not change.
   *
   * The direction is a {@link Uvw} or a vector by its coefficients in the old basis; the result is
   * exact for a `Uvw` and for `Rational`s, and in floating point for numbers. It is the same
   * vector, with its length, so that its coefficients are in general fractions and not coprime:
   * with a cell doubled along a, [100] becomes 1/2,0,0. The indices of the lattice direction are
   * the coprime integers in this ratio.
   *
   * @throws TypeError where `uvw` is no {@link DirectVector}; a `RangeError` for a vector of
   * another dimension; a {@link SymcrysError} of the kind `Overflow`, `NotFinite` or `OutOfRange`,
   * as for {@link CoordinateChange.point}.
   * @example
   * ```ts
   * import { CoordinateChange, Rational, Uvw } from 'symcrys';
   *
   * const [o, h] = [Rational.ZERO, new Rational(1, 2)];
   * const fToP = CoordinateChange.fromLinear([[o, h, h], [h, o, h], [h, h, o]]);
   * fToP.direction(new Uvw(1, 0, 0)).map(String); // => ['-1', '1', '1']
   * ```
   */
  direction(uvw: Uvw): readonly Rational[];
  direction(uvw: readonly Rational[]): readonly Rational[];
  direction(uvw: readonly number[]): readonly number[];
  direction(uvw: Uvw | readonly Rational[] | readonly number[]): readonly Rational[] | readonly number[] {
    const operation = 'CoordinateChange.direction';
    const [kind, direction] = directInput(uvw, 'uvw', operation);
    return imageOf(kind, call(() => native.coordinate_change_direction(changeInput(this, operation), kind, direction)));
  }

  /**
   * The coefficients of a face in the new reciprocal basis, (hkl)′ = (hkl)P, which a shift of
   * origin does not change.
   *
   * The face is an {@link Hkl} or a vector by its coefficients in the old reciprocal basis; the
   * result is exact for an `Hkl` and for `Rational`s, and in floating point for numbers. It is the
   * same vector of reciprocal space, so that its coefficients are in general fractions and not
   * coprime: with a cell doubled along a, (100) becomes 2,0,0. The Miller indices of the face are
   * the coprime integers in this ratio.
   *
   * @throws TypeError where `hkl` is no {@link ReciprocalVector}; a `RangeError` for a vector of
   * another dimension; a {@link SymcrysError} of the kind `Overflow`, `NotFinite` or `OutOfRange`,
   * as for {@link CoordinateChange.point}.
   * @example
   * ```ts
   * import { CoordinateChange, Hkl, Rational } from 'symcrys';
   *
   * // P2₁/c, from the unique axis b to the unique axis c: (hkl) becomes (lhk).
   * const [o, i] = [Rational.ZERO, Rational.ONE];
   * const change = CoordinateChange.fromLinear([[o, i, o], [o, o, i], [i, o, o]]);
   * change.face(new Hkl(1, 2, 3)).map(String); // => ['3', '1', '2']
   * change.face([1, 2, 3]); // => [3, 1, 2]
   * ```
   */
  face(hkl: Hkl): readonly Rational[];
  face(hkl: readonly Rational[]): readonly Rational[];
  face(hkl: readonly number[]): readonly number[];
  face(hkl: Hkl | readonly Rational[] | readonly number[]): readonly Rational[] | readonly number[] {
    const operation = 'CoordinateChange.face';
    const [kind, face] = reciprocalInput(hkl, 'hkl', operation);
    return imageOf(kind, call(() => native.coordinate_change_face(changeInput(this, operation), kind, face)));
  }

  /**
   * The metric tensor in the new basis, G′ = PᵀGP, of the metric tensor `g` in the old one.
   *
   * @throws TypeError where an entry of `g` is no number; a `RangeError` for a metric of another
   * dimension; a {@link SymcrysError} of the kind `NotFinite` for an entry that is not finite,
   * `OutOfRange` where an entry of G′ exceeds the range of a `number`, or is not zero and would
   * round to zero.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // GeTe: the metric of the cubic cell, of edge 1, on hexagonal axes.
   * const r = (n: number, d = 1) => new Rational(n, d);
   * const p = [[r(-1, 2), r(0), r(1)], [r(1, 2), r(-1, 2), r(1)], [r(0), r(1, 2), r(1)]];
   * const change = CoordinateChange.fromLinear(p);
   * change.metric([[1, 0, 0], [0, 1, 0], [0, 0, 1]]); // => [[0.5, -0.25, 0], [-0.25, 0.5, 0], [0, 0, 3]]
   * ```
   */
  metric(g: readonly (readonly number[])[]): readonly (readonly number[])[] {
    const operation = 'CoordinateChange.metric';
    const metric = Input.of(operation, (w) => w.rows(g, 'the metric', 'numbers'));
    return Flat.read(call(() => native.coordinate_change_metric(changeInput(this, operation), metric)), (r) =>
      r.rows(),
    );
  }

  /**
   * The JSON form, P and p, which {@link CoordinateChange.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { CoordinateChange } from 'symcrys';
   *
   * JSON.stringify(CoordinateChange.identity(1)); // => '{"linear":[[{"numerator":1,"denominator":1}]],"shift":[{"numerator":0,"denominator":1}]}'
   * ```
   */
  toJSON(): { linear: readonly (readonly Rational[])[]; shift: readonly Rational[] } {
    return { linear: this.#linear, shift: this.#shift };
  }

  /**
   * The new basis vectors as sums of the old ones, followed by the shift of origin,
   * `a-b,a+b,2c;0,0,1/2`, which {@link CoordinateChange.parse} reads.
   *
   * The shift is written also where it is zero. A basis vector with fractions is written with one
   * fraction before it, `2/3a` or `1/3(2a+b+c)`.
   *
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * const [o, h] = [Rational.ZERO, new Rational(1, 2)];
   * CoordinateChange.fromLinear([[o, h, h], [h, o, h], [h, h, o]]).toString(); // => '1/2(b+c),1/2(a+c),1/2(a+b);0,0,0'
   * CoordinateChange.identity(2).toString(); // => 'a,b;0,0'
   * ```
   */
  toString(): string {
    const operation = 'CoordinateChange.toString';
    return call(() => native.coordinate_change_to_string(changeInput(this, operation)));
  }

  /**
   * Whether the two are the same change; changes of different dimensions never are.
   *
   * @throws TypeError where `other` is no `CoordinateChange`.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * CoordinateChange.fromLinear([[Rational.ONE]]).equals(CoordinateChange.identity(1)); // => true
   * ```
   */
  equals(other: CoordinateChange): boolean {
    const operation = 'CoordinateChange.equals';
    const o = instance(other, CoordinateChange, 'other', operation);
    return call(() => native.coordinate_change_equals(changeInput(this, operation), changeInput(o, operation)));
  }
}

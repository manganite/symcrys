// The class `CoordinateChange` (`crates/MAPPING.md`, "Changes of coordinates"): an exact change of
// the coordinate system (P, p), an immutable value that holds P and p as plain values (rule Q).
// Every value is made, read and answered by the crate.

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
 * A change of the coordinate system (P, p): the new basis is (a′, b′, c′) = (a, b, c)·P, the
 * columns of P the new basis vectors in the old basis, and p the new origin in the old
 * coordinate system (ITA 2016 eq. (1.5.1.4), p. 76, § 1.5.1.3, p. 83). P, its inverse Q and p are
 * exact, P not singular. Immutable; the dimension is the number of rows of P. `toString()` writes
 * the crate's text, the new basis vectors in the old ones, then after a semicolon the origin shift
 * (`a-b,a+b,2c;0,0,1/2`), which {@link CoordinateChange.parse} reads.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.CoordinateChange.html |
 * CoordinateChange} of the crate.
 * @example
 * ```ts
 * import { CoordinateChange, Rational } from 'symcrys';
 *
 * // F → P, ITA 2016 § 1.5.1.2, p. 76: P and Q = P⁻¹.
 * const [o, h] = [Rational.ZERO, new Rational(1, 2)];
 * const fToP = CoordinateChange.fromLinear([[o, h, h], [h, o, h], [h, h, o]]);
 * fToP.inverseLinearPart().map((row) => row.map(String)); // => [['-1', '1', '1'], ['1', '-1', '1'], ['1', '1', '-1']]
 * ```
 */
export class CoordinateChange {
  readonly #linear: readonly (readonly Rational[])[];
  readonly #shift: readonly Rational[];

  /**
   * The change (P, p), exact: P by its rows and p, `Rational`s, of one dimension.
   *
   * @throws TypeError where an entry is no `Rational`; a `RangeError` for parts of different or
   * no dimension 1, 2 or 3; a {@link SymcrysError} of the kind `Singular` where det P = 0,
   * `Overflow` where an entry of Q = P⁻¹ does not fit.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // The origin shift of zircon, ITA 2016 § 1.5.1.1, p. 76.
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
   * The change of basis (P, 0), the origin kept.
   *
   * @throws TypeError where an entry is no `Rational`; a `RangeError` for a matrix that is not
   * square of 1, 2 or 3 rows; a {@link SymcrysError} of the kind `Singular` where det P = 0,
   * `Overflow` where an entry of P⁻¹ does not fit.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // P2₁/c, unique axis b → unique axis c, ITA 2016 § 1.5.3.2.1, p. 89: (h k l) becomes (l h k).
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
   * The change (P, p) read from floating point: an entry of P is the fraction it is written to
   * rounding (within `tolerances.WRITTEN_FRACTION_EPSILON`, 2/3 as 0.6666666667), else the simplest
   * fraction within the tolerance, of a denominator of at most tolerance^(−1/3); each component
   * of p is the fraction it is written to rounding. A third or a sixth rounded to two or three
   * decimals (0.333) may be that fraction or the decimal: in P it is read as the third or sixth
   * where that lies within the tolerance, and refused otherwise and in p. The tolerance is that of
   * operations, by default {@link EPSILON}.
   *
   * @throws TypeError where a part is no array, an entry no number or the options no object; a
   * `RangeError` for parts of different or no dimension 1, 2 or 3; a {@link SymcrysError} of the
   * kind `InvalidTolerance`, `NotFinite`, `NotRational` for an entry of P without such a fraction,
   * `NotWrittenFraction` for a component of p without one, `Singular` where det P = 0,
   * `Overflow` for a fraction whose numerator or denominator does not fit.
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
   * The identity (I, 0) of the dimension, 1, 2 or 3.
   *
   * @throws TypeError where `dimension` is no integer; a `RangeError` for another dimension.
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
   * The change a text writes, as ITA writes (P, p): the new basis vectors in the old ones a, b, c,
   * then after a semicolon the origin shift (`a-b,a+b,2c;0,0,1/2`), also as print writes it
   * (`(a − b, a + b, 2c; 0, 0, 1/2)`, `1/3(2a+b+c)`, `(b+c)/2`, an overbar over a letter) and
   * without the shift for the shift 0; the dimension is the number of basis vectors. A component of
   * the shift is also read from a decimal (`a,b;0.25,0`), by the bounds of
   * {@link CoordinateChange.read}, but decided on the digits and the places written: `0.330` is
   * 33/100 here, while the number 0.33 is refused there. The basis vectors have no decimals.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text of another form, `DivisionByZero` for a denominator or a divisor of 0 (`1/0a`, `(a+b)/0`),
   * `Singular` where the basis vectors read are linearly dependent, `Overflow` for a number written
   * beyond the bounds of the text, whatever its value but zero (an integer of a basis vector of
   * 2²⁵⁶ or more, a part of a component of the shift of 2¹²⁷ or more, above every number that
   * `toString()` writes), and where a value does not fit (a coefficient of a basis vector, a
   * component of the shift, an entry of Q = P⁻¹).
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
   * Reads the JSON form that {@link CoordinateChange.toJSON} writes, `{ linear, shift }`, the
   * entries in the JSON form of `Rational`, as the constructor reads its arguments.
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
   * P, the new basis vectors in the old basis as columns.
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
   * Q = P⁻¹, the old basis vectors in the new basis as columns.
   *
   * @throws a {@link SymcrysError} of the kind `Overflow` where an entry of Q does not fit.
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
   * p, the new origin in the old coordinate system.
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
   * The change back, (Q, q) = (P⁻¹, −P⁻¹p) (ITA 2016 § 1.5.1.3, p. 83).
   *
   * @throws a {@link SymcrysError} of the kind `Overflow` where an entry of Q or a component of q
   * does not fit.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // GeTe, ITA 2016 § 1.5.2.5, pp. 86–87: q = (0, 0, 1/4).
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
   * This change followed by `next`, given in the coordinates this one leads to: (P, p) then
   * (P′, p′) is (P·P′, p + P·p′).
   *
   * @throws TypeError where `next` is no `CoordinateChange`; a `RangeError` for changes of
   * different dimensions; a {@link SymcrysError} of the kind `Overflow` where an entry does not
   * fit.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // P = P₁P₂, ITA 2016 § 1.5.3.2.1 (B), p. 90.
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
   * The coordinates x′ = Q(x − p) of a point x (ITA 2016 eq. (1.5.1.7), p. 83): exact for a point
   * of `Rational`s, in floating point for one of numbers.
   *
   * @throws TypeError where `x` is no array of numbers or of `Rational`s; a `RangeError` for a
   * point of another dimension; a {@link SymcrysError} of the kind `Overflow` where an exact
   * component does not fit, `NotFinite` or `OutOfRange` in floating point.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // F → P, ITA 2016 § 1.5.1.2, p. 83: the centring point (1/2 1/2 0) becomes (0 0 1).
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
   * The coefficients Q·uvw of a vector of direct space in the new basis: of a lattice direction
   * or an exact vector, exact, in general fractions; of a vector in floating point, in floating
   * point. The origin shift does not change them (ITA 2016 eq. (1.5.2.3), p. 83).
   *
   * @throws TypeError where `uvw` is no {@link DirectVector}; a `RangeError` for a vector of
   * another dimension; a {@link SymcrysError} of the kind `Overflow`, `NotFinite` or
   * `OutOfRange`.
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
   * The coefficients hkl·P of a vector of reciprocal space in the new basis: of the Miller indices
   * of a face or an exact vector, exact, in general fractions; of a vector in floating point, in
   * floating point (ITA 2016 eq. (1.5.2.2), p. 83).
   *
   * @throws TypeError where `hkl` is no {@link ReciprocalVector}; a `RangeError` for a vector of
   * another dimension; a {@link SymcrysError} of the kind `Overflow`, `NotFinite` or
   * `OutOfRange`.
   * @example
   * ```ts
   * import { CoordinateChange, Hkl, Rational } from 'symcrys';
   *
   * // P2₁/c, unique axis b → unique axis c, ITA 2016 § 1.5.3.2.1, p. 89: (h k l) becomes (l h k).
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
   * The metric tensor G′ = PᵀGP in the new basis (ITA 2016 eq. (1.5.2.8), p. 84).
   *
   * @throws TypeError where an entry of `g` is no number; a `RangeError` for a metric of another
   * dimension; a {@link SymcrysError} of the kind `NotFinite` or `OutOfRange`.
   * @example
   * ```ts
   * import { CoordinateChange, Rational } from 'symcrys';
   *
   * // GeTe, ITA 2016 eq. (1.5.2.21), p. 87: the cubic metric, a_c = 1, on hexagonal axes.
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
   * The text form, as ITA writes (P, p): the new basis vectors in the old ones, then after a
   * semicolon the origin shift, always written; a basis vector with fractions with one fraction
   * before it, as Vol. A1 writes it. {@link CoordinateChange.parse} reads it.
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

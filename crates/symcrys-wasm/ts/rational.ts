// The class `Rational` (`crates/MAPPING.md`, decision 7): an immutable value of numerator and
// denominator, without the arithmetic of the crate. Every value is made, read, compared and
// written by the crate; the class holds the parts the crate gives.

import * as native from '../pkg/symcrys_wasm.js';
import { call } from './errors.js';
import { Flat } from './flat.js';
import { GIVEN, given, instance, jsonObject } from './values.js';

/** The instance of the parts the crate gives, frozen, without a further call of the crate. */
export function rationalOf(parts: { numerator: number; denominator: number }): Rational {
  return rationalOfParts(parts.numerator, parts.denominator);
}

/** The instance of the numerator and the denominator the crate gives, as {@link rationalOf}. */
export function rationalOfParts(numerator: number, denominator: number): Rational {
  return given(Rational, numerator, denominator);
}

/** The rational of a result of the crate, its numerator and its denominator. */
function rationalOfData(data: Float64Array): Rational {
  return Flat.read(data, (r) => r.rational());
}

/** The rational argument `name` of `operation`: a `TypeError` where it is no `Rational`. */
function argument(value: unknown, name: string, operation: string): Rational {
  return instance(value, Rational, name, operation);
}

/**
 * An exact rational number n/d in lowest terms, the denominator positive.
 *
 * Numerator and denominator are integers within ±(2⁵³ − 1), up to which a `number` tells every
 * integer from the next (`Number.MAX_SAFE_INTEGER`). It is a value without arithmetic: exact
 * results come as `Rational`s, and exact input is passed as them. Made from its parts, from its
 * text ({@link Rational.parse}) or from a `number` ({@link Rational.fromNumber}). Written `1/2`, or
 * `2` for an integer. Immutable.
 *
 * Guide: {@link https://manganite.github.io/symcrys/numbers.html#fractions | Fractions}.
 *
 * @example
 * ```ts
 * import { Rational } from 'symcrys';
 *
 * const half = new Rational(2, 4);
 * half.toString(); // => '1/2'
 * half.equals(Rational.parse('1/2')); // => true
 * ```
 */
export class Rational {
  /**
   * The numerator, which has the sign of the number.
   *
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * new Rational(6, -4).numerator; // => -3
   * ```
   */
  readonly numerator: number;

  /**
   * The denominator, positive.
   *
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * new Rational(6, -4).denominator; // => 2
   * ```
   */
  readonly denominator: number;

  /**
   * The fraction `numerator/denominator` in lowest terms.
   *
   * @throws TypeError where a part is no integer; a {@link SymcrysError} of the kind
   * `DivisionByZero` for the denominator 0, `Overflow` for a part beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * new Rational(6, -4).toString(); // => '-3/2'
   * new Rational(0, -7).equals(Rational.ZERO); // => true
   * ```
   */
  constructor(numerator: number, denominator: number);
  constructor(...args: unknown[]) {
    const parts =
      args[0] === GIVEN
        ? { numerator: args[1] as number, denominator: args[2] as number }
        : Flat.read(call(() => native.rational_new(args[0] as number, args[1] as number)), (r) => r.rational());
    this.numerator = parts.numerator;
    this.denominator = parts.denominator;
    Object.freeze(this);
  }

  /**
   * Zero.
   *
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * Rational.ZERO.toString(); // => '0'
   * ```
   */
  static get ZERO(): Rational {
    return rationalOfData(call(() => native.rational_zero()));
  }

  /**
   * One.
   *
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * Rational.ONE.equals(new Rational(3, 3)); // => true
   * ```
   */
  static get ONE(): Rational {
    return rationalOfData(call(() => native.rational_one()));
  }

  /**
   * The integer `n` as a fraction.
   *
   * @throws TypeError where `n` is no integer; a {@link SymcrysError} of the kind `Overflow`
   * beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * Rational.from(-5).toString(); // => '-5'
   * ```
   */
  static from(n: number): Rational {
    return rationalOfData(call(() => native.rational_from(n)));
  }

  /**
   * The exact value of a `number`, a fraction m/2ᵏ in lowest terms: 3/8 for 0.375.
   *
   * Many decimals are refused, since the denominator of their exact value is too large: 0.1 is
   * 3602879701896397/2⁵⁵, not 1/10. {@link Rational.parse} reads a fraction from a text.
   *
   * @throws TypeError where `x` is no number; a {@link SymcrysError} of the kind `NotFinite` for
   * `NaN` and the infinities, `Overflow` where a part is beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * Rational.fromNumber(0.375).toString(); // => '3/8'
   * ```
   */
  static fromNumber(x: number): Rational {
    return rationalOfData(call(() => native.rational_from_number(x)));
  }

  /**
   * Reads an integer `n` or a fraction `n/d`, with an optional sign on either part and white space
   * around them; the fraction is reduced: `'2/-4'` is −1/2. A decimal such as `0.5` is not read.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text of another form, `DivisionByZero` for the denominator 0, `Overflow` for a reduced fraction
   * with a part beyond ±(2⁵³ − 1), and for a part of 2¹²⁷ or more in magnitude as it is written.
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * Rational.parse('2/-4').toString(); // => '-1/2'
   * Rational.parse(' +3 / 6 ').equals(new Rational(1, 2)); // => true
   * ```
   */
  static parse(text: string): Rational {
    return rationalOfData(call(() => native.rational_parse(text)));
  }

  /**
   * Compares two numbers by their values: −1, 0 or 1 as `a` is below, equal to or above `b`, as
   * `Array.prototype.sort` takes it.
   *
   * @throws TypeError where `a` or `b` is no `Rational`.
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * Rational.compare(new Rational(1, 3), new Rational(1, 2)); // => -1
   * [new Rational(1, 2), Rational.ZERO].sort(Rational.compare).map(String); // => ['0', '1/2']
   * ```
   */
  static compare(a: Rational, b: Rational): -1 | 0 | 1 {
    const x = argument(a, 'a', 'Rational.compare');
    const y = argument(b, 'b', 'Rational.compare');
    return call(() =>
      native.rational_compare(x.numerator, x.denominator, y.numerator, y.denominator),
    );
  }

  /**
   * Reads the JSON form that {@link Rational.toJSON} writes, `{ numerator, denominator }`.
   *
   * @throws TypeError where `json` is no object or a part no integer; the errors of the
   * constructor.
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * Rational.fromJSON(JSON.parse('{"numerator":2,"denominator":4}')).toString(); // => '1/2'
   * ```
   */
  static fromJSON(json: unknown): Rational {
    const { numerator, denominator } = jsonObject(json, 'Rational', '{ numerator, denominator }', 'Rational.fromJSON');
    return rationalOfData(call(() => native.rational_from_json(numerator, denominator)));
  }

  /**
   * The JSON form, `{ numerator, denominator }`, which {@link Rational.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * JSON.stringify(new Rational(-1, 2)); // => '{"numerator":-1,"denominator":2}'
   * ```
   */
  toJSON(): { numerator: number; denominator: number } {
    return { numerator: this.numerator, denominator: this.denominator };
  }

  /**
   * Writes `n` for an integer, `n/d` otherwise, which {@link Rational.parse} reads.
   *
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * new Rational(4, 2).toString(); // => '2'
   * `${new Rational(-1, 2)}`; // => '-1/2'
   * ```
   */
  toString(): string {
    return call(() => native.rational_to_string(this.numerator, this.denominator));
  }

  /**
   * Whether the two are the same number.
   *
   * @throws TypeError where `other` is no `Rational`.
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * new Rational(2, 4).equals(new Rational(1, 2)); // => true
   * new Rational(1, 2).equals(new Rational(-1, 2)); // => false
   * ```
   */
  equals(other: Rational): boolean {
    const o = argument(other, 'other', 'Rational.equals');
    return call(() =>
      native.rational_equals(this.numerator, this.denominator, o.numerator, o.denominator),
    );
  }

  /**
   * Whether the number is an integer.
   *
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * new Rational(4, 2).isInteger(); // => true
   * new Rational(1, 2).isInteger(); // => false
   * ```
   */
  isInteger(): boolean {
    return call(() => native.rational_is_integer(this.numerator, this.denominator));
  }

  /**
   * Whether the number is zero.
   *
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * new Rational(0, 5).isZero(); // => true
   * ```
   */
  isZero(): boolean {
    return call(() => native.rational_is_zero(this.numerator, this.denominator));
  }

  /**
   * The largest integer not above the number.
   *
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * new Rational(-7, 2).floor(); // => -4
   * ```
   */
  floor(): number {
    return call(() => native.rational_floor(this.numerator, this.denominator));
  }

  /**
   * The smallest integer not below the number.
   *
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * new Rational(-7, 2).ceil(); // => -3
   * ```
   */
  ceil(): number {
    return call(() => native.rational_ceil(this.numerator, this.denominator));
  }

  /**
   * The nearest `number`, ties to even.
   *
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * new Rational(1, 3).toNumber(); // => 1 / 3
   * new Rational(3, 8).toNumber(); // => 0.375
   * ```
   */
  toNumber(): number {
    return call(() => native.rational_to_number(this.numerator, this.denominator));
  }
}

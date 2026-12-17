// The class `Rational` (`crates/MAPPING.md`, decision 7): an immutable value of numerator and
// denominator, without the arithmetic of the crate. Every value is made, read, compared and
// written by the crate; the class holds the parts the crate gives.

import * as native from '../pkg/symcrys_wasm.js';
import { call } from './errors.js';
import { Flat } from './flat.js';
import { describe } from './values.js';

/** The instance of the parts the crate gives, frozen, without a further call of the crate. */
export function rationalOf(parts: { numerator: number; denominator: number }): Rational {
  return rationalOfParts(parts.numerator, parts.denominator);
}

/** The instance of the numerator and the denominator the crate gives, as {@link rationalOf}. */
export function rationalOfParts(numerator: number, denominator: number): Rational {
  const r: { numerator: number; denominator: number } = Object.create(Rational.prototype);
  r.numerator = numerator;
  r.denominator = denominator;
  return Object.freeze(r) as Rational;
}

/** The rational of a result of the crate, its numerator and its denominator. */
function rationalOfData(data: Float64Array): Rational {
  return Flat.read(data, (r) => r.rational());
}

/** The rational argument `name` of `operation`: a `TypeError` where it is no `Rational`. */
function argument(value: unknown, name: string, operation: string): Rational {
  if (!(value instanceof Rational)) {
    throw new TypeError(`${operation}: ${name} must be an instance of Rational, not ${describe(value)}`);
  }
  return value;
}

/**
 * An exact rational number `numerator/denominator` in lowest terms, the denominator positive, both
 * integers of magnitude at most 2⁵³ − 1, as a `number` holds them. Immutable; written `1/2`, and
 * `2` for an integer. It has no arithmetic: the exact results of the package come as `Rational`s,
 * and a caller passes exact input as `Rational`s.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.Rational.html | Rational} of the crate.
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
   * The numerator, of the sign of the number.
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
  constructor(numerator: number, denominator: number) {
    const [n, d] = Flat.read(call(() => native.rational_new(numerator, denominator)), (r) => [
      r.number(),
      r.number(),
    ]);
    this.numerator = n as number;
    this.denominator = d as number;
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
   * The integer `n` as a rational.
   *
   * @throws TypeError where `n` is no integer; a {@link SymcrysError} of the kind `Overflow`
   * beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Rational } from 'symcrys';
   *
   * Rational.integer(-5).toString(); // => '-5'
   * ```
   */
  static integer(n: number): Rational {
    return rationalOfData(call(() => native.rational_integer(n)));
  }

  /**
   * The exact value of a `number`, a fraction m/2ᵏ in lowest terms. For many numbers written in
   * decimal the denominator is beyond 2⁵³ − 1 (0.1 is 3602879701896397/2⁵⁵), and they are
   * refused.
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
   * The rational a text writes: `n` or `n/d`, decimal integers with an optional sign on either,
   * ASCII whitespace around them and around the bar; the fraction is reduced (`'2/-4'` is
   * `-1/2`). The inverse of {@link Rational.toString}.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text of another form, `DivisionByZero` for the denominator 0, `Overflow` where a part of the
   * fraction is beyond ±(2⁵³ − 1).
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
   * Compares two rationals by their values: -1, 0 or 1 as `a` is below, equal to or above `b`,
   * the order of `Array.prototype.sort`.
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
   * Reads the JSON form that {@link Rational.toJSON} writes, `{ numerator, denominator }`, as the
   * constructor reads its arguments.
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
    if (typeof json !== 'object' || json === null) {
      throw new TypeError(
        `Rational.fromJSON: the JSON form of a Rational is an object { numerator, denominator }, ` +
          `not ${describe(json)}`,
      );
    }
    const { numerator, denominator } = json as { numerator?: unknown; denominator?: unknown };
    return rationalOfData(call(() => native.rational_from_json(numerator, denominator)));
  }

  /**
   * The JSON form, the numerator and the denominator, which {@link Rational.fromJSON} reads.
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
   * The text form, `n` for an integer and `n/d` otherwise, which {@link Rational.parse} reads.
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
   * The `number` nearest to the value, correctly rounded (ties to even).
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

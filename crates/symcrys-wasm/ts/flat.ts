// The data of the boundary as flat data (`crates/MAPPING.md`, decision 20), in one encoding for
// both directions (`src/flat.rs`): a number as it is, a boolean as 0 or 1, a text as its length in
// UTF-16 code units and the units, a list as its length and its entries, an option as 0 for none
// or 1 and the value, a rational as its numerator and its denominator, a struct as its fields in
// order.
//
// The results of the native module: the numbers of a result in one `Float64Array`, written by the
// native module in the order in which `Flat` reads them back and the functions of the layer
// reshape them into the values of the package. Reading reshapes and derives nothing: every value
// is the crate's.
//
// The input of the native module: an array of numbers that a caller passes, or that a value of
// the package passes back, is written by `Input` into one `Float64Array`, which crosses the
// boundary as one copy and which the native module reads in the same order (`Input` of
// `src/flat.rs`). `Input` checks the types and the structure of what it writes, as the caller
// wrote it: an array where a list is asked, a number for each entry, an integer within
// ±(2⁵³ − 1) where an integer is asked, a `Rational` where an exact number is asked; the native
// module checks the lengths against the dimensions of the crate, and the crate the values.

import * as native from '../pkg/symcrys_wasm.js';
import { call, within } from './errors.js';
import { Rational, rationalOfParts } from './rational.js';
import { describe } from './values.js';

/** The reader of a flat result: the numbers, read in order from the first. */
export class Flat {
  readonly #data: Float64Array;
  #at = 0;

  constructor(data: Float64Array) {
    this.#data = data;
  }

  /** The `Error` of a result that is not read as the native module wrote it, which no input
   * causes: the layer and the native module do not match. */
  #drift(): never {
    throw new Error(
      `symcrys: a result of ${this.#data.length} numbers is not read as the native module wrote it: ` +
        'the layer and the native module of the package do not match',
    );
  }

  /** The next number; past the end `undefined`, which no value escapes: {@link Flat.read} then
   * refuses the result. */
  number(): number {
    return this.#data[this.#at++] as number;
  }

  /** The next boolean, or the tag of an option: 0 or 1. */
  boolean(): boolean {
    const x = this.number();
    if (x !== 0 && x !== 1) this.#drift();
    return x === 1;
  }

  /** The next length: a count of the numbers left, each entry of one number at least. */
  #length(): number {
    const n = this.number();
    // An integer from 0 to 2³² − 1 is its own unsigned 32-bit value: the lengths of memory.
    if (n >>> 0 !== n || n > this.#data.length - this.#at) this.#drift();
    return n;
  }

  /** The next text: its UTF-16 code units, each an integer from 0 to 65535. */
  text(): string {
    const data = this.#data;
    const n = this.#length();
    let text = '';
    for (let i = this.#at; i < this.#at + n; i++) {
      const unit = data[i] as number;
      // An integer from 0 to 65535 is its own low 16 bits.
      if ((unit & 0xffff) !== unit) this.#drift();
      text += String.fromCharCode(unit);
    }
    this.#at += n;
    return text;
  }

  /** The next rational: its numerator and its denominator, integers within ±(2⁵³ − 1), the
   * denominator positive. */
  rational(): Rational {
    const numerator = this.number();
    const denominator = this.number();
    if (!Number.isSafeInteger(numerator) || !Number.isSafeInteger(denominator) || denominator < 1) this.#drift();
    return rationalOfParts(numerator, denominator);
  }

  /** The next list, each entry read by `entry`, not frozen. */
  list<T>(entry: (r: Flat) => T): T[] {
    const n = this.#length();
    const out: T[] = [];
    for (let i = 0; i < n; i++) out.push(entry(this));
    return out;
  }

  /** The next list, each entry read by `entry`, frozen. */
  frozenList<T>(entry: (r: Flat) => T): readonly T[] {
    return Object.freeze(this.list(entry));
  }

  /** The next option: `undefined` for none, else the value read by `value`. */
  option<T>(value: (r: Flat) => T): T | undefined {
    return this.boolean() ? value(this) : undefined;
  }

  /** The next list of numbers, frozen. */
  numbers(): readonly number[] {
    const data = this.#data;
    const n = this.#length();
    const out: number[] = [];
    for (let i = this.#at; i < this.#at + n; i++) out.push(data[i] as number);
    this.#at += n;
    return Object.freeze(out);
  }

  /** The next list of lists of numbers, frozen. */
  rows(): readonly (readonly number[])[] {
    return this.frozenList((r) => r.numbers());
  }

  /** The next list of rationals, frozen. */
  rationals(): readonly Rational[] {
    return this.frozenList((r) => r.rational());
  }

  /** The next list of lists of rationals, frozen. */
  rationalRows(): readonly (readonly Rational[])[] {
    return this.frozenList((r) => r.rationals());
  }

  /** The value of the whole result read by `value`: an `Error` of the package where the numbers
   * are not read as the native module wrote them (not all of them, or a length, a boolean, a tag,
   * a unit of a text or the parts of a rational that are none), which no input causes. */
  static read<T>(data: Float64Array, value: (r: Flat) => T): T {
    const r = new Flat(data);
    const out = value(r);
    if (r.#at !== data.length) r.#drift();
    return out;
  }
}

/** The kinds of the entries of a list or of the rows of a matrix that {@link Input} writes: a
 * number, an integer, an exact number that a caller passes as a `Rational`, or a rational of a
 * JSON form, a `Rational` or an object of a numerator and a denominator. */
export type Entries = 'numbers' | 'integers' | 'rationals' | 'rationalForms';

/**
 * The writer of an input of the native module: the numbers of an argument of an operation,
 * checked as they are written, in the order in which the native module reads them. A refusal
 * names the argument as the caller passed it, its entries `entry j of …` and its rows
 * `row i of …`, and the operation.
 */
export class Input {
  #data = new Float64Array(16);
  #at = 0;
  readonly #operation: string;

  private constructor(operation: string) {
    this.#operation = operation;
  }

  /** The numbers that `write` writes, an argument of `operation`. */
  static of(operation: string, write: (w: Input) => void): Float64Array {
    const w = new Input(operation);
    write(w);
    return w.#data.subarray(0, w.#at);
  }

  /** Room for `n` more numbers. */
  #reserve(n: number): void {
    if (this.#at + n > this.#data.length) {
      const data = new Float64Array(Math.max(2 * this.#data.length, this.#at + n));
      data.set(this.#data.subarray(0, this.#at));
      this.#data = data;
    }
  }

  /** Writes a number, with room for it. */
  #push(x: number): void {
    this.#reserve(1);
    this.#data[this.#at++] = x;
  }

  /** The array `value`, named `name`: a `TypeError` where it is none. */
  #array(value: unknown, name: string): readonly unknown[] {
    if (!Array.isArray(value)) {
      throw new TypeError(`${this.#operation}: ${name} must be an array, not ${describe(value)}`);
    }
    return value;
  }

  /** The refusal of `x`, the integer `name`, which is no integer within ±(2⁵³ − 1): the native
   * module refuses it as it refuses every integer of a caller (rule N), with a `TypeError` or as
   * an overflow. */
  #notInteger(x: unknown, name: string): never {
    within(this.#operation, () => call(() => native.checked_integer(x, name)));
    throw new Error(`symcrys: the native module took ${describe(x)} as the integer ${name}`);
  }

  /** Writes the number `x`, named `name`. */
  number(x: unknown, name: string): void {
    if (typeof x !== 'number') {
      throw new TypeError(`${this.#operation}: ${name} must be a number, not ${describe(x)}`);
    }
    this.#push(x);
  }

  /** Writes the integer `x`, named `name`. */
  integer(x: unknown, name: string): void {
    if (!Number.isSafeInteger(x)) this.#notInteger(x, name);
    this.#push(x as number);
  }

  /** Writes the boolean `x`, named `name`. */
  boolean(x: unknown, name: string): void {
    if (typeof x !== 'boolean') {
      throw new TypeError(`${this.#operation}: ${name} must be a boolean, not ${describe(x)}`);
    }
    this.#push(x ? 1 : 0);
  }

  /** Writes the text `x`, named `name`, as its UTF-16 code units. */
  text(x: unknown, name: string): void {
    if (typeof x !== 'string') {
      throw new TypeError(`${this.#operation}: ${name} must be a string, not ${describe(x)}`);
    }
    this.#reserve(1 + x.length);
    this.#data[this.#at++] = x.length;
    for (let i = 0; i < x.length; i++) this.#data[this.#at++] = x.charCodeAt(i);
  }

  /** Writes the parts of a rational, each an integer. */
  #parts(numerator: unknown, denominator: unknown, name: string): void {
    if (!Number.isSafeInteger(numerator)) this.#notInteger(numerator, `the numerator of ${name}`);
    if (!Number.isSafeInteger(denominator)) this.#notInteger(denominator, `the denominator of ${name}`);
    this.#reserve(2);
    this.#data[this.#at++] = numerator as number;
    this.#data[this.#at++] = denominator as number;
  }

  /** Writes the exact number `x` that a caller passes, named `name`: a `Rational`. */
  rational(x: unknown, name: string): void {
    if (!(x instanceof Rational)) {
      throw new TypeError(`${this.#operation}: ${name} must be an instance of Rational, not ${describe(x)}`);
    }
    this.#parts(x.numerator, x.denominator, name);
  }

  /** Writes the rational `x` of a JSON form, named `name`: a `Rational`, or an object of a
   * numerator and a denominator, which the crate reduces. */
  rationalForm(x: unknown, name: string): void {
    if (typeof x !== 'object' || x === null || Array.isArray(x)) {
      throw new TypeError(
        `${this.#operation}: ${name} must be a Rational, an object of a numerator and a denominator, ` +
          `not ${describe(x)}`,
      );
    }
    const parts = x as { readonly numerator?: unknown; readonly denominator?: unknown };
    this.#parts(parts.numerator, parts.denominator, name);
  }

  /** Writes the list `value`, named `name`, each entry written by `entry` with its name,
   * `<of> j of name` (`entry j of name` by default). */
  list<T = unknown>(
    value: unknown,
    name: string,
    entry: (w: Input, x: T, name: string) => void,
    of = 'entry',
  ): void {
    const xs = this.#array(value, name);
    this.#push(xs.length);
    for (let j = 0; j < xs.length; j++) entry(this, xs[j] as T, `${of} ${j} of ${name}`);
  }

  /** Writes the option `value`: none for `undefined`, else the value written by `write`. */
  option<T = unknown>(value: unknown, write: (w: Input, x: T) => void): void {
    if (value === undefined) {
      this.#push(0);
    } else {
      this.#push(1);
      write(this, value as T);
    }
  }

  /** Writes the list `value` of `entries`, named `name`. */
  entries(value: unknown, name: string, entries: Entries): void {
    this.#entries(value, name, entries, -1);
  }

  /** Writes the list `value` of `entries`: the argument `name`, or its row `row` where `row` is
   * not below 0. Names are made only for a refusal, so that writing makes no text. */
  #entries(value: unknown, name: string, entries: Entries, row: number): void {
    const named = (): string => (row < 0 ? name : `row ${row} of ${name}`);
    if (!Array.isArray(value)) this.#array(value, named());
    const xs = value as readonly unknown[];
    const n = xs.length;
    this.#reserve(1 + (entries === 'numbers' || entries === 'integers' ? 1 : 2) * n);
    this.#data[this.#at++] = n;
    switch (entries) {
      case 'numbers':
        for (let j = 0; j < n; j++) {
          const x = xs[j];
          if (typeof x !== 'number') this.number(x, `entry ${j} of ${named()}`);
          this.#data[this.#at++] = x as number;
        }
        break;
      case 'integers':
        for (let j = 0; j < n; j++) {
          const x = xs[j];
          if (!Number.isSafeInteger(x)) this.#notInteger(x, `entry ${j} of ${named()}`);
          this.#data[this.#at++] = x as number;
        }
        break;
      case 'rationals':
        for (let j = 0; j < n; j++) {
          const x = xs[j];
          if (x instanceof Rational && Number.isSafeInteger(x.numerator) && Number.isSafeInteger(x.denominator)) {
            this.#data[this.#at++] = x.numerator;
            this.#data[this.#at++] = x.denominator;
          } else {
            this.rational(x, `entry ${j} of ${named()}`);
          }
        }
        break;
      case 'rationalForms':
        for (let j = 0; j < n; j++) this.rationalForm(xs[j], `entry ${j} of ${named()}`);
        break;
    }
  }

  /** Writes the list of numbers `value`, named `name`. */
  numbers(value: unknown, name: string): void {
    this.entries(value, name, 'numbers');
  }

  /** Writes the list of integers `value`, named `name`. */
  integers(value: unknown, name: string): void {
    this.entries(value, name, 'integers');
  }

  /** Writes the list of `Rational`s `value` that a caller passes, named `name`. */
  rationals(value: unknown, name: string): void {
    this.entries(value, name, 'rationals');
  }

  /** Writes the rows `value` of a matrix, named `name`, each a list of `entries` named
   * `row i of name`. */
  rows(value: unknown, name: string, entries: Entries): void {
    const xs = this.#array(value, name);
    this.#push(xs.length);
    for (let i = 0; i < xs.length; i++) this.#entries(xs[i], name, entries, i);
  }
}

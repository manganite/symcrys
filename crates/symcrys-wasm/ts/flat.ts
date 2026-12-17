// The results of the native module as flat data (`crates/MAPPING.md`, decision 20): the numbers
// of a result in one `Float64Array`, written by the native module (`src/flat.rs`) in the order in
// which the functions of the layer read them back here and reshape them into the values of the
// package. A number as it is, a boolean as 0 or 1, a text as its length in UTF-16 code units and
// the units, a list as its length and its entries, an option as 0 for none or 1 and the value, a
// rational as its numerator and its denominator, a struct as its fields in order. Reading
// reshapes and derives nothing: every value is the crate's.

import type { Rational } from './rational.js';
import { rationalOfParts } from './rational.js';

/** The reader of a flat result: the numbers, read in order from the first. */
export class Flat {
  readonly #data: Float64Array;
  #at = 0;

  constructor(data: Float64Array) {
    this.#data = data;
  }

  /** The next number. */
  number(): number {
    return this.#data[this.#at++] as number;
  }

  /** The next boolean. */
  boolean(): boolean {
    return this.number() !== 0;
  }

  /** The next text. */
  text(): string {
    const data = this.#data;
    const end = this.#at + 1 + (data[this.#at] as number);
    let text = '';
    for (let i = this.#at + 1; i < end; i++) text += String.fromCharCode(data[i] as number);
    this.#at = end;
    return text;
  }

  /** The next rational. */
  rational(): Rational {
    const numerator = this.number();
    return rationalOfParts(numerator, this.number());
  }

  /** The next list, each entry read by `entry`, not frozen. */
  list<T>(entry: (r: Flat) => T): T[] {
    const n = this.number();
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
    return this.number() === 0 ? undefined : value(this);
  }

  /** The next list of numbers, frozen. */
  numbers(): readonly number[] {
    const data = this.#data;
    const end = this.#at + 1 + (data[this.#at] as number);
    const out: number[] = [];
    for (let i = this.#at + 1; i < end; i++) out.push(data[i] as number);
    this.#at = end;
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
   * read are not all the numbers written, which no input causes. */
  static read<T>(data: Float64Array, value: (r: Flat) => T): T {
    const r = new Flat(data);
    const out = value(r);
    if (r.#at !== data.length) {
      throw new Error(
        `symcrys: a result of ${data.length} numbers was read as ${r.#at}: the layer and the native ` +
          'module of the package do not match',
      );
    }
    return out;
  }
}

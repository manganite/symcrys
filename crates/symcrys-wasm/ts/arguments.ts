// The checks of the layer in TypeScript (`crates/MAPPING.md`, decision 20): that an argument that
// is to be an object of the package is one, and the kind of an argument that a method takes in
// several kinds (rule S, decision 8: exact where every entry is a `Rational`, floating point
// otherwise, a mix refused); the native module checks the numbers and texts. And the arrays of
// numbers that the values of the package hold, frozen; the results of the native module are read
// by `flat.ts`.

import * as native from '../pkg/symcrys_wasm.js';
import { call, within } from './errors.js';
import { Rational } from './rational.js';
import { describe } from './values.js';

/** The kinds of the coefficients of a vector, as the native module reads them. */
export type Kind = 'indices' | 'exact' | 'float';

/** The argument `name` of `operation` that is to be an instance of `type`: a `TypeError` where it
 * is none. */
export function instance<T>(
  value: unknown,
  type: Function & { readonly prototype: T },
  name: string,
  operation: string,
): T {
  if (!(value instanceof type)) {
    throw new TypeError(`${operation}: ${name} must be an instance of ${type.name}, not ${describe(value)}`);
  }
  return value as T;
}

/** Whether an array holds a `Rational` at some depth. */
function holdsRational(value: readonly unknown[]): boolean {
  return value.some((x) => x instanceof Rational || (Array.isArray(x) && holdsRational(x)));
}

/** Whether every entry of an array, at every depth, is a `Rational`. */
function allRational(value: readonly unknown[]): boolean {
  return value.every((x) => x instanceof Rational || (Array.isArray(x) && allRational(x)));
}

/**
 * The kind of the array `name` of `operation` where the crate takes exact or floating-point
 * entries: `exact` where it holds only `Rational`s, `float` where it holds none, for the native
 * module to check its numbers; a `TypeError` for a mix.
 */
export function exactness(value: unknown, name: string, operation: string): 'exact' | 'float' {
  if (!Array.isArray(value) || !holdsRational(value)) return 'float';
  if (allRational(value)) return 'exact';
  throw new TypeError(
    `${operation}: ${name} is exact where every entry is a Rational and in floating point where ` +
      'every entry is a number, not a mix of both',
  );
}

/**
 * The array `name` of `operation` whose entries, at every depth, are to be `Rational`s: a
 * `TypeError` for an entry that is none; a value that is no array the native module refuses.
 */
export function exact(value: unknown, name: string, operation: string): unknown {
  if (Array.isArray(value)) {
    value.forEach((x, i) => {
      if (!Array.isArray(x)) instance(x, Rational, `entry ${i} of ${name}`, operation);
      else exact(x, `entry ${i} of ${name}`, operation);
    });
  }
  return value;
}

/** The object of the fields, `name`, of which a constructor of `operation` makes a value: a
 * `TypeError` for a value that is no object; the native module checks the fields. */
export function fields<T extends object>(value: unknown, name: string, operation: string): Partial<T> {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new TypeError(`${operation}: ${name} must be an object, not ${describe(value)}`);
  }
  return value as Partial<T>;
}

/** The options object of `operation`, whose options are `names`: a `TypeError` for a value that
 * is no plain object (an array, a `Map`, an instance of a class, an object whose options would be
 * inherited through its prototype) and for an option of another name, which `operation` does not
 * take. Every function of the package with options reads them here, the query of `settingWith`
 * included. */
export function options<T extends object>(
  value: T | undefined,
  operation: string,
  names: readonly (keyof T & string)[],
): Partial<T> {
  if (value === undefined) return {};
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new TypeError(`${operation}: the options must be an object, not ${describe(value)}`);
  }
  const prototype: unknown = Object.getPrototypeOf(value);
  if (prototype !== Object.prototype && prototype !== null) {
    const what = describe(value);
    throw new TypeError(
      `${operation}: the options must be a plain object of their own properties, not ` +
        (what === 'an object' ? 'an object with a prototype of its own' : what),
    );
  }
  for (const name of Object.keys(value)) {
    if (!(names as readonly string[]).includes(name)) {
      throw new TypeError(
        `${operation}: the options have no option ${name}: the options are ${names.join(', ')}`,
      );
    }
  }
  return value;
}

/** The object of the JSON form of a `type`, `form`, that `operation` reads: a `TypeError` for a
 * value that is no object. */
export function jsonObject(
  json: unknown,
  type: string,
  form: string,
  operation: string,
): Record<string, unknown> {
  if (typeof json !== 'object' || json === null || Array.isArray(json)) {
    throw new TypeError(
      `${operation}: the JSON form of a ${type} is an object ${form}, not ${describe(json)}`,
    );
  }
  return json as Record<string, unknown>;
}

/** A row of numbers, frozen. */
export function numbers(values: readonly number[]): readonly number[] {
  return Object.freeze([...values]);
}

/** The rows of numbers, frozen. */
export function rows(values: readonly (readonly number[])[]): readonly (readonly number[])[] {
  return Object.freeze(values.map(numbers));
}

/**
 * The integer `name` of a JSON form that the reader `operation` reads, checked by the native module
 * as the integers of a caller are (rule N): a `TypeError` for a value that is no integer, a
 * `SymcrysError` of the kind `Overflow` beyond ±(2⁵³ − 1); and a `RangeError` below `least`.
 */
export function jsonInteger(value: unknown, name: string, operation: string, least?: number): number {
  const n = within(operation, () => call(() => native.json_integer(value, name)));
  if (least !== undefined && n < least) {
    throw new RangeError(`${operation}: ${name} is ${n}, and is ${least} or more`);
  }
  return n;
}

/** The array `name` of integers of a JSON form, each read by {@link jsonInteger}: a `TypeError`
 * for a value that is no array. */
export function jsonIntegers(value: unknown, name: string, operation: string, least?: number): readonly number[] {
  if (!Array.isArray(value)) {
    throw new TypeError(`${operation}: ${name} must be an array of integers, not ${describe(value)}`);
  }
  return Object.freeze(value.map((x: unknown, i) => jsonInteger(x, `entry ${i} of ${name}`, operation, least)));
}

/** The 0-based index `name` of a JSON form into a list of `count` entries: a `RangeError` for one
 * not below it. */
export function jsonIndex(value: unknown, name: string, count: number, operation: string): number {
  const n = jsonInteger(value, name, operation, 0);
  if (n >= count) {
    throw new RangeError(`${operation}: ${name} is ${n}, and indexes ${count} entries: it is below ${count}`);
  }
  return n;
}

/** The string of one character `name` of a JSON form: a `TypeError` for a value that is no string,
 * a `RangeError` for a string of another length. */
export function jsonLetter(value: unknown, name: string, operation: string): string {
  if (typeof value !== 'string') {
    throw new TypeError(`${operation}: ${name} must be a string, not ${describe(value)}`);
  }
  const length = [...value].length;
  if (length !== 1) {
    throw new RangeError(`${operation}: ${name} is '${value}', of ${length} characters: it is one`);
  }
  return value;
}

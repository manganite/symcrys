// What the classes of the layer share and no caller sees: the description of a value in a
// refusal, the refusal of a value of another type, of an argument that is no instance of its class,
// of a method of other dimensions and of a JSON form that is no object, the token by which the layer makes an instance
// of the data the crate gave, the freezing of the data an instance holds, the equality of the
// arrays and points it holds, and the optional fields of its JSON form. The module
// imports nothing at run time (the type `Rational` only), so that every module, `Rational`
// included, imports these from here without a cycle.

import type { Rational } from './rational.js';

/** A value of a caller as a refusal names it: its `typeof`, `null`, an array, an instance of its
 * class, or an object. */
export function describe(value: unknown): string {
  if (value === null) return 'null';
  if (Array.isArray(value)) return 'an array';
  if (typeof value !== 'object') return typeof value;
  const name: unknown = Object.getPrototypeOf(value)?.constructor?.name;
  return typeof name === 'string' && name !== '' && name !== 'Object' ? `an instance of ${name}` : 'an object';
}

/** Whether a value is of a type, by its `typeof`, or an array. */
const IS = {
  array: (value: unknown): value is readonly unknown[] => Array.isArray(value),
  boolean: (value: unknown): value is boolean => typeof value === 'boolean',
  number: (value: unknown): value is number => typeof value === 'number',
  string: (value: unknown): value is string => typeof value === 'string',
} as const;

/** The types that {@link typed} checks. */
interface Types {
  readonly array: readonly unknown[];
  readonly boolean: boolean;
  readonly number: number;
  readonly string: string;
}

/** The value `name` of `operation`, an argument, an entry of one or a field of a JSON form, that is
 * to be of the type `type`: a `TypeError` where it is of another. Every array, boolean, number and
 * string that the layer checks is refused here, in the text of the native module for those it
 * checks (`src/boundary.rs`), but for a vector or a point of a caller, which is taken in several
 * types: its refusal names them all (`arrayInput` of `ts/vectors.ts`). */
export function typed<K extends keyof Types>(value: unknown, type: K, name: string, operation: string): Types[K] {
  if (!IS[type](value)) {
    throw new TypeError(`${operation}: ${name} must be ${type === 'array' ? 'an' : 'a'} ${type}, not ${describe(value)}`);
  }
  return value as Types[K];
}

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

/** So many of a thing as a refusal counts them: `1 entry`, `2 entries`, `0 indices`. */
export function counted(n: number, one: string, many = `${one}s`): string {
  return `${n} ${n === 1 ? one : many}`;
}

/** The refusal of `operation`, a method that the crate has for `values` only, named with their
 * dimensions (`'directions of dimension 3'`), asked of a value of dimension `n`: a `RangeError`, in
 * the one text of every such method, the native module's included (`src/arrays.rs`). */
export function onlyOf(values: string, n: number, operation: string): RangeError {
  return new RangeError(`${operation}: the crate has this for ${values} only, not of dimension ${n}`);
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
      `${operation}: the JSON form of ${type} is an object ${form}, not ${describe(json)}`,
    );
  }
  return json as Record<string, unknown>;
}

/**
 * The token of the layer: a constructor called with it first takes the data that follow as the
 * crate gave them, without a further call of the crate. No caller has it.
 */
export const GIVEN: unique symbol = Symbol('given');

/** An instance of `type` of the data the crate gave, made by its constructor with {@link GIVEN}. */
export function given<T>(type: Function & { readonly prototype: T }, ...data: unknown[]): T {
  return Reflect.construct(type, [GIVEN, ...data]) as T;
}

/** Freezes arrays and plain objects and everything in them (the data of an instance, the data of
 * an error); instances of the package are frozen already. */
export function frozen<T>(value: T): T {
  if (typeof value === 'object' && value !== null && !Object.isFrozen(value)) {
    for (const inner of Object.values(value)) frozen(inner);
    Object.freeze(value);
  }
  return value;
}

/** Whether two arrays of numbers, or of arrays of them, hold the same numbers. */
export function sameNumbers(a: readonly unknown[], b: readonly unknown[]): boolean {
  return (
    a.length === b.length &&
    a.every((x, i) => {
      const y = b[i];
      return Array.isArray(x) && Array.isArray(y) ? sameNumbers(x, y) : x === y;
    })
  );
}

/** Whether two coordinates of points, or two distances, each a `number` in floating point or an
 * exact `Rational`, are equal: of one kind, and equal as it compares. */
export function sameCoordinate(x: unknown, y: unknown): boolean {
  return typeof x === 'number' || typeof y === 'number' ? x === y : (x as Rational).equals(y as Rational);
}

/** Whether two points are equal: of one dimension, coordinate by coordinate as
 * {@link sameCoordinate} compares them, so that points of different kinds never are. Every
 * equality of points compares them here. */
export function samePoint(a: readonly unknown[], b: readonly unknown[]): boolean {
  return a.length === b.length && a.every((x, i) => sameCoordinate(x, b[i]));
}

/** A property `name` of the value, or none where it is `undefined`: an optional field of a JSON
 * form, which is absent where the value has none. Every optional field of a JSON form is written
 * here. */
export function optional<K extends string, V>(name: K, value: V | undefined): { [P in K]?: V } {
  return (value === undefined ? {} : { [name]: value }) as { [P in K]?: V };
}

/** Whether two optional values are equal: both absent, or both present and equal as `same`
 * compares them. Every equality of an optional field compares it here. */
export function sameOptional<T>(a: T | undefined, b: T | undefined, same: (x: T, y: T) => boolean): boolean {
  return a === undefined || b === undefined ? a === b : same(a, b);
}

/** Whether two optional arrays of rationals are equal, each rational by its `equals`. */
export function sameRationals(a: readonly Rational[] | undefined, b: readonly Rational[] | undefined): boolean {
  return sameOptional(a, b, (x, y) => x.length === y.length && x.every((r, i) => r.equals(y[i] as Rational)));
}

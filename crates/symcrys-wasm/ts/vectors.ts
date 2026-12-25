// The kinds of argument of a question of directions, faces and points (`crates/MAPPING.md`,
// rule S): a lattice direction or the Miller indices of a face, or an array, exact or in floating
// point (decision 8), told apart by the layer as the native module reads them; each argument is
// named by one name in all its refusals.

import { exactness } from './arguments.js';
import type { Kind } from './arguments.js';
import { Flat, Input } from './flat.js';
import { Hkl, Uvw } from './indices.js';
import type { Rational } from './rational.js';
import { describe } from './values.js';

/** The kind of a vector of direct space that a caller passes as `name`, and its input. */
export function directInput(value: unknown, name: string, operation: string): [Kind, Float64Array] {
  if (value instanceof Uvw) return ['indices', vectorInput('indices', value.indices, name, operation)];
  return arrayInput(value, name, `${name} must be an instance of Uvw or an array`, operation);
}

/** The kind of a vector of reciprocal space that a caller passes as `name`, and its input. */
export function reciprocalInput(value: unknown, name: string, operation: string): [Kind, Float64Array] {
  if (value instanceof Hkl) return ['indices', vectorInput('indices', value.indices, name, operation)];
  return arrayInput(value, name, `${name} must be an instance of Hkl or an array`, operation);
}

// `crates/MAPPING.md`, decision 8.
/** The kind of a point that a caller passes to `operation`, exact where its coordinates are
 * `Rational`s, in floating point where they are numbers, and its input: a
 * `TypeError` for a value that is no array, or a mix. Every question of a point reads it here. */
export function pointInput(value: unknown, operation: string): ['exact' | 'float', Float64Array] {
  return arrayInput(value, 'the point', 'the point must be an array', operation) as ['exact' | 'float', Float64Array];
}

/** The kind and the input of the values of parameters that a caller passes to `operation`, read as
 * {@link pointInput} reads a point. */
export function valuesInput(value: unknown, operation: string): ['exact' | 'float', Float64Array] {
  return arrayInput(value, 'the vector of values', 'the vector of values must be an array', operation) as ['exact' | 'float', Float64Array];
}

/** The kind of an array of numbers or `Rational`s, `name`, and its input; a `TypeError`, saying
 * what it must be, for any other value. */
function arrayInput(value: unknown, name: string, must: string, operation: string): [Kind, Float64Array] {
  if (!Array.isArray(value)) {
    throw new TypeError(`${operation}: ${must} of numbers or Rationals, not ${describe(value)}`);
  }
  const kind = exactness(value, name, operation);
  return [kind, vectorInput(kind, value, name, operation)];
}

/** The input of a vector `value` of the kind `kind`, the argument `name` of `operation`, as the
 * native module reads it (`Coefficients` of `src/vectors.rs`): integer indices, `Rational`s or
 * numbers. */
export function vectorInput(kind: Kind, value: unknown, name: string, operation: string): Float64Array {
  return Input.of(operation, (w) => w.entries(value, name, ENTRIES[kind]));
}

/** The image that the crate gave of an argument of the kind `kind`: in floating point as numbers,
 * else exact as `Rational`s. Every image of a point or a vector is read here. */
export function imageOf(kind: Kind, data: Float64Array): readonly Rational[] | readonly number[] {
  return kind === 'float' ? Flat.read(data, (r) => r.numbers()) : Flat.read(data, (r) => r.rationals());
}

/** The entries of each kind of vector. */
const ENTRIES = { indices: 'integers', exact: 'rationals', float: 'numbers' } as const;

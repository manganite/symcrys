// The kinds of argument of a question of directions and faces (`crates/MAPPING.md`, rule S): a
// lattice direction or the Miller indices of a face, or an array, exact or in floating point
// (decision 8), told apart by the layer as the native module reads them.

import { exactness } from './arguments.js';
import type { Kind } from './arguments.js';
import { Input } from './flat.js';
import { Hkl, Uvw } from './indices.js';
import { describe } from './values.js';

/** The kind and the coefficients of a vector of direct space that a caller passes. */
export function directArgument(value: unknown, name: string, operation: string): [Kind, unknown] {
  if (value instanceof Uvw) return ['indices', value.indices];
  return [vectorKind(value, `${name} must be an instance of Uvw or an array`, operation), value];
}

/** The kind and the coefficients of a vector of reciprocal space that a caller passes. */
export function reciprocalArgument(
  value: unknown,
  name: string,
  operation: string,
): [Kind, unknown] {
  if (value instanceof Hkl) return ['indices', value.indices];
  return [vectorKind(value, `${name} must be an instance of Hkl or an array`, operation), value];
}

/** The kind of a vector given as an array; a `TypeError`, saying what it must be, for any other
 * value. */
function vectorKind(value: unknown, must: string, operation: string): Kind {
  if (!Array.isArray(value)) {
    throw new TypeError(`${operation}: ${must} of numbers or Rationals, not ${describe(value)}`);
  }
  return exactness(value, 'the vector', operation);
}

/** The input of a vector `value` of the kind `kind`, the argument `name` of `operation`, as the
 * native module reads it (`Coefficients` of `src/vectors.rs`): integer indices, `Rational`s or
 * numbers. */
export function vectorInput(kind: Kind, value: unknown, name: string, operation: string): Float64Array {
  return Input.of(operation, (w) => w.entries(value, name, ENTRIES[kind]));
}

/** The entries of each kind of vector. */
const ENTRIES = { indices: 'integers', exact: 'rationals', float: 'numbers' } as const;

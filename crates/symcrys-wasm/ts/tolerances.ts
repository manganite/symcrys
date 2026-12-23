// The constants of the module `tolerances` of the crate and `EPSILON` (`crates/MAPPING.md`,
// "Tolerances", decision 13): read from the crate once, when the entry of the package has
// initialised the native module (`initialise`), into the frozen namespace `tolerances` and the
// constant `EPSILON`. A tolerance is a number, its kind given by the parameter that takes it.

import * as native from '../pkg/symcrys_wasm.js';
import { call } from './errors.js';

/**
 * The default of every tolerance, 10⁻⁵: operations written to 6 decimals form a group within it in
 * any orientation.
 *
 * @example
 * ```ts
 * import { EPSILON } from 'symcrys';
 *
 * EPSILON; // => 1e-5
 * ```
 */
// Assigned once, by `initialise`, before the import of the package resolves.
export let EPSILON: number;

/**
 * The numeric bounds behind the results and errors of the package.
 *
 * Numbers in floating point are compared within the `tolerance` that is passed to a call, or within
 * {@link EPSILON}, 10⁻⁵, where none is passed. The bounds here are fixed: which decimals are read
 * as fractions, when a cell is degenerate, when a group made of Cartesian matrices is exact, how
 * large a group or a list can be, and, as `<KIND>_TOLERANCE_BOUND`, the bound that a tolerance of
 * each kind must lie below; the conventions state their reasons. Frozen.
 *
 * Guide: {@link https://manganite.github.io/symcrys/numbers.html#tolerances | Tolerances}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#tolerances | Tolerances}, {@link https://manganite.github.io/symcrys/conventions.html#bounds | Bounds}, {@link https://manganite.github.io/symcrys/conventions.html#fractions-written-to-rounding | Fractions written to rounding}, {@link https://manganite.github.io/symcrys/conventions.html#translations-written-as-decimals | Translations written as decimals}.
 *
 * @example
 * ```ts
 * import { tolerances } from 'symcrys';
 *
 * tolerances.CRYSTAL_CLASS_ORDER; // => 48
 * Object.isFrozen(tolerances); // => true
 * ```
 */
export const tolerances: {
  /**
   * The largest order of a group given by its operations, Cartesian or modulo the translations of
   * its lattice: the icosahedral point groups with time reversal have 240 elements.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.CALLER_GROUP_ORDER; // => 240
   * ```
   */
  readonly CALLER_GROUP_ORDER: number;
  /**
   * The largest order of a crystal class: `m-3m` has 48 operations.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.CRYSTAL_CLASS_ORDER; // => 48
   * ```
   */
  readonly CRYSTAL_CLASS_ORDER: number;
  /**
   * Two matrices computed from an exact group of Cartesian operations stand for the same element
   * where they differ by less than this per entry; an element of such a group is described within
   * it.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.EXACT_GROUP_MATCH > 0; // => true
   * ```
   */
  readonly EXACT_GROUP_MATCH: number;
  /**
   * The largest number of passes of the averaging that replaces a group of Cartesian matrices by
   * the exact group near them; one that needs more is refused.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.EXACT_GROUP_PASSES; // => 50
   * ```
   */
  readonly EXACT_GROUP_PASSES: number;
  /**
   * How exact the group is that replaces a group of Cartesian matrices: orthogonal and closed under
   * products to this per entry.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.EXACT_GROUP_RESIDUAL; // => 1e-9
   * ```
   */
  readonly EXACT_GROUP_RESIDUAL: number;
  /**
   * A cell is degenerate, and refused, where V/(abc), the volume over the product of the edge
   * lengths, is at most this; in the plane the area over ab, sin γ.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.FLAT_CELL_RATIO; // => 1e-6
   * ```
   */
  readonly FLAT_CELL_RATIO: number;
  /**
   * The bound of a tolerance of operations, √2/6 ≈ 0.236: a matrix lies within a smaller tolerance
   * of at most one operation of a group, of those with and of those without time reversal.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.HALF_LEAST_DISTANCE === Math.SQRT2 / 6; // => true
   * ```
   */
  readonly HALF_LEAST_DISTANCE: number;
  /**
   * The largest count that an error gives, 2⁵³ − 1, up to which a `number` tells every integer from
   * the next (`Number.MAX_SAFE_INTEGER`); it stands for a larger one as well.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.LARGEST_EXACT_COUNT === Number.MAX_SAFE_INTEGER; // => true
   * ```
   */
  readonly LARGEST_EXACT_COUNT: number;
  /**
   * The largest order of a point group of one dimension: `m` has 2 operations.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.LINE_POINT_GROUP_ORDER; // => 2
   * ```
   */
  readonly LINE_POINT_GROUP_ORDER: number;
  /**
   * The largest order of a magnetic point group: the grey group `m-3m1'` has 96 operations.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.MAGNETIC_POINT_GROUP_ORDER; // => 96
   * ```
   */
  readonly MAGNETIC_POINT_GROUP_ORDER: number;
  /**
   * Two elements that Cartesian operations generate are taken for one operation with two errors,
   * and the operations refused, where they are closer than this many times the tolerance, at most
   * `HALF_LEAST_DISTANCE`.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.NEAR_COPIES_FACTOR; // => 10
   * ```
   */
  readonly NEAR_COPIES_FACTOR: number;
  /**
   * The largest order of a plane point group: `6mm` has 12 operations.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.PLANE_POINT_GROUP_ORDER; // => 12
   * ```
   */
  readonly PLANE_POINT_GROUP_ORDER: number;
  /**
   * The most symmetry elements, of every kind together, that one call lists for a box; a box that
   * meets more is refused.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.SYMMETRY_ELEMENT_COUNT; // => 1000000
   * ```
   */
  readonly SYMMETRY_ELEMENT_COUNT: number;
  /**
   * The largest denominator of a fraction written to rounding (`WRITTEN_FRACTION_EPSILON`): 0.375
   * is 3/8.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.WRITTEN_FRACTION_DENOMINATOR; // => 1000
   * ```
   */
  readonly WRITTEN_FRACTION_DENOMINATOR: number;
  /**
   * How near a number in floating point lies to a fraction with a denominator of at most
   * `WRITTEN_FRACTION_DENOMINATOR` where it is read as this fraction, whatever the tolerance:
   * 0.333333333 is 1/3, a fraction written to rounding.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.WRITTEN_FRACTION_EPSILON; // => 1e-9
   * ```
   */
  readonly WRITTEN_FRACTION_EPSILON: number;
  /**
   * The denominator with which the translation part of an operation is read from decimals
   * ({@link SymOp.read}, {@link SymOp.parse}): each component is a multiple of 1/24.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.WRITTEN_TRANSLATION_DENOMINATOR; // => 24
   * ```
   */
  readonly WRITTEN_TRANSLATION_DENOMINATOR: number;
  /**
   * The least number of decimals with which a number in the translation part of an operation is
   * read as the multiple of 1/24 whose rounding it is: 0.333 is 1/3, 0.33 is refused.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.WRITTEN_TRANSLATION_PLACES; // => 3
   * ```
   */
  readonly WRITTEN_TRANSLATION_PLACES: number;
  /**
   * The bound of a tolerance of Cartesian operations, of an orthogonal matrix, and of the matrix of
   * a change of coordinates read from decimals, which measures the difference of an entry:
   * `HALF_LEAST_DISTANCE`.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.OPERATIONS_TOLERANCE_BOUND === tolerances.HALF_LEAST_DISTANCE; // => true
   * ```
   */
  readonly OPERATIONS_TOLERANCE_BOUND: number;
  /**
   * The bound of a tolerance of a Cartesian direction, which measures the distance of the unit
   * vector from a symmetry axis or a mirror plane, the sine of the angle between them.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.DIRECTIONS_TOLERANCE_BOUND; // => 1
   * ```
   */
  readonly DIRECTIONS_TOLERANCE_BOUND: number;
  /**
   * The bound of a tolerance of a point in floating point, 1/2, which measures the difference of a
   * coordinate in the basis of the lattice, in units of the cell edge.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.POINTS_TOLERANCE_BOUND > 0; // => true
   * ```
   */
  readonly POINTS_TOLERANCE_BOUND: number;
  /**
   * The bound of a tolerance of a cell under operations that must keep it, 1, which measures the
   * change of its metric: the largest entry of `|RᵀR − 1|` for an operation R in Cartesian
   * coordinates.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.METRIC_TENSORS_TOLERANCE_BOUND > 0; // => true
   * ```
   */
  readonly METRIC_TENSORS_TOLERANCE_BOUND: number;
  /**
   * The bound of a tolerance of the intrinsic symmetry of a tensor, 1, which measures the
   * difference of two components that it makes equal, up to the sign, relative to the largest
   * component, and twice the value of one that it forbids.
   *
   * @example
   * ```ts
   * import { tolerances } from 'symcrys';
   *
   * tolerances.COMPONENTS_TOLERANCE_BOUND > 0; // => true
   * ```
   */
  readonly COMPONENTS_TOLERANCE_BOUND: number;
} = {} as typeof tolerances;

/** Reads the constants of the crate once the native module is initialised; called by the entries
 * of the package, once or more. */
export function initialise(): void {
  if (Object.isFrozen(tolerances)) return;
  const { EPSILON: epsilon, ...bounds } = call(() => native.tolerance_constants());
  EPSILON = epsilon;
  Object.assign(tolerances, bounds);
  Object.freeze(tolerances);
}

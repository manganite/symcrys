// The constants of the module `tolerances` of the crate and `EPSILON` (`crates/MAPPING.md`,
// "Tolerances", decision 13): read from the crate once, when the entry of the package has
// initialised the native module (`initialise`), into the frozen namespace `tolerances` and the
// constant `EPSILON`. A tolerance is a number, its kind given by the parameter that takes it.

import * as native from '../pkg/symcrys_wasm.js';
import { call } from './errors.js';

/**
 * The default of every tolerance, 10⁻⁵: a tolerance that a caller does not pass is this.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/constant.EPSILON.html | EPSILON} of the
 * crate.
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
 * The numeric bounds behind the results and errors of the crate, and the bound of each kind of
 * tolerance (`<KIND>_TOLERANCE_BOUND`): a tolerance of a kind must lie above 0 and below its
 * bound. Frozen.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/tolerances/index.html | tolerances} of the
 * crate, where each bound gives its derivation or reason.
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
   * The largest order of a group of operations given by a caller: the icosahedral point groups
   * with time reversal have 240 elements.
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
   * The largest deviation per entry of an element of a group made exact from the exact
   * operation, so that an element is described within it.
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
   * The largest number of passes of the averaging that makes a group of Cartesian operations
   * exact.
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
   * A group made exact must be orthogonal and closed under products to this per entry.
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
   * A cell is degenerate where V/(abc), in the plane sin γ, is at most this.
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
   * Half of √2/3, below the distance per entry of two operations of one time reversal of a group
   * whose rotations have order at most 6: the bound of a tolerance of operations.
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
   * 2⁵³ − 1, the largest count an error gives, held exactly by a `number`.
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
   * Two elements of a closure closer than this many times the tolerance are one operation
   * collected twice with different errors.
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
   * The most symmetry elements a box may meet, of every kind together.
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
   * The largest denominator of a fraction written to rounding (`WRITTEN_FRACTION_EPSILON`): every
   * decimal fraction of three places has such a denominator.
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
   * A number within this of a fraction with a denominator of at most
   * `WRITTEN_FRACTION_DENOMINATOR` is that fraction written to rounding, whatever the tolerance:
   * 0.333333333 is 1/3.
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
   * The denominator of the translation part of an operation given as decimals (`SymOp.read`,
   * `SymOp.parse`): each component is a multiple of 1/24.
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
   * The bound of a tolerance of operations, per matrix entry: `HALF_LEAST_DISTANCE`.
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
   * The bound of a tolerance of directions, by the distance of a unit vector.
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
   * The bound of a tolerance of points.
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
   * The bound of a tolerance of metric tensors.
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
   * The bound of a tolerance of the components of tensors.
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

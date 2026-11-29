/**
 * Numeric tolerances, in one place. The values differ on purpose: each gates a different quantity.
 * The tolerance a caller passes is one contract for every function (docs/conventions.md,
 * "Tolerances"): one option, one metric per kind of object, one check.
 */

import { shown } from './checks.js';

/**
 * The default tolerance of every function that compares numbers a caller passes in (operations,
 * directions, points): two numbers closer than this count as equal, in the metric of their kind
 * (docs/conventions.md, "Tolerances"). Operations rounded to 6 decimals pass with it in any
 * orientation; rounded to n decimals they need about 10^(1−n).
 */
export const EPSILON = 1e-5;

/**
 * During group closure, an entry closer than this to one of the exact values in `SNAP_VALUES`
 * (linalg.ts) is replaced by it, so rounding errors cannot accumulate over repeated products.
 */
export const SNAP_EPSILON = 1e-9;

/** The tolerance of a function that compares numbers a caller passes in. */
export interface ToleranceOptions {
  /**
   * Two numbers closer than this count as equal; default `EPSILON` (10⁻⁵). It is measured per
   * matrix entry for operations, as the distance of unit vectors for directions and per coordinate
   * modulo the lattice for points (docs/conventions.md, "Tolerances").
   */
  readonly tolerance?: number;
}

/**
 * The upper bound of the tolerance per kind of object, above which it says nothing: two distinct
 * operations A, B of a crystallographic point group differ in some entry by at least √2/3 ≈ 0.47 in
 * any orthonormal frame (‖A − B‖ = ‖1 − A⁻¹B‖ ≥ √2 in the Frobenius norm, the least for a sixfold
 * rotation), so 0.1 keeps them apart; two unit vectors are at most 2 apart; two points modulo the
 * lattice at most 1/2 per coordinate; an entry of RᵀR − 1, the deviation of an operation from keeping
 * the metric of a cell, that a tolerance should decide is at most of the order of 1.
 */
export const TOLERANCE_BOUND = Object.freeze({ operations: 0.1, directions: 1, points: 0.5, metric: 1 });

/**
 * The tolerance of the options, checked: a finite number above 0 and below the bound of the kind
 * of object it measures; the default `EPSILON`.
 */
export function toleranceOf(options: ToleranceOptions | undefined, kind: keyof typeof TOLERANCE_BOUND): number {
  // Only a missing tolerance takes the default; null is a wrong value, not a missing one.
  const t: unknown = options?.tolerance === undefined ? EPSILON : options.tolerance;
  const bound = TOLERANCE_BOUND[kind];
  if (!(typeof t === 'number' && t > 0 && t < bound)) {
    throw new RangeError(`The tolerance must be a number above 0 and below ${bound}, not ${shown(t)}`);
  }
  return t;
}

/**
 * Making a group of a caller exact (`idealGroup`, closure.ts): a product is matched to the nearest
 * element of the group, which must lie closer than `PRODUCT_MATCH` per entry (distinct operations
 * of a point group differ by at least √2/3 ≈ 0.47 in some entry, so a nearer one is the product);
 * the averaging has settled when no entry changes by `IDEAL_SETTLED` or more in a pass, and fails
 * if after `IDEAL_PASSES` passes an entry still changes by `IDEAL_UNSETTLED` (it settles in one to
 * six passes for every point group, exact or rounded); entries within `IDEAL_SNAP` of an exact value
 * are set to it, which catches the rounding of the last bits but not a group turned by a small
 * angle.
 */
export const PRODUCT_MATCH = 0.25;
export const IDEAL_SETTLED = 1e-15;
export const IDEAL_UNSETTLED = 1e-12;
export const IDEAL_PASSES = 50;
export const IDEAL_SNAP = 1e-12;

/**
 * The postconditions of an exact group (`idealGroup`): every product of two of its matrices lies
 * within this, per entry, of the element of the product table, and RᵀR of every matrix within it of
 * the identity. An exact group settles to about 10⁻¹²; a result beyond 10⁻⁹ did not settle into a
 * group of orthogonal matrices, however small the last step of the iteration was.
 */
export const IDEAL_RESIDUAL = 1e-9;

/**
 * The largest pivot threshold of a tensor form (tensorForm.ts, `reduce`): the threshold is raised
 * up to this only in a general orientation, when components of the order of 10⁻⁷ would otherwise be
 * taken for independent ones; a genuine pivot of a form of a point group is far larger.
 */
export const MAX_PIVOT_THRESHOLD = 1e-2;

// --- internal tolerances of the computations -------------------------------------------------------
//
// The constants below are fixed: no option changes them. Most gate numbers that symcrys computes
// itself; some gate a caller's input where only rounding is at stake (an integer matrix, a singular
// basis, a flat cell). They sit far below anything a crystallographic quantity can differ by and far
// above the rounding of a double (about 10⁻¹⁶ relative), so they decide nothing but rounding. One
// convention: a difference strictly below the constant counts as equal or as zero (`<`), and a bound
// that refuses (a singular matrix, a flat cell) refuses a value on it too. Every literal tolerance of
// the library is one of these.

/**
 * A computed number within this of an integer is that integer: the entries of a matrix W in the
 * lattice basis computed from Cartesian matrices (pointGroups.ts, `integer`), or passed as the
 * integer `matrix` of an operation (cell.ts, `residualOperationsOf`).
 */
export const INTEGER_EPSILON = 1e-9;

/**
 * Two numbers that are equal in exact arithmetic and computed in floating point from exact data (the
 * operations of a group of symcrys, integer indices, rational coordinates) agree within this, and
 * such a number within this of zero is zero.
 */
export const ROUNDING_EPSILON = 1e-9;

/**
 * A number of a caller within `EXACT_FRACTION_EPSILON` of a fraction with a denominator of at most
 * this is that fraction exactly, whatever the tolerance (changeOfCoordinates: 1/16 stays 1/16 at a
 * tolerance of 0.05, where the simplest fraction within the tolerance would be 1/9). A number
 * without one lies so close to such a fraction with a chance of about 10⁶ · 10⁻⁹ = 10⁻³.
 */
export const EXACT_DENOMINATOR = 1000;

/**
 * A number of a caller is a fraction written to rounding when it lies within this of the fraction
 * (with a denominator of at most `EXACT_DENOMINATOR`): 2/3 written to ten digits is 2/3.
 */
export const EXACT_FRACTION_EPSILON = 1e-9;

/**
 * The slack of the test q³ · tolerance ≤ 1 + this that decides the largest denominator q a
 * tolerance carries (changeOfCoordinates), so that the tolerance is read as written: 0.008 is
 * 1/125 and carries 5, though the double 0.008 lies just above 1/125 (125 · 0.008 rounds to 1). The
 * test is a product of doubles, which rounds alike in every engine; a tolerance written with seven
 * significant digits or fewer is read as written above 5 · 10⁻²³.
 */
export const DENOMINATOR_BOUND_SLACK = 4 * Number.EPSILON;

/**
 * The relative margin by which the start of the search for the largest denominator lies above
 * 1/∛tolerance (changeOfCoordinates): far above the error of `Math.cbrt`, which differs between
 * engines by a few ulps, so that the start is never below the bound.
 */
export const DENOMINATOR_START_MARGIN = 1e-12;

/**
 * The margin of a floor, a ceiling or a closed interval taken of a number that is exact up to
 * rounding (a rational turned into a double): the translates of a symmetry element that meet a box
 * and the class of a line (spaceGroups/cell.ts), so that a boundary value counts as inside.
 */
export const BOUNDARY_EPSILON = 1e-12;

/**
 * The products of an exact group (`idealGroup`, orthogonal to about 10⁻¹²) are found in it per
 * entry within this (siteSymmetry.ts, the orbit of a list of a caller); distinct operations of a
 * point group differ by at least √2/3 ≈ 0.47 in some entry.
 */
export const EXACT_PRODUCT_EPSILON = 1e-6;

/**
 * The relative slack of the condition |a·b| ≤ a·a/2 of a reduced basis of the plane, for rounding
 * (spaceGroups/positions.ts, `reducedBasis`): a hexagonal cell has |a·b| = a·a/2 exactly.
 */
export const REDUCED_SLACK = 1e-9;

/**
 * The Jacobi rotations of the operator norm (linalg.ts, `operatorNorm`) stop when the off-diagonal
 * entries of MᵀM sum to at most this times its diagonal, which is diagonal to the last bit then.
 */
export const JACOBI_SETTLED = 1e-30;

/**
 * The ratio |det| / (product of the column lengths) below which a matrix counts as singular; for a
 * cell it is V/(abc), for a plane cell the area over ab. One criterion for `inverse`, the cell
 * functions and the plane bases (linalg.ts, `isSingular`; spaceGroups/planeLattice.ts;
 * spaceGroups/positions.ts). It depends neither on the unit of the entries nor on the lengths of the
 * columns relative to each other.
 */
export const SINGULAR_RATIO = 1e-9;

/**
 * A cell is flat when V/(abc) (in the plane sin γ, the area over ab) is below this: `isValidCell`
 * compares its square, the radicand 1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ, with
 * `FLAT_CELL_RADICAND`, and `latticeFromParameters` of the plane refuses such a γ.
 */
export const FLAT_CELL_RATIO = 1e-6;
/** `FLAT_CELL_RATIO` squared, the bound of the radicand of the volume (cell.ts, `isValidCell`). */
export const FLAT_CELL_RADICAND = 1e-12;

/**
 * Two unit vectors whose dot product is within this of ±1 are parallel (`parallel`,
 * pointGroups/rotations.ts: the elements along a direction, for the descriptions of the operations
 * and the symbols of the settings, and the main and threefold axes of a Shubnikov symbol), and
 * within this of 0 perpendicular (the vertical mirrors and horizontal twofold axes of a Shubnikov
 * symbol, pointGroups/shubnikov.ts). For the parallel test a deviation of 10⁻⁶ is an angle of about
 * 1.4·10⁻³ rad, for the perpendicular test of 10⁻⁶ rad; both far below the angle between two
 * symmetry directions.
 */
export const AXIS_EPSILON = 1e-6;

/**
 * Row reduction (tensors/rowEchelon.ts): an entry below `PIVOT_EPSILON` does not serve as a pivot,
 * so float noise is never a new direction; one below `ELIMINATION_EPSILON` is not eliminated and is
 * set to zero in the result. `MAX_PIVOT_THRESHOLD` (above) bounds the raised threshold.
 */
export const PIVOT_EPSILON = 1e-7;
export const ELIMINATION_EPSILON = 1e-12;

// --- bounds --------------------------------------------------------------------------------------

/**
 * No crystal class has more than 48 operations (m-3m): a coset closure of ITA's generators beyond
 * that is a data error (pointGroups/classData.ts).
 */
export const MAX_CLASS_ORDER = 48;

/**
 * The depth of the search for the simplest fraction within a tolerance (spaceGroups/rational.ts,
 * `simplestFraction`), one step per term of a continued fraction: a double has at most about 40, so
 * 200 is reached only by a tolerance far too small for the value.
 */
export const MAX_FRACTION_DEPTH = 200;

/** No point group has more than 96 operations (m-3m1'): a closure beyond that is no point group. */
export const MAX_POINT_GROUP_ORDER = 96;

/**
 * The bound of a closure of Cartesian operations a caller passes in (closure.ts), well above the
 * largest point group, so that the error message can say the operations generate no finite group.
 */
export const MAX_GROUP_ORDER = 200;

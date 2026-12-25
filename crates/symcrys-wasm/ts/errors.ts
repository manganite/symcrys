// The errors of the package (`crates/MAPPING.md`, rule X): a value of the wrong type is a
// `TypeError`, one of the wrong shape, length, dimension or range a `RangeError`, and a value that
// the crate refuses, or an integer beyond the numbers of JavaScript, a `SymcrysError` of the
// crate's variant. The native module throws each as a `Refusal`, which `call` throws as its error.

import * as native from '../pkg/symcrys_wasm.js';
import type { RationalParts, Refusal } from '../pkg/symcrys_wasm.js';
import { rationalOf, type Rational } from './rational.js';
import { frozen } from './values.js';

/**
 * Why a list of operations is not a group. An index is a position in the list, counted from 0.
 *
 * A plain object, its reasons told apart by `kind`; {@link GroupDefect.format} writes it in words.
 * It is the `groupDefect` of an error of the kind `NotGroup`.
 *
 * @example
 * ```ts
 * import { GroupDefect } from 'symcrys';
 *
 * const defect: GroupDefect = { kind: 'Duplicate', first: 1, second: 3 };
 * GroupDefect.format(defect).startsWith('entries 1 and 3 (counted from 0)'); // => true
 * ```
 */
export type GroupDefect =
  | {
      /** The identity is not in the list. */
      readonly kind: 'IdentityMissing';
    }
  | {
      /** Two entries are the same operation, for a group with translations up to a translation
       * of its lattice. */
      readonly kind: 'Duplicate';
      /** The first of the two. */
      readonly first: number;
      /** The second of the two. */
      readonly second: number;
    }
  | {
      /** The product of two entries is not in the list. */
      readonly kind: 'ProductMissing';
      /** The entry applied second. */
      readonly left: number;
      /** The entry applied first. */
      readonly right: number;
    };

/** The function of {@link GroupDefect}. */
export const GroupDefect: {
  /**
   * Writes the reason in words.
   *
   * @throws TypeError where the defect is no `GroupDefect` or an index no integer; a `RangeError`
   * for a negative index; a {@link SymcrysError} of the kind `Overflow` for an index beyond
   * 2⁵³ − 1.
   * @example
   * ```ts
   * import { GroupDefect } from 'symcrys';
   *
   * const defect: GroupDefect = { kind: 'ProductMissing', left: 2, right: 5 };
   * GroupDefect.format(defect).startsWith('the product of entries 2 and 5'); // => true
   * ```
   */
  format(defect: GroupDefect): string;
} = Object.freeze({
  format: (defect: GroupDefect) => call(() => native.group_defect_format(defect)),
});

/**
 * Why Cartesian operations form no group within a tolerance: the errors of the matrices are too
 * large for it, or the tolerance is so large that distinct operations count as one.
 *
 * A plain object, its reasons told apart by `kind`; {@link ToleranceDefect.format} writes it in
 * words. An element is numbered from 0, in the list given where this is the whole group, otherwise
 * in the group that the operations generate. It is the `toleranceDefect` of an error of the kind
 * `NoGroupWithin`.
 *
 * @example
 * ```ts
 * import { ToleranceDefect } from 'symcrys';
 *
 * const defect: ToleranceDefect = { kind: 'FarFrom', index: 1, deviation: 0.001 };
 * ToleranceDefect.format(defect).startsWith('operation 1 (counted from 0) is 1.00e-3'); // => true
 * ```
 */
export type ToleranceDefect =
  | {
      /** Two elements lie so near each other that they are taken for one operation with two
       * errors. */
      readonly kind: 'NearCopies';
      /** The first element. */
      readonly first: number;
      /** The second element. */
      readonly second: number;
    }
  | {
      /** No exact group is found near the operations: the averaging that leads to it does not
       * settle, or a product of two operations lies near none of them. */
      readonly kind: 'Unsettled';
    }
  | {
      /** The group found near the operations is not exact: its matrices are not orthogonal, or
       * not closed under products, to 10⁻⁹ per entry (`tolerances.EXACT_GROUP_RESIDUAL`). */
      readonly kind: 'Residual';
      /** The largest entry of `|MᵀM − 1|` for a matrix M. */
      readonly orthogonality: number;
      /** The largest difference of an entry of a product from that of its element. */
      readonly closure: number;
    }
  | {
      /** An operation given lies the tolerance or farther from every element of the exact group. */
      readonly kind: 'FarFrom';
      /** The position of the operation in the list, counted from 0. */
      readonly index: number;
      /** The largest difference of an entry from the nearest element. */
      readonly deviation: number;
    };

/** The function of {@link ToleranceDefect}. */
export const ToleranceDefect: {
  /**
   * Writes the reason in words.
   *
   * @throws TypeError where the defect is no `ToleranceDefect` or an index no integer; a `RangeError`
   * for a negative index; a {@link SymcrysError} of the kind `Overflow` for an index beyond
   * 2⁵³ − 1.
   * @example
   * ```ts
   * import { ToleranceDefect } from 'symcrys';
   *
   * const defect: ToleranceDefect = { kind: 'Residual', orthogonality: 3e-8, closure: 5e-9 };
   * ToleranceDefect.format(defect).includes('orthogonality by 3.00e-8'); // => true
   * ```
   */
  format(defect: ToleranceDefect): string;
} = Object.freeze({
  format: (defect: ToleranceDefect) => call(() => native.tolerance_defect_format(defect)),
});

/**
 * Why the operations of a group do not fit a conventional cell of its lattice.
 *
 * A plain object, its reasons told apart by `kind`; {@link ConventionalDefect.format} writes it in
 * words. It is the `conventionalDefect` of an error of the kind `NotConventional`.
 *
 * @example
 * ```ts
 * import { ConventionalDefect } from 'symcrys';
 *
 * const defect: ConventionalDefect = { kind: 'Translation', index: 2 };
 * ConventionalDefect.format(defect).endsWith('that of element 2 (counted from 0)'); // => true
 * ```
 */
export type ConventionalDefect =
  | {
      /** A translation besides the integer ones that is no centring translation of a group with
       * this point group. */
      readonly kind: 'Translation';
      /** Its place in {@link AffineGroup.reducedOperations}, counted from 0. */
      readonly index: number;
    }
  | {
      /** The matrices of the operations: they are those of no conventional setting, as a
       * reflection of the plane that exchanges a and b. */
      readonly kind: 'LinearParts';
    };

/** The function of {@link ConventionalDefect}. */
export const ConventionalDefect: {
  /**
   * Writes the reason in words.
   *
   * @throws TypeError where the defect is no `ConventionalDefect` or an index no integer; a `RangeError`
   * for a negative index; a {@link SymcrysError} of the kind `Overflow` for an index beyond
   * 2⁵³ − 1.
   * @example
   * ```ts
   * import { ConventionalDefect } from 'symcrys';
   *
   * const defect: ConventionalDefect = { kind: 'LinearParts' };
   * ConventionalDefect.format(defect).endsWith('interchanges the two basis vectors)'); // => true
   * ```
   */
  format(defect: ConventionalDefect): string;
} = Object.freeze({
  format: (defect: ConventionalDefect) => call(() => native.conventional_defect_format(defect)),
});

/**
 * The data of each kind of {@link SymcrysError}: when it is thrown, and its fields.
 *
 * Every kind has `operation`, the function that was called, `CrystalClass.setting`, or the class
 * for a constructor.
 *
 * @example
 * ```ts
 * import { Rational, SymcrysError } from 'symcrys';
 * import type { SymcrysErrorData } from 'symcrys';
 *
 * let data: SymcrysErrorData['Parse'] | undefined;
 * try {
 *   Rational.parse('one half');
 * } catch (e) {
 *   if (e instanceof SymcrysError && e.kind === 'Parse') data = e.data;
 * }
 * data?.input; // => 'one half'
 * ```
 */
export interface SymcrysErrorData {
  /** An exact result, or a value on the way to it, does not fit: an integer, or the numerator or
   * denominator of a fraction, beyond ±(2⁵³ − 1), up to which a `number` tells every integer from
   * the next (`Number.MAX_SAFE_INTEGER`); also thrown for such an integer in the input. */
  readonly Overflow: { readonly operation: string };
  /** A matrix has no inverse where one is needed, its determinant being zero, or the basis of a
   * cell is degenerate: its edge vectors lie on one line or in one plane, or so nearly that
   * V/(abc) is at most 10⁻⁶ (`tolerances.FLAT_CELL_RATIO`). */
  readonly Singular: { readonly operation: string };
  /** A number of the input is not finite, `Infinity` or `NaN`. */
  readonly NotFinite: { readonly operation: string };
  /** A result in floating point lies beyond the range of a `number`: above the largest one in
   * magnitude, or not zero but so small that it is rounded to zero. */
  readonly OutOfRange: { readonly operation: string };
  /** The zero vector is given where a direction is needed. */
  readonly ZeroVector: { readonly operation: string };
  /** The input lies outside what the function takes; `reason` says what is wrong and what to
   * pass. */
  readonly InvalidInput: { readonly operation: string; readonly reason: string };
  /** The matrix of an operation in the basis of a lattice has a determinant other than 1 and −1,
   * so that the operation does not map the lattice onto itself; `determinant` holds it in
   * decimal digits. */
  readonly NotUnimodular: { readonly operation: string; readonly determinant: string };
  /** An entry of the matrix P of a change of coordinates, given in floating point, cannot be
   * read as a fraction: none with a denominator of at most `largestDenominator` lies within the
   * tolerance. Or it is a third or a sixth rounded to two or three decimals (0.333), which may
   * be that fraction or the decimal, and lies farther from the fraction than the tolerance.
   * `entry` is the entry as given, `tolerance` the tolerance. */
  readonly NotRational: {
    readonly operation: string;
    readonly entry: number;
    readonly tolerance: number;
    readonly largestDenominator: number;
  };
  /** An entry of a matrix of fractions is not an integer, where a matrix of integers is asked
   * for: `entry`, in the row `row` and the column `column`, counted from 0. */
  readonly NotInteger: {
    readonly operation: string;
    readonly row: number;
    readonly column: number;
    readonly entry: Rational;
  };
  /** A point operation is transformed by a change of coordinates that moves the origin. A point
   * operation acts about the origin, so that only a change of basis applies to it. */
  readonly NotChangeOfBasis: { readonly operation: string };
  /** A component of the origin shift of a change of coordinates, given in floating point, cannot
   * be read as a fraction: it is not within 10⁻⁹ of one with a denominator of at most 1000. Or
   * it is a third or a sixth rounded to two or three decimals (0.333), which may be that
   * fraction or the decimal. A shift that is no fraction, such as one computed from a
   * structure, is subtracted from the points instead. `component` is the index of the
   * component, counted from 0, `value` the component as given. */
  readonly NotWrittenFraction: {
    readonly operation: string;
    readonly component: number;
    readonly value: number;
  };
  /** A component of the translation part of an operation, given in floating point, is no
   * multiple of 1/24, neither exactly nor rounded to three decimals or more (0.333 for 1/3).
   * Any other translation is given as a fraction. `component` is the index of the component,
   * counted from 0, `value` the component as given. */
  readonly NotWrittenTranslation: {
    readonly operation: string;
    readonly component: number;
    readonly value: number;
  };
  /** A tolerance is not finite, not above 0 or not below the bound of its kind: `value` is the
   * tolerance as given, `kind` what it compares, `bound` the bound of this kind. */
  readonly InvalidTolerance: {
    readonly operation: string;
    readonly value: number;
    readonly kind:
      | 'operations'
      | 'directions'
      | 'points'
      | 'metric tensors'
      | 'components of tensors';
    readonly bound: number;
  };
  /** A fraction has the denominator 0, also in a text that is read (`x+1/0,y`). */
  readonly DivisionByZero: { readonly operation: string };
  /** A text does not have the expected form: `input` is the text, `expected` what it should have
   * been. */
  readonly Parse: { readonly operation: string; readonly input: string; readonly expected: string };
  /** A list of operations is not a group, for the reason `groupDefect`. */
  readonly NotGroup: { readonly operation: string; readonly groupDefect: GroupDefect };
  /** A group has more elements than are accepted, such as the infinite one that a shear
   * generates, or one whose operations count several times because their errors are larger than
   * the tolerance. `bound` is the largest order accepted, 240 for a group given by its
   * operations. */
  readonly OrderExceeded: { readonly operation: string; readonly bound: number };
  /** A cell does not fit the group it is given with: an operation of the group changes its
   * lengths or angles by more than the tolerance. A measured cell meets the restrictions of the
   * group within its errors only and needs a larger tolerance
   * ({@link LatticeBasis.operationsInBravaisGroup}). `index` is the first such operation of the
   * group, counted from 0, `deviation` how much it changes the cell: the largest entry of
   * `|RᵀR − 1|` for the operation R in Cartesian coordinates. */
  readonly MetricNotKept: {
    readonly operation: string;
    readonly index: number;
    readonly deviation: number;
  };
  /** A box meets more symmetry elements than one call lists, one million; ask for a smaller box.
   * `count` is the number that the box meets, or 2⁵³ − 1 where there are that many or more,
   * `bound` the largest number that one call lists. */
  readonly SymmetryElementsExceeded: {
    readonly operation: string;
    readonly count: number;
    readonly bound: number;
  };
  /** A symbol names more than one group or setting, where one is needed: `input` is the symbol,
   * `candidates` what it names; pass one of these. No function of the package throws it: each
   * symbol names one group of its family, and one that several settings share is read as the
   * standard setting. */
  readonly Ambiguous: {
    readonly operation: string;
    readonly input: string;
    readonly candidates: readonly string[];
  };
  /** The group has no setting of the number given, `number`; its settings are numbered from 1 to
   * `count`. */
  readonly UnknownSetting: {
    readonly operation: string;
    readonly number: number;
    readonly count: number;
  };
  /** A Cartesian matrix is not orthogonal within the tolerance. `index` is the position of the
   * operation in the list, counted from 0, and 0 for a single matrix, `deviation` the largest
   * entry of `|MᵀM − 1|` for the matrix M. */
  readonly NotOrthogonal: {
    readonly operation: string;
    readonly index: number;
    readonly deviation: number;
  };
  /** A Cartesian matrix is no crystallographic point operation within three times the tolerance
   * in space and twice in the plane: no rotation by 360°/n with n = 1, 2, 3, 4 or 6, nor such a
   * rotation combined with an inversion or a reflection. An operation of a
   * {@link CartesianGroup} is examined in the exact group, so that a fivefold rotation is
   * refused at every tolerance. `index` is the position of the operation in the list, counted
   * from 0, and 0 for a single matrix, `deviation` how far the matrix lies from such an
   * operation: its trace from an integer, or the largest difference of an entry. */
  readonly NotCrystallographic: {
    readonly operation: string;
    readonly index: number;
    readonly deviation: number;
  };
  /** A Cartesian operation, or one that the operations generate, is a rotation of an order other
   * than 1 to 6, alone or combined with an inversion. A group of Cartesian operations is a
   * crystallographic point group, or a group with fivefold axes whose operations all have a
   * rotation part of order 1 to 6: C5 and the icosahedral groups are such groups, C5h and D5h are
   * not. `index` is the position of the operation in the list, counted from 0, or `undefined` for
   * one that the operations generate, `deviation` how far the trace of the rotation lies from that
   * of the nearest rotation of an order from 1 to 6. */
  readonly NotCrystallographicOrder: {
    readonly operation: string;
    readonly index: number | undefined;
    readonly deviation: number;
  };
  /** Cartesian operations form no group within the tolerance, for the reason `toleranceDefect`. */
  readonly NoGroupWithin: { readonly operation: string; readonly toleranceDefect: ToleranceDefect };
  /** A tolerance for a direction is smaller than the errors of the matrices of the group: these
   * do not decide whether the direction lies on a symmetry element. Pass a tolerance of
   * `operatorDeviation` or more, or the matrices to more digits. `tolerance` is the tolerance
   * passed, or the default, `operatorDeviation` the largest distance by which a matrix as given
   * moves a unit vector from where the exact operation moves it. */
  readonly ToleranceBelowDeviation: {
    readonly operation: string;
    readonly tolerance: number;
    readonly operatorDeviation: number;
  };
  /** The operations of a group are given in a basis that no change of basis tried connects with
   * a conventional cell, so that the group is not identified ({@link AffineGroup.spaceGroup}).
   * Give them in the basis of a conventional cell. `conventionalDefect` says what fits no
   * conventional cell. */
  readonly NotConventional: {
    readonly operation: string;
    readonly conventionalDefect: ConventionalDefect;
  };
  /** Two operations of a list are symmetries of a lattice within the tolerance, but their
   * product, also in the list, is not: with this tolerance the answer is no group. `right` is
   * the operation applied first, `left` the one applied second and `product` their product,
   * each a position in the list, counted from 0. `deviation` is how much the product distorts the
   * cell, the largest entry of |RᵀR − 1| for the operation R in Cartesian coordinates: a tolerance
   * above it keeps the product as well, though another can then be missing. A tolerance is below 1:
   * at a deviation of 1 or more none keeps the product. */
  readonly NotClosed: {
    readonly operation: string;
    readonly left: number;
    readonly right: number;
    readonly product: number;
    readonly deviation: number;
  };
  /** The errors of the matrices of a group leave open which components of a tensor are independent.
   * Give the matrices to more digits. Matrices exact to rounding can be refused as well, at some
   * small tilts against a setting: which ones depends on the class, the tensor and the axis of the
   * tilt, from about 10⁻⁸ rad to some degrees. Take the form of the setting there and turn its
   * tensors (`Tensor.rotated`). `dimension` is the number of independent components that the group
   * allows, `pivots` the number found with the errors of the matrices, which differs from it.
   */
  readonly FormUnresolved: {
    readonly operation: string;
    readonly dimension: number;
    readonly pivots: number;
  };
  /** The components of a tensor lack the intrinsic symmetry of its specification: two that it
   * makes equal, up to the sign, differ by the tolerance or more, or one that it forbids is
   * half the tolerance or more. `component` and `partner` are their places in the list of
   * components, counted from 0, `deviation` their difference, relative to the largest
   * component. A component that the symmetry forbids is its own `partner`, and `deviation`
   * twice its value. */
  readonly NotIntrinsicallySymmetric: {
    readonly operation: string;
    readonly component: number;
    readonly partner: number;
    readonly deviation: number;
  };
}

/**
 * The kinds of {@link SymcrysError}, one per reason for which a value is refused; what each says,
 * {@link SymcrysErrorData} lists.
 *
 * @example
 * ```ts
 * import { Rational, SymcrysError } from 'symcrys';
 * import type { SymcrysErrorKind } from 'symcrys';
 *
 * let kind: SymcrysErrorKind | undefined;
 * try {
 *   new Rational(1, 0);
 * } catch (e) {
 *   if (e instanceof SymcrysError) kind = e.kind;
 * }
 * kind; // => 'DivisionByZero'
 * ```
 */
export type SymcrysErrorKind = keyof SymcrysErrorData;

/**
 * A {@link SymcrysError} of the kind `K`, the type of a caught error once its `kind` is compared.
 *
 * @example
 * ```ts
 * import { Rational, SymcrysError } from 'symcrys';
 * import type { SymcrysErrorOf } from 'symcrys';
 *
 * let overflow: SymcrysErrorOf<'Overflow'> | undefined;
 * try {
 *   Rational.from(2 ** 53);
 * } catch (e) {
 *   if (e instanceof SymcrysError && e.kind === 'Overflow') overflow = e;
 * }
 * overflow?.data.operation; // => 'Rational.from'
 * ```
 */
export interface SymcrysErrorOf<K extends SymcrysErrorKind> extends RangeError {
  /**
   * The kind of the error, such as `'Parse'`. Once it is compared, TypeScript knows the fields of
   * `data`.
   *
   * @example
   * ```ts
   * import { Rational, SymcrysError } from 'symcrys';
   *
   * let caught: unknown;
   * try {
   *   Rational.parse('1/0');
   * } catch (e) {
   *   caught = e;
   * }
   * caught instanceof SymcrysError && caught.kind; // => 'DivisionByZero'
   * ```
   */
  readonly kind: K;
  /**
   * The data of the case, a readonly plain object; its fields depend on the kind
   * ({@link SymcrysErrorData}).
   *
   * Every kind has `operation`, the function that was called, with which the message begins; it is
   * read without comparing `kind`.
   *
   * @example
   * ```ts
   * import { Rational, SymcrysError } from 'symcrys';
   *
   * let caught: unknown;
   * try {
   *   Rational.parse('one half');
   * } catch (e) {
   *   caught = e;
   * }
   * const error = caught instanceof SymcrysError ? caught : undefined;
   * error?.kind === 'Parse' && error.data.input; // => 'one half'
   * error?.data.operation; // => 'Rational.parse'
   * ```
   */
  readonly data: SymcrysErrorData[K] & { readonly operation: string };
}

/**
 * A value that symcrys refuses: a `RangeError` with a `kind` and the data of the case in `data`.
 *
 * A program reacts to `kind` and reads `data`; the message is a sentence for people, which says
 * what to pass instead. It begins with the function that was called (`Rational.parse`; the class
 * for a constructor). A value of a wrong type throws a `TypeError` instead, and one of a wrong
 * shape, length or dimension a plain `RangeError`.
 *
 * @example
 * ```ts
 * import { Rational, SymcrysError } from 'symcrys';
 *
 * let caught: unknown;
 * try {
 *   new Rational(1, 0);
 * } catch (e) {
 *   caught = e;
 * }
 * const error = caught instanceof SymcrysError ? caught : undefined;
 * error?.kind === 'DivisionByZero' && error.data.operation; // => 'Rational'
 * caught instanceof RangeError; // => true
 * ```
 */
export type SymcrysError = { [K in SymcrysErrorKind]: SymcrysErrorOf<K> }[SymcrysErrorKind];

/** The class of the errors, made by the package only. */
const SymcrysErrorClass = class SymcrysError extends RangeError {
  declare readonly kind: SymcrysErrorKind;
  declare readonly data: SymcrysErrorData[SymcrysErrorKind];

  constructor(kind: SymcrysErrorKind, data: SymcrysErrorData[SymcrysErrorKind], message: string) {
    super(message);
    // Read-only at run time as in the declarations: enumerable, neither writable nor configurable.
    Object.defineProperty(this, 'kind', { value: kind, enumerable: true });
    Object.defineProperty(this, 'data', { value: data, enumerable: true });
  }
};
Object.defineProperty(SymcrysErrorClass.prototype, 'name', {
  value: 'SymcrysError',
  writable: true,
  configurable: true,
});

// The class holds `kind` and `data` of every kind; the declaration ties each `data` to its `kind`,
// as the constructor, called with what the crate writes, does.
/**
 * The class of the errors, for `instanceof`, after which a caught value is a {@link SymcrysError}
 * told apart by `kind`. Only the package makes its instances.
 *
 * Guide: {@link https://manganite.github.io/symcrys/numbers.html#errors | Errors}.
 *
 * @example
 * ```ts
 * import { Rational, SymcrysError } from 'symcrys';
 *
 * let caught: unknown;
 * try {
 *   Rational.from(2 ** 53);
 * } catch (e) {
 *   caught = e;
 * }
 * caught instanceof SymcrysError && caught.kind; // => 'Overflow'
 * ```
 */
export const SymcrysError = SymcrysErrorClass as unknown as abstract new (
  ...args: never
) => SymcrysError;

/** The error of a refusal of the native module; any other thrown value as it is. */
function errorOf(thrown: unknown): unknown {
  if (typeof thrown !== 'object' || thrown === null || !('error' in thrown)) return thrown;
  const refusal = thrown as Refusal;
  switch (refusal.error) {
    case 'Error':
      return new Error(refusal.message);
    case 'TypeError':
      return new TypeError(refusal.message);
    case 'RangeError':
      return new RangeError(refusal.message);
    case 'SymcrysError': {
      const kind = refusal.kind as SymcrysErrorKind;
      const data =
        kind === 'NotInteger'
          ? { ...refusal.data, entry: rationalOf(refusal.data['entry'] as RationalParts) }
          : refusal.data;
      const fields = frozen(data) as SymcrysErrorData[SymcrysErrorKind];
      return new SymcrysErrorClass(kind, fields, refusal.message);
    }
    default:
      return thrown;
  }
}

/**
 * The result of a call of the native module, whose refusals are thrown as the errors of the
 * language.
 */
export function call<T>(f: () => T): T {
  try {
    return f();
  } catch (thrown) {
    throw errorOf(thrown);
  }
}

/** The prefix of a message that names its operation, `Class.method: `. */
const NAMED = /^([A-Z]\w*(?:\.\w+)?): /;

/** The errors whose message says already in which part of the input they lie, so that the part
 * that holds this one is written after it. */
const located = new WeakSet<object>();

/** The error with `operation` as the name of its operation: the operation of a `SymcrysError`
 * and the prefix of its message, or the prefix of the message of a refusal of the boundary; and,
 * after the text, `part`, where the reading was of a part of the input: `; in direction of entry 1
 * of directions`. Any other value as it is. */
function renamed(thrown: unknown, operation: string, part: string | undefined): unknown {
  if (!(thrown instanceof TypeError || thrown instanceof RangeError)) return thrown;
  const isLocated = located.has(thrown);
  const where = part === undefined ? '' : `${isLocated ? ' of ' : '; in '}${part}`;
  const { message } = thrown;
  let error: TypeError | RangeError;
  if (thrown instanceof SymcrysErrorClass) {
    const { data } = thrown;
    const inner = `${data.operation}: `;
    const named = message.startsWith(inner) ? `${operation}: ${message.slice(inner.length)}` : message;
    const fields = Object.freeze({ ...data, operation }) as SymcrysErrorData[SymcrysErrorKind];
    error = new SymcrysErrorClass(thrown.kind, fields, `${named}${where}`);
  } else {
    const prefix = NAMED.exec(message);
    if (prefix === null) return thrown;
    const named = `${operation}: ${message.slice(prefix[0].length)}${where}`;
    error = thrown instanceof TypeError ? new TypeError(named) : new RangeError(named);
  }
  if (isLocated || part !== undefined) located.add(error);
  return error;
}

// GUIDE.md §5, "Errors"; `crates/MAPPING.md`, decision 22.
/**
 * The result of `f`, a reading that calls other readers of the package (the `fromJSON` of a value
 * that holds values of the package), whose errors name `operation`, the reader the caller called;
 * where `f` reads the part `part` of the input, a field of a JSON form or an entry of a list in
 * one, they say after their text that they lie in it.
 */
export function within<T>(operation: string, f: () => T, part?: string): T {
  try {
    return f();
  } catch (thrown) {
    throw renamed(thrown, operation, part);
  }
}

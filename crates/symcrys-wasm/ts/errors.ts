// The errors of the package (`crates/MAPPING.md`, rule X): a value of the wrong type is a
// `TypeError`, one of the wrong shape, length, dimension or range a `RangeError`, and a value that
// the crate refuses, or an integer beyond the numbers of JavaScript, a `SymcrysError` of the
// crate's variant. The native module throws each as a `Refusal`, which `call` throws as its error.

import * as native from '../pkg/symcrys_wasm.js';
import type { RationalParts, Refusal } from '../pkg/symcrys_wasm.js';
import { rationalOf, type Rational } from './rational.js';
import { frozen } from './values.js';

/**
 * Why a list of operations is not a group; indices are 0-based positions in the list. Its
 * variants are told apart by `kind`; {@link GroupDefect.format} writes it.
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
      /** Two entries are the same operation (modulo the lattice of translations of the group). */
      readonly kind: 'Duplicate';
      /** The first of the two. */
      readonly first: number;
      /** The second of the two. */
      readonly second: number;
    }
  | {
      /** The product `left · right` of two entries is not in the list. */
      readonly kind: 'ProductMissing';
      /** The entry applied second. */
      readonly left: number;
      /** The entry applied first. */
      readonly right: number;
    };

/** The functions of {@link GroupDefect}, each the crate's. */
export const GroupDefect: {
  /**
   * The text of the defect, as the crate writes it.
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
 * Why Cartesian operations do not settle into a group within a tolerance: matrices whose errors
 * are too large for it, or a tolerance too large for the distances of the operations. Indices are
 * 0-based. Its variants are told apart by `kind`; {@link ToleranceDefect.format} writes it.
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
      /** Two elements of the closure are one operation with different rounding errors, or
       * settle onto one operation when the group is made exact. */
      readonly kind: 'NearCopies';
      /** The first element. */
      readonly first: number;
      /** The second element. */
      readonly second: number;
    }
  | {
      /** The averaging that makes the group exact does not settle, or a product lies near no
       * element. */
      readonly kind: 'Unsettled';
    }
  | {
      /** The group made exact is orthogonal and closed under products only to these. */
      readonly kind: 'Residual';
      /** The largest entry of `|MᵀM − 1|`. */
      readonly orthogonality: number;
      /** The largest entry by which a product differs from its element. */
      readonly closure: number;
    }
  | {
      /** An operation of the caller lies this far from the nearest element of the group made
       * exact. */
      readonly kind: 'FarFrom';
      /** The operation of the caller. */
      readonly index: number;
      /** The largest difference of an entry from the nearest element. */
      readonly deviation: number;
    };

/** The functions of {@link ToleranceDefect}, each the crate's. */
export const ToleranceDefect: {
  /**
   * The text of the defect, as the crate writes it.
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
 * Why operations are in no basis of their lattice that the changes of basis tried reach from a
 * conventional cell (ITA 2016 Table 2.1.1.1, p. 143). Indices are 0-based positions in the
 * elements of the group. Its variants are told apart by `kind`; {@link ConventionalDefect.format}
 * writes it.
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
      /** A translation besides those of ℤᴺ that the changes carrying the linear parts carry onto
       * no centring translation of a group of the point group. */
      readonly kind: 'Translation';
      /** The element. */
      readonly index: number;
    }
  | {
      /** Linear parts that no change of basis tried carries from those of a group of the point
       * group. */
      readonly kind: 'LinearParts';
    };

/** The functions of {@link ConventionalDefect}, each the crate's. */
export const ConventionalDefect: {
  /**
   * The text of the defect, as the crate writes it.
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
 * The data of each kind of {@link SymcrysError}: the fields of the variant of the crate, by the
 * name of the variant, named in `camelCase`.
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
  /** An exact result, or a value on the way to it, does not fit the integers of the crate, or an
   * integer beyond ±(2⁵³ − 1), where a `number` no longer holds every integer. */
  readonly Overflow: { readonly operation: string };
  /** A matrix without inverse where one is needed. */
  readonly Singular: { readonly operation: string };
  /** A number that is not finite where a finite one is needed. */
  readonly NotFinite: { readonly operation: string };
  /** A floating-point result beyond the range of `number`. */
  readonly OutOfRange: { readonly operation: string };
  /** The zero vector where a direction is needed. */
  readonly ZeroVector: { readonly operation: string };
  /** Input outside the domain of an operation, for the reason given. */
  readonly InvalidInput: { readonly operation: string; readonly reason: string };
  /** A linear part in a lattice basis whose determinant, in decimal digits, is not 1 or -1. */
  readonly NotUnimodular: { readonly operation: string; readonly determinant: string };
  /** An entry of a change of basis that is no fraction within the tolerance, or a third or a sixth
   * rounded to two or three decimals (0.333), farther from it than the tolerance. */
  readonly NotRational: {
    readonly operation: string;
    readonly entry: number;
    readonly tolerance: number;
    readonly largestDenominator: number;
  };
  /** An entry of a rational matrix that is not an integer where an integer matrix is asked for. */
  readonly NotInteger: {
    readonly operation: string;
    readonly row: number;
    readonly column: number;
    readonly entry: Rational;
  };
  /** A change of coordinates with a shift of origin applied to a point operation. */
  readonly NotChangeOfBasis: { readonly operation: string };
  /** A component of an origin shift that is no fraction written to rounding, or a third or a sixth
   * rounded to two or three decimals (0.333), which may be that or the decimal. */
  readonly NotWrittenFraction: {
    readonly operation: string;
    readonly component: number;
    readonly value: number;
  };
  /** A component of the translation part of an operation, in floating point, that is no multiple of
   * 1/24, neither exactly nor rounded to three decimals or more. */
  readonly NotWrittenTranslation: {
    readonly operation: string;
    readonly component: number;
    readonly value: number;
  };
  /** A tolerance that is not finite, not above 0 or not below the bound of its kind. */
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
  /** A division by zero: a rational with the denominator 0, also in a text (`x+1/0,y`). */
  readonly DivisionByZero: { readonly operation: string };
  /** Text that does not have the expected form. */
  readonly Parse: { readonly operation: string; readonly input: string; readonly expected: string };
  /** A list of operations that is not a group, for the reason given. */
  readonly NotGroup: { readonly operation: string; readonly groupDefect: GroupDefect };
  /** A group with more elements than the bound of its kind. */
  readonly OrderExceeded: { readonly operation: string; readonly bound: number };
  /** A basis whose metric an operation of a group does not keep within the tolerance. */
  readonly MetricNotKept: {
    readonly operation: string;
    readonly index: number;
    readonly deviation: number;
  };
  /** A box that meets more symmetry elements than the bound. */
  readonly SymmetryElementsExceeded: {
    readonly operation: string;
    readonly count: number;
    readonly bound: number;
  };
  /** A symbol that names more than one group or setting, where one is needed. */
  readonly Ambiguous: {
    readonly operation: string;
    readonly input: string;
    readonly candidates: readonly string[];
  };
  /** A setting number that the group does not have. */
  readonly UnknownSetting: {
    readonly operation: string;
    readonly number: number;
    readonly count: number;
  };
  /** A Cartesian matrix that is not orthogonal within the tolerance. */
  readonly NotOrthogonal: {
    readonly operation: string;
    readonly index: number;
    readonly deviation: number;
  };
  /** A Cartesian matrix that is no crystallographic point operation within the tolerance. */
  readonly NotCrystallographic: {
    readonly operation: string;
    readonly index: number;
    readonly deviation: number;
  };
  /** A Cartesian operation whose rotation part has an order other than 1 to 6. */
  readonly NotCrystallographicOrder: {
    readonly operation: string;
    readonly index: number | undefined;
    readonly deviation: number;
  };
  /** Cartesian operations that do not settle into a group within the tolerance. */
  readonly NoGroupWithin: { readonly operation: string; readonly toleranceDefect: ToleranceDefect };
  /** A tolerance for directions below the deviation of the operations from the group made
   * exact. */
  readonly ToleranceBelowDeviation: {
    readonly operation: string;
    readonly tolerance: number;
    readonly operatorDeviation: number;
  };
  /** Operations in a basis that no change of basis tried reaches from a conventional cell. */
  readonly NotConventional: {
    readonly operation: string;
    readonly conventionalDefect: ConventionalDefect;
  };
  /** The operations of a list that a tolerance keeps form no group. */
  readonly NotClosed: {
    readonly operation: string;
    readonly left: number;
    readonly right: number;
    readonly product: number;
  };
  /** A tensor form that is not resolved beyond the deviation of the operations. */
  readonly FormUnresolved: {
    readonly operation: string;
    readonly dimension: number;
    readonly pivots: number;
  };
  /** A tensor that lacks the intrinsic symmetry of its specification. */
  readonly NotIntrinsicallySymmetric: {
    readonly operation: string;
    readonly component: number;
    readonly partner: number;
    readonly deviation: number;
  };
}

/**
 * The kinds of {@link SymcrysError}, the names of the variants of the crate's error.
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
 * A {@link SymcrysError} of the kind `K`, the member of the union {@link SymcrysError} that
 * comparing its `kind` narrows to.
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
   * The kind of the error, the name of the variant of the crate's error. Comparing it narrows
   * `data` to the fields of the variant.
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
   * The fields of the variant of the crate's error, a readonly plain object, named in
   * `camelCase`. Every kind has `operation`, the function as the caller called it, with which the
   * message begins, so that it is read without narrowing `kind`.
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
 * A value that the crate refuses, or an integer beyond the numbers of JavaScript: a `RangeError`
 * whose `kind` is the name of the variant of the crate's error and whose `data` holds its fields,
 * typed by `kind`. The message is the crate's, with the operation named as the caller called it
 * (`Rational.parse`; the class for a constructor). A value of the wrong type is a `TypeError`
 * instead, and one of the wrong shape, length or dimension a `RangeError` of the language.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.Error.html | Error} of the crate.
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
 * The class of the errors of the crate, for `instanceof`, which narrows a caught value to the
 * union {@link SymcrysError}, told apart by `kind`. The package makes its instances; a caller does
 * not.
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

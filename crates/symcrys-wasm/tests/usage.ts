// The declarations of the package as a caller imports them, checked by `tsc` under `strict`: what
// compiles, and with `@ts-expect-error`, what does not.

import { ConventionalDefect, GroupDefect, Rational, SymcrysError, ToleranceDefect, version } from 'symcrys';

export const packageVersion: string = version();

/** `instanceof` narrows a caught value to the union of the errors, and `kind` narrows `data`. */
export function describe(caught: unknown): string {
  if (!(caught instanceof SymcrysError)) return 'not an error of the crate';
  const asRangeError: RangeError = caught;
  const message: string = asRangeError.message;
  switch (caught.kind) {
    case 'Overflow':
    case 'DivisionByZero':
      return `${caught.data.operation}: ${message}`;
    case 'InvalidInput':
      return `${caught.data.operation}: ${caught.data.reason}`;
    case 'InvalidTolerance': {
      const kind: 'operations' | 'directions' | 'points' | 'metric tensors' | 'components of tensors' =
        caught.data.kind;
      return `${kind} ${caught.data.value} ${caught.data.bound}`;
    }
    case 'NotInteger': {
      const entry: Rational = caught.data.entry;
      return `${caught.data.row} ${caught.data.column} ${entry.toString()}`;
    }
    case 'NotGroup':
      return GroupDefect.format(caught.data.groupDefect);
    case 'NoGroupWithin':
      return ToleranceDefect.format(caught.data.toleranceDefect);
    case 'NotConventional':
      return ConventionalDefect.format(caught.data.conventionalDefect);
    case 'Ambiguous': {
      const candidates: readonly string[] = caught.data.candidates;
      return candidates.join(', ');
    }
    case 'NotCrystallographicOrder': {
      const index: number | undefined = caught.data.index;
      return `${index ?? 'generated'}`;
    }
    case 'NotChangeOfBasis':
      return caught.data.operation;
    default: {
      // Every kind names the operation, so that `data` of a kind not narrowed has it.
      const operation: string = caught.data.operation;
      // @ts-expect-error: `data` of a kind not narrowed has no other common field.
      return `${operation} ${caught.data.index}`;
    }
  }
}

/** The defects are unions told apart by `kind`. */
export function defectIndex(defect: GroupDefect): number | undefined {
  switch (defect.kind) {
    case 'Duplicate':
      return defect.second;
    case 'ProductMissing':
      return defect.right;
    case 'IdentityMissing':
      // @ts-expect-error: no field `first` on this variant.
      return defect.first;
  }
}

// @ts-expect-error: a caller makes no `SymcrysError`.
export const made = new SymcrysError();

// @ts-expect-error: the data of an error is readonly.
export const assign = (e: SymcrysError & { kind: 'Overflow' }) => (e.data.operation = 'x');

export const half: Rational = new Rational(1, 2);
export const parts: readonly [number, number] = [half.numerator, half.denominator];
// @ts-expect-error: a rational is immutable.
half.numerator = 3;
// @ts-expect-error: `Rational` has no arithmetic.
export const sum = half.add(half);
export const sorted: readonly Rational[] = [half, Rational.ZERO].sort(Rational.compare);
export const json: { numerator: number; denominator: number } = half.toJSON();
export const back: Rational = Rational.fromJSON(json);

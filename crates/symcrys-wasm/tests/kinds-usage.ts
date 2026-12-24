// The kind of an operation that a constructor makes, with or without time reversal and a
// translation part: the parts given state it, never a type argument or the type of the variable
// against them. Checked by `tsc` under `strict` and with `exactOptionalPropertyTypes`
// (`tsconfig.exact.json`).

import { CartesianGroup, CartesianOp, SymOp, type AffineOp, type LatticeBasis, type PointOp, type Rational } from 'symcrys';
import type { Equal } from './equal.js';

declare const m: number[][];
declare const matrices: readonly number[][][];
declare const flag: boolean;
declare const t: Rational[];
declare const perhapsT: Rational[] | undefined;
/** Options that may be absent, options whose time reversal may be, and the latter as a caller with
 * `exactOptionalPropertyTypes` declares it. */
const perhaps = flag ? { timeReversal: true } : undefined;
declare const declared: { readonly timeReversal?: boolean | undefined };
declare const optional: { readonly timeReversal?: boolean };

// Without a time reversal the operation has none, whatever the caller states.
const plain = new CartesianOp(m);
export const plainType: Equal<typeof plain, CartesianOp<undefined>> = true;
// @ts-expect-error: the type of the variable gives the operation no time reversal.
export const byVariable: CartesianOp<boolean> = new CartesianOp(m);
// @ts-expect-error: nor does a type argument.
new CartesianOp<boolean>(m);
// @ts-expect-error: nor one of another type.
new CartesianOp<string>(m);
// @ts-expect-error: nor the group the operation is passed to.
new CartesianGroup<boolean>([new CartesianOp(m)]);
// @ts-expect-error: the same without the options of a point operation.
export const pointByVariable: PointOp<boolean> = new SymOp(m);
// @ts-expect-error: and of one with a translation part.
export const affineByVariable: AffineOp<boolean> = new SymOp(m, t);
/** A type that leaves the kind open holds an operation of either. */
export const open: CartesianOp<boolean | undefined> = new CartesianOp(m);

// Options or a time reversal that may be absent leave the kind open.
const cartesianPerhaps = new CartesianOp(m, perhaps);
const cartesianDeclared = new CartesianOp(m, declared);
const pointPerhaps = new SymOp(m, undefined, perhaps);
const affinePerhaps = new SymOp(m, t, perhaps);
export const perhapsTypes: [
  Equal<typeof cartesianPerhaps, CartesianOp<boolean | undefined>>,
  Equal<typeof cartesianDeclared, CartesianOp<boolean | undefined>>,
  Equal<typeof pointPerhaps, PointOp<boolean | undefined>>,
  Equal<typeof affinePerhaps, SymOp<boolean | undefined, Rational[]>>,
] = [true, true, true, true];
export const cartesianOptional = new CartesianOp<boolean | undefined>(m, optional);
export const pointOptional: PointOp<boolean | undefined> = new SymOp(m, undefined, optional);
// @ts-expect-error: a time reversal that may be absent is not always there.
new CartesianOp<boolean>(m, optional);

// The translation part, by the same rule.
// @ts-expect-error: the type of the variable gives the operation no translation part.
export const translated: AffineOp = new SymOp(m);
const perhapsTranslated = new SymOp(m, perhapsT);
export const perhapsTranslatedType: Equal<typeof perhapsTranslated, SymOp<undefined, Rational[] | undefined>> = true;

// Both parts together: neither hides what may be absent of the other.
// @ts-expect-error: a translation part that may be absent is not always there.
export const perhapsAffine: AffineOp<boolean> = new SymOp(m, perhapsT, { timeReversal: true });
// @ts-expect-error: nor is a time reversal beside a translation part.
new SymOp<boolean, Rational[]>(m, t, declared);
// @ts-expect-error: nor the translation part beside a time reversal that may be absent.
new SymOp<undefined, Rational[]>(m, perhapsT, declared);
// @ts-expect-error: the same where the kind is stated.
new SymOp<boolean | undefined, Rational[]>(m, perhapsT, declared);
// @ts-expect-error: a time reversal that may be absent is a boolean where it is there.
new SymOp(m, t, flag ? { timeReversal: 'yes' } : undefined);

// TypeScript infers no `undefined` from a union with `{}` written in the call: the kind is stated.
// @ts-expect-error: without the kind the time reversal would seem to be there.
new CartesianOp(m, flag ? { timeReversal: true } : {});
// @ts-expect-error: the same of an operation with a translation part.
new SymOp(m, t, flag ? { timeReversal: true } : {});
export const cartesianUnion = new CartesianOp<boolean | undefined>(m, flag ? { timeReversal: true } : {});
new SymOp<boolean | undefined, Rational[]>(m, t, flag ? { timeReversal: true } : {});
export const affineUnion: AffineOp<boolean | undefined> = new SymOp(m, t, flag ? { timeReversal: true } : {});

// Lists made where they are passed, of either kind.
declare const lattice: LatticeBasis;
lattice.operationsInBravaisGroup(matrices.map((w) => new SymOp(w)));
lattice.operationsInBravaisGroup(matrices.map((w) => new SymOp(w, undefined, { timeReversal: flag })));
const group = new CartesianGroup(matrices.map((r) => new CartesianOp(r)));
const magnetic = new CartesianGroup(matrices.map((r) => new CartesianOp(r, { timeReversal: flag })));
export const groupTypes: [
  Equal<typeof group, CartesianGroup<undefined>>,
  Equal<typeof magnetic, CartesianGroup<boolean>>,
] = [true, true];
declare const either: readonly PointOp[] | readonly PointOp<boolean>[];
lattice.operationsInBravaisGroup(either);

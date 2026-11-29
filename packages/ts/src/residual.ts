// The operations of a list that keep the metric of a cell, and the check that they form a group:
// the one implementation of residualOperationsOf (all three entry points) and of the cell
// restrictions of wyckoffDistances.

import { checkLatticeOperation, metricChecker } from './metricCheck.js';
import { shown } from './checks.js';

type Matrix = readonly (readonly number[])[];

/** An operation as residualOperationsOf reads it: its integer matrix W and, in the magnetic API, time reversal. */
export interface ResidualInput {
  readonly matrix: Matrix;
  readonly timeReversal?: boolean;
}

/**
 * What a list gives once, whatever the cell: its entries, to recognise the list when it comes again
 * unchanged, and the index in the list of the product of two of its operations, computed when
 * first asked for (−1 where the product is not in the list). Its lattice operations are checked when
 * it is made.
 */
interface ListTable {
  readonly entries: Float64Array;
  /** The index of the product of operations a and b; −1 if it is not in the list. */
  readonly product: (a: number, b: number) => number;
}

/** The tables of the lists seen, by the identity of the list; used only while its entries are unchanged. */
const tables = new WeakMap<readonly ResidualInput[], ListTable>();

/** The entries of a list, matrices row by row and time reversal as 0 or 1, to compare a list with its table. */
function entriesOf(ops: readonly ResidualInput[]): Float64Array {
  const n = ops.length ? ops[0].matrix.length : 0;
  const out = new Float64Array(ops.length * (n * n + 1));
  let k = 0;
  for (const op of ops) {
    for (const row of op.matrix) for (const x of row) out[k++] = x;
    out[k++] = op.timeReversal ? 1 : 0;
  }
  return out;
}

const sameEntries = (a: Float64Array, b: Float64Array): boolean =>
  a.length === b.length && a.every((x, i) => x === b[i]);

/**
 * The code of an integer matrix with time reversal (`size` numbers from `from`): for entries in
 * {−1, 0, 1}, as every crystallographic W has them, the digits to the base 3, a unique number; −1
 * for any other entry.
 */
function codeOf(a: Float64Array, from: number, size: number): number {
  let code = 0;
  for (let k = from; k < from + size; k++) {
    const x = a[k];
    if (x !== -1 && x !== 0 && x !== 1) return -1;
    code = code * 3 + x + 1;
  }
  return code;
}

/** A numeric key of an integer matrix of other entries; equal keys are confirmed entry by entry. */
function hashOf(a: Float64Array, from: number, length: number): number {
  let h = 0;
  for (let k = from; k < from + length; k++) h = (Math.imul(h, 31) + (a[k] | 0)) | 0;
  return h;
}

/** The table of a list, made once per list: its operations checked, and their products looked up when asked for. */
function tableOf(ops: readonly ResidualInput[], who: string): ListTable {
  const entries = entriesOf(ops);
  const known = tables.get(ops);
  if (known && sameEntries(known.entries, entries)) return known;
  ops.forEach((op, i) => checkLatticeOperation(op.matrix, i, who));
  const n = ops.length;
  const d = n ? ops[0].matrix.length : 0;
  const size = d * d + 1;
  // The operations as integers (W within rounding of an integer matrix, as the callers take it).
  const w = entries.map((x) => Math.round(x) + 0);
  // The first index of each operation, by its code, or by a hash for other entries.
  const byCode = new Map<number, number>();
  const byHash = new Map<number, number[]>();
  for (let i = n - 1; i >= 0; i--) {
    const code = codeOf(w, i * size, size);
    if (code >= 0) byCode.set(code, i);
    else {
      const h = hashOf(w, i * size, size);
      byHash.set(h, [i, ...(byHash.get(h) ?? [])]);
    }
  }
  const p = new Float64Array(size);
  // −2: not yet computed.
  const products = new Int32Array(n * n).fill(-2);
  const product = (a: number, b: number): number => {
    const known = products[a * n + b];
    if (known !== -2) return known;
    const x = a * size;
    const y = b * size;
    for (let i = 0; i < d; i++)
      for (let j = 0; j < d; j++) {
        let s = 0;
        for (let k = 0; k < d; k++) s += w[x + i * d + k] * w[y + k * d + j];
        p[i * d + j] = s;
      }
    p[d * d] = w[x + d * d] !== w[y + d * d] ? 1 : 0;
    const code = codeOf(p, 0, size);
    const c =
      code >= 0
        ? (byCode.get(code) ?? -1)
        : ((byHash.get(hashOf(p, 0, size)) ?? []).find((i) => p.every((v, k) => v === w[i * size + k])) ?? -1);
    products[a * n + b] = c;
    return c;
  };
  const table = { entries, product };
  tables.set(ops, table);
  return table;
}

/**
 * The indices of the operations of a list whose W keeps the metric of `basis` (columns the basis
 * vectors, 2 × 2 or 3 × 3) within `tolerance` (`keepsMetric`), ascending. With `closed`, throws a
 * RangeError where two kept operations have a product that stands in the list and is dropped: the
 * tolerance is not transitive, and such a kept set is no group. Throws a RangeError for a W with
 * det W ≠ ±1. The operations are checked for their shape by the caller.
 */
export function keptIndices(
  ops: readonly ResidualInput[],
  basis: Matrix,
  tolerance: number,
  who: string,
  closed: boolean,
): number[] {
  const { product } = tableOf(ops, who);
  const n = ops.length;
  const keeps = metricChecker(basis);
  const kept = ops.map((op) => keeps(op.matrix, tolerance));
  if (closed) {
    for (let a = 0; a < n; a++) {
      if (!kept[a]) continue;
      for (let b = 0; b < n; b++) {
        if (!kept[b]) continue;
        const c = product(a, b);
        if (c >= 0 && !kept[c]) {
          throw new RangeError(
            `${who}: the kept operations are not closed under products: operation ${a} and operation ${b} keep the metric within the tolerance ${tolerance}, their product, operation ${c}, does not; the tolerance lies between two distortions of the cell ${shown(basis)}: pass a smaller one to keep fewer operations or a larger one to keep more`,
          );
        }
      }
    }
  }
  return kept.flatMap((k, i) => (k ? [i] : []));
}

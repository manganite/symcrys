// The operations of a list that keep the metric of a cell, and the check that they form a group:
// the one implementation of residualOperationsOf (all three entry points) and of the cell
// restrictions of wyckoffDistances.

import { checkLatticeOperation, exactKey, exactProductKey, metricChecker } from './metricCheck.js';
import { shown } from './checks.js';

type Matrix = readonly (readonly number[])[];

/** An operation as residualOperationsOf reads it: its integer matrix W and, in the magnetic API, time reversal. */
export interface ResidualInput {
  readonly matrix: Matrix;
  readonly timeReversal?: boolean;
}

/**
 * What a list gives once, whatever the cell: its size and entries, to recognise the list when it
 * comes again unchanged; the class of each operation (the first index of an equal operation, W and
 * time reversal), and the class of the product of two classes, computed when first asked for (−1
 * where the product is not in the list). Equal operations are kept or dropped together, so the
 * closure is a question of the classes, at most as many as distinct operations. Its lattice
 * operations are checked when it is made.
 */
interface ListTable {
  readonly n: number;
  readonly d: number;
  readonly entries: Float64Array;
  readonly classOf: Int32Array;
  readonly classes: readonly number[];
  readonly product: (a: number, b: number) => number;
}

/** The tables of the lists seen, by the identity of the list; used only while its size and entries are unchanged. */
const tables = new WeakMap<readonly ResidualInput[], ListTable>();

/** The entries of a list, matrices row by row and time reversal as 0 or 1, to compare a list with its table. */
function entriesOf(ops: readonly ResidualInput[], d: number): Float64Array {
  const out = new Float64Array(ops.length * (d * d + 1));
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

/** The table of a list, made once per list: its operations checked and put into classes, the products of classes looked up when asked for. */
function tableOf(ops: readonly ResidualInput[], who: string): ListTable {
  const n = ops.length;
  const d = n ? ops[0].matrix.length : 0;
  const entries = entriesOf(ops, d);
  const known = tables.get(ops);
  if (known && known.n === n && known.d === d && sameEntries(known.entries, entries)) return known;
  ops.forEach((op, i) => checkLatticeOperation(op.matrix, i, who));
  const size = d * d + 1;
  // The operations as integers (W within rounding of an integer matrix, as the callers take it).
  const w = entries.map((x) => Math.round(x) + 0);
  const matrixAt = (i: number): number[][] =>
    Array.from({ length: d }, (_, r) => Array.from(w.subarray(i * size + r * d, i * size + r * d + d)));
  // The class of each operation: the first index of an equal one, by its code or by its exact key.
  const byCode = new Map<number, number>();
  const byKey = new Map<string, number>();
  const classOf = new Int32Array(n);
  const classes: number[] = [];
  // 1 for an operation whose entries lie in {−1, 0, 1}.
  const small = new Uint8Array(n);
  for (let i = 0; i < n; i++) {
    const code = codeOf(w, i * size, size);
    const key = code >= 0 ? undefined : exactKey(matrixAt(i), w[i * size + d * d] === 1);
    const c = code >= 0 ? byCode.get(code) : byKey.get(key!);
    if (c !== undefined) {
      classOf[i] = c;
      continue;
    }
    classOf[i] = i;
    classes.push(i);
    small[i] = code >= 0 ? 1 : 0;
    if (code >= 0) byCode.set(code, i);
    else byKey.set(key!, i);
  }
  const p = new Float64Array(size);
  // The products by the ranks of the classes; −2: not yet computed.
  const rank = new Int32Array(n);
  classes.forEach((c, r) => (rank[c] = r));
  const k = classes.length;
  const products = new Int32Array(k * k).fill(-2);
  const product = (a: number, b: number): number => {
    const at = rank[a] * k + rank[b];
    const known = products[at];
    if (known !== -2) return known;
    const x = a * size;
    const y = b * size;
    // Entries in {−1, 0, 1} give products of at most d in magnitude; other entries in checked
    // arithmetic, where a value beyond the safe integers is refused, not rounded.
    const reversed = w[x + d * d] !== w[y + d * d];
    let c: number;
    if (small[a] && small[b]) {
      // Entries in {−1, 0, 1}: the products are small integers, exact in doubles.
      for (let i = 0; i < d; i++)
        for (let j = 0; j < d; j++) {
          let s = 0;
          for (let k = 0; k < d; k++) s += w[x + i * d + k] * w[y + k * d + j];
          p[i * d + j] = s;
        }
      p[d * d] = reversed ? 1 : 0;
      const code = codeOf(p, 0, size);
      c = code >= 0 ? (byCode.get(code) ?? -1) : (byKey.get(exactProductKey(matrixAt(a), matrixAt(b), reversed)) ?? -1);
    } else {
      // Large entries: the product in integers, exactly (its terms exceed what a double holds).
      const key = exactProductKey(matrixAt(a), matrixAt(b), reversed);
      const entries = key.split('|')[0].split(/[,;]/).map(Number);
      const code = entries.every((v) => v === -1 || v === 0 || v === 1)
        ? codeOf(Float64Array.from([...entries, reversed ? 1 : 0]), 0, size)
        : -1;
      c = code >= 0 ? (byCode.get(code) ?? -1) : (byKey.get(key) ?? -1);
    }
    products[at] = c;
    return c;
  };
  const table = { n, d, entries, classOf, classes, product };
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
  const { classOf, classes, product } = tableOf(ops, who);
  const keeps = metricChecker(basis);
  // Equal operations are kept or dropped together: decided once per class.
  const keptClass = new Uint8Array(ops.length);
  for (const c of classes) keptClass[c] = keeps(ops[c].matrix, tolerance) ? 1 : 0;
  const kept = ops.map((_, i) => keptClass[classOf[i]] === 1);
  if (closed) {
    const keptClasses = classes.filter((c) => keptClass[c]);
    for (const a of keptClasses)
      for (const b of keptClasses) {
        const c = product(a, b);
        if (c >= 0 && !keptClass[c]) {
          throw new RangeError(
            `${who}: the kept operations are not closed under products: operation ${a} and operation ${b} keep the metric within the tolerance ${tolerance}, their product, operation ${c}, does not; the tolerance lies between two distortions of the cell ${shown(basis)}: pass a smaller one to keep fewer operations or a larger one to keep more`,
          );
        }
      }
  }
  return kept.flatMap((k, i) => (k ? [i] : []));
}

// Whether an operation keeps the metric of a cell: the one check of residualOperationsOf (all three
// entry points) and of the cell restrictions of wyckoffDistances.

import { shown } from './checks.js';

type Matrix = readonly (readonly number[])[];

/** The determinant of a 2 × 2 or 3 × 3 matrix. */
function determinant(m: Matrix): number {
  if (m.length === 2) return m[0][0] * m[1][1] - m[0][1] * m[1][0];
  return (
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) -
    m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0]) +
    m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
  );
}

/** The inverse of a regular 2 × 2 or 3 × 3 matrix, by its adjugate. */
function inverseOf(m: Matrix): number[][] {
  const d = determinant(m);
  if (m.length === 2) {
    return [
      [m[1][1] / d, -m[0][1] / d],
      [-m[1][0] / d, m[0][0] / d],
    ];
  }
  const c = (i: number, j: number) => {
    const r = [0, 1, 2].filter((k) => k !== i);
    const s = [0, 1, 2].filter((k) => k !== j);
    return m[r[0]][s[0]] * m[r[1]][s[1]] - m[r[0]][s[1]] * m[r[1]][s[0]];
  };
  // (m⁻¹)_ij = (−1)^(i+j) · minor_ji / det
  return [0, 1, 2].map((i) => [0, 1, 2].map((j) => ((i + j) % 2 === 0 ? 1 : -1) * (c(j, i) / d)));
}

const times = (a: Matrix, b: Matrix): number[][] =>
  a.map((row) => b[0].map((_, j) => row.reduce((s, x, k) => s + x * b[k][j], 0)));
const absolute = (a: Matrix): number[][] => a.map((row) => row.map(Math.abs));
const largest = (a: Matrix): number => Math.max(...a.flat().map(Math.abs));

/**
 * Throws a RangeError unless the integer matrix W of operation `i` has det W = ±1: an operation of a
 * lattice maps a cell onto a cell of the same volume.
 */
export function checkLatticeOperation(w: Matrix, i: number, who: string): void {
  // Exactly, in integers: the products of entries of a unimodular W can pass 2⁵³.
  const { det } = exactAdjugate(w.map((row) => row.map((x) => BigInt(Math.round(x)))));
  if (det !== 1n && det !== -1n) {
    throw new RangeError(
      `${who}: the matrix of operation ${i} has the determinant ${det}, not ±1: it is no operation of a lattice: ${shown(w)}`,
    );
  }
}

/** True for W = 1 or W = −1, which keep every metric exactly (R = ±1). */
const isPlusMinusIdentity = (w: Matrix): boolean =>
  [1, -1].some((sign) => w.every((row, i) => row.every((x, j) => x === (i === j ? sign : 0))));

/** What `metricDeviation` takes from the basis alone: computed once for every W of a list. */
interface BasisParts {
  readonly n: number;
  readonly lengths: readonly number[];
  readonly b: number[][];
  readonly x: number[][];
  readonly absB: number[][];
  readonly absX: number[][];
  /** The largest entry of the residual B̃·X − 1 and its own rounding. */
  readonly residual: number;
}

function basisParts(basis: Matrix): BasisParts {
  const n = basis.length;
  const eps = Number.EPSILON;
  const lengths = basis[0].map((_, j) => Math.hypot(...basis.map((row) => row[j])));
  const b = basis.map((row) => row.map((x, j) => x / lengths[j]));
  const x = inverseOf(b);
  const [absB, absX] = [absolute(b), absolute(x)];
  const residual =
    largest(times(b, x).map((row, i) => row.map((v, j) => v - (i === j ? 1 : 0)))) +
    n * eps * largest(times(absB, absX));
  return { n, lengths, b, x, absB, absX, residual };
}

/**
 * How far the integer matrix W is from keeping the metric of `basis` (columns the basis vectors),
 * measured in the Cartesian frame, where the measure does not depend on the basis: the largest entry
 * of |RᵀR − 1| for R = B·W·B⁻¹, and a bound of its rounding. The columns of B are scaled to length 1
 * first (R does not change), so that edges of very different lengths do not overflow.
 *
 * The bound follows the rounding of each step, with γ_k = k·ε (ε = 2⁻⁵²) per k terms: the product
 * B̃·W̃·X (W̃ = D·W·D⁻¹, D the edge lengths, X the computed inverse of B̃) is off by at most
 * γ_2n·P, P = max(|B̃|·|W̃|·|X|); X itself is off by X·E with the residual E = B̃·X − 1, which moves
 * R by up to n·max|R|·max|E| (E computed, its own rounding γ_n·max(|B̃|·|X|) added); and RᵀR adds
 * γ_n·max|R|²·n. An error ΔR of R moves RᵀR − 1 by at most 2·n·max|R|·max|ΔR|.
 */
function metricDeviation(w: Matrix, parts: BasisParts): { deviation: number; bound: number } {
  const { n, lengths, b, x, absB, absX, residual } = parts;
  const eps = Number.EPSILON;
  const scaled = w.map((row, i) => row.map((x, j) => (x === 0 ? 0 : x * (lengths[i] / lengths[j]))));
  const r = times(times(b, scaled), x);
  const rtr = times(
    r[0].map((_, j) => r.map((row) => row[j])),
    r,
  );
  const deviation = Math.max(...rtr.flatMap((row, i) => row.map((v, j) => Math.abs(v - (i === j ? 1 : 0)))));
  const big = Math.max(1, largest(r));
  const products = 2 * n * eps * largest(times(times(absB, absolute(scaled)), absX));
  const errorOfR = products + n * big * residual;
  const bound = 2 * n * big * errorOfR + n * n * eps * big * big;
  return { deviation, bound };
}

/** A finite double as an exact integer times a power of 2: x = m·2^e. */
function binary(x: number): { m: bigint; e: number } {
  if (x === 0) return { m: 0n, e: 0 };
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, x);
  const hi = view.getUint32(0);
  const lo = view.getUint32(4);
  const exponent = (hi >>> 20) & 0x7ff;
  const fraction = (BigInt(hi & 0xfffff) << 32n) | BigInt(lo);
  const m = exponent === 0 ? fraction : fraction | (1n << 52n);
  const e = (exponent === 0 ? 1 : exponent) - 1075;
  return { m: x < 0 ? -m : m, e };
}

/** The determinant and the adjugate of an integer matrix (2 × 2 or 3 × 3), exactly. */
function exactAdjugate(m: readonly (readonly bigint[])[]): { det: bigint; adj: bigint[][] } {
  if (m.length === 2) {
    return {
      det: m[0][0] * m[1][1] - m[0][1] * m[1][0],
      adj: [
        [m[1][1], -m[0][1]],
        [-m[1][0], m[0][0]],
      ],
    };
  }
  const c = (i: number, j: number): bigint => {
    const r = [0, 1, 2].filter((k) => k !== i);
    const t = [0, 1, 2].filter((k) => k !== j);
    return m[r[0]][t[0]] * m[r[1]][t[1]] - m[r[0]][t[1]] * m[r[1]][t[0]];
  };
  const adj = [0, 1, 2].map((i) => [0, 1, 2].map((j) => ((i + j) % 2 === 0 ? 1n : -1n) * c(j, i)));
  return { det: m[0][0] * adj[0][0] + m[0][1] * adj[1][0] + m[0][2] * adj[2][0], adj };
}

const exactTimes = (a: readonly (readonly bigint[])[], b: readonly (readonly bigint[])[]): bigint[][] =>
  a.map((row) => b[0].map((_, j) => row.reduce((s, x, k) => s + x * b[k][j], 0n)));
const exactTranspose = (a: readonly (readonly bigint[])[]): bigint[][] => a[0].map((_, j) => a.map((row) => row[j]));

/**
 * Whether W keeps the metric of `basis`, decided exactly for the doubles given, where rounding hides
 * the answer of `metricDeviation`: with B = B̂·2^e for an integer matrix B̂, RᵀR − 1 =
 * B⁻ᵀ(WᵀGW − G)B⁻¹ = adj(B̂)ᵀ·(WᵀĜW − Ĝ)·adj(B̂)/det(B̂)², Ĝ = B̂ᵀB̂, in integers; the power of 2
 * cancels.
 */
function keepsMetricExactly(w: Matrix, basis: Matrix, tolerance: number): boolean {
  const parts = basis.map((row) => row.map(binary));
  const e = Math.min(...parts.flat().map((p) => p.e));
  const b = parts.map((row) => row.map((p) => p.m << BigInt(p.e - e)));
  const g = exactTimes(exactTranspose(b), b);
  const wb = w.map((row) => row.map((x) => BigInt(x)));
  const wgw = exactTimes(exactTimes(exactTranspose(wb), g), wb);
  const delta = wgw.map((row, i) => row.map((x, j) => x - g[i][j]));
  const { det, adj } = exactAdjugate(b);
  const m = exactTimes(exactTimes(exactTranspose(adj), delta), adj);
  // |m_ij| < tolerance·det², the tolerance t = tm·2^te exactly.
  const t = binary(tolerance);
  const right = t.m * det * det;
  const abs = (x: bigint) => (x < 0n ? -x : x);
  return m.every((row) =>
    row.every((x) => (t.e >= 0 ? abs(x) < right << BigInt(t.e) : abs(x) << BigInt(-t.e) < right)),
  );
}

/** The decision of the rounded measure: undefined where its rounding hides the answer. */
function decide({ deviation, bound }: { deviation: number; bound: number }, tolerance: number): boolean | undefined {
  // An intermediate beyond the range of a double: the exact check decides.
  if (!Number.isFinite(deviation) || !Number.isFinite(bound)) return undefined;
  if (deviation + bound < tolerance) return true;
  if (deviation - bound >= tolerance) return false;
  return undefined;
}

/**
 * Whether the integer matrix W (its entries rounded to the nearest integers) keeps the metric of `basis`: R = B·W·B⁻¹ orthogonal within
 * `tolerance`, the largest entry of |RᵀR − 1| below it. W = ±1 keeps every metric; otherwise the
 * rounded measure decides (`metricDeviation`), and where its rounding hides the answer, the exact
 * one for the doubles given (`keepsMetricExactly`). The answer does not depend on the basis in which
 * the cell is given, nor on the scale of its edges.
 */
export function keepsMetric(w: Matrix, basis: Matrix, tolerance: number): boolean {
  return metricChecker(basis)(w, tolerance);
}

/**
 * `keepsMetric` for one basis and any number of W: what depends on the basis alone (its edge
 * lengths, the inverse of its unit columns and the rounding of that inverse) is computed once.
 */
export function metricChecker(basis: Matrix): (w: Matrix, tolerance: number) => boolean {
  const parts = basisParts(basis);
  return (w, tolerance) => {
    // W within rounding of an integer matrix, as the callers take it, is that integer matrix.
    const integer = w.map((row) => row.map((x) => Math.round(x) + 0));
    if (isPlusMinusIdentity(integer)) return true;
    return decide(metricDeviation(integer, parts), tolerance) ?? keepsMetricExactly(integer, basis, tolerance);
  };
}

/** The exact key of an integer matrix W (its entries rounded to integers) with time reversal: equal for equal operations, whatever their size. */
export function exactKey(w: Matrix, timeReversal: boolean): string {
  return `${w.map((row) => row.map((x) => BigInt(Math.round(x)).toString()).join(',')).join(';')}|${timeReversal ? 1 : 0}`;
}

/**
 * The exact key (`exactKey`) of the product of two integer matrices with time reversal, computed in
 * integers: the products of large entries of a unimodular W exceed what a double holds exactly,
 * although the product itself is small.
 */
export function exactProductKey(a: Matrix, b: Matrix, timeReversal: boolean): string {
  const x = a.map((row) => row.map((v) => BigInt(Math.round(v))));
  const y = b.map((row) => row.map((v) => BigInt(Math.round(v))));
  const p = x.map((row) => y[0].map((_, j) => row.reduce((s, v, k) => s + v * y[k][j], 0n)));
  return `${p.map((row) => row.map((v) => v.toString()).join(',')).join(';')}|${timeReversal ? 1 : 0}`;
}

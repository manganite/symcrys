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
  const d = Math.round(determinant(w));
  if (d !== 1 && d !== -1) {
    throw new RangeError(
      `${who}: the matrix of operation ${i} has the determinant ${d}, not ±1: it is no operation of a lattice: ${shown(w)}`,
    );
  }
}

/**
 * How far the integer matrix W is from keeping the metric of `basis` (columns the basis vectors),
 * measured in the Cartesian frame, where the measure does not depend on the basis: the largest entry
 * of |RᵀR − 1| for R = B·W·B⁻¹, and a bound of its rounding. The columns of B are scaled to length 1
 * first (R does not change), so that edges of very different lengths do not overflow; the bound is
 * 4·n·ε·max(|B̃|·|W̃|·|B̃⁻¹|)·max(1, max|R|) for the scaled B̃ and W̃ = D·W·D⁻¹, D the edge lengths.
 */
function metricDeviation(w: Matrix, basis: Matrix): { deviation: number; bound: number } {
  const n = basis.length;
  const lengths = basis[0].map((_, j) => Math.hypot(...basis.map((row) => row[j])));
  const b = basis.map((row) => row.map((x, j) => x / lengths[j]));
  const scaled = w.map((row, i) => row.map((x, j) => (x === 0 ? 0 : (x * lengths[i]) / lengths[j])));
  const bInverse = inverseOf(b);
  const r = times(times(b, scaled), bInverse);
  const rtr = times(
    r[0].map((_, j) => r.map((row) => row[j])),
    r,
  );
  const deviation = Math.max(...rtr.flatMap((row, i) => row.map((x, j) => Math.abs(x - (i === j ? 1 : 0)))));
  const bound =
    4 *
    n *
    Number.EPSILON *
    largest(times(times(absolute(b), absolute(scaled)), absolute(bInverse))) *
    Math.max(1, largest(r));
  return { deviation, bound };
}

/**
 * Whether the integer matrix W keeps the metric of `basis`: R = B·W·B⁻¹ orthogonal within
 * `tolerance` (`metricDeviation`). `true` if the deviation lies below the tolerance by more than its
 * rounding bound, `false` if it lies above it by the bound or more (or beyond the range of a
 * double), and `undefined` if the rounding of a skew basis hides the answer.
 */
export function keepsMetric(w: Matrix, basis: Matrix, tolerance: number): boolean | undefined {
  const { deviation, bound } = metricDeviation(w, basis);
  if (!Number.isFinite(deviation)) return false;
  if (deviation + bound < tolerance) return true;
  if (deviation - bound >= tolerance) return false;
  return undefined;
}

/**
 * `keepsMetric` for operation `i` of a list, its undecided answer a RangeError that names the
 * operation, the deviation and the bound of its rounding.
 */
export function keepsMetricOf(w: Matrix, basis: Matrix, tolerance: number, i: number, who: string): boolean {
  const kept = keepsMetric(w, basis, tolerance);
  if (kept !== undefined) return kept;
  const { deviation, bound } = metricDeviation(w, basis);
  throw new RangeError(
    `${who}: whether operation ${i} keeps the metric of the basis cannot be decided at the tolerance ${tolerance}: ` +
      `R = B·W·B⁻¹ deviates from an orthogonal matrix by ${deviation.toPrecision(2)}, and rounding in so skew a basis ` +
      `can be ${bound.toPrecision(2)}; pass a reduced basis of the cell (latticeFromParameters gives one) or a larger tolerance`,
  );
}

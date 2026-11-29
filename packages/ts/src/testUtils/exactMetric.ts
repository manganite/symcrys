/**
 * Whether an integer matrix W keeps the metric of a basis B of doubles within a tolerance, decided
 * exactly: the largest entry of |RᵀR − 1| for R = B·W·B⁻¹ against the tolerance, in rational
 * arithmetic on the doubles as given. Test-only: an independent derivation of what
 * `residualOperationsOf` keeps.
 *
 * R does not change when B is scaled, so B is scaled by a power of 2 to an integer matrix B̂; with
 * B̂⁻¹ = adj(B̂)/det B̂, RᵀR − 1 = (adj(B̂)ᵀ·Wᵀ·B̂ᵀB̂·W·adj(B̂) − det²·1)/det².
 */

type Matrix = readonly (readonly number[])[];

/** A finite double as an exact integer times a power of 2. */
function parts(x: number): { m: bigint; e: number } {
  if (x === 0) return { m: 0n, e: 0 };
  let e = 0;
  let v = x;
  while (!Number.isInteger(v)) {
    v *= 2;
    e -= 1;
  }
  return { m: BigInt(v), e };
}

const times = (a: bigint[][], b: bigint[][]): bigint[][] =>
  a.map((row) => b[0].map((_, j) => row.reduce((s, x, k) => s + x * b[k][j], 0n)));
const transposed = (a: bigint[][]): bigint[][] => a[0].map((_, j) => a.map((row) => row[j]));

/** The adjugate and the determinant of a 2 × 2 or 3 × 3 integer matrix. */
function adjugate(m: bigint[][]): { adj: bigint[][]; det: bigint } {
  if (m.length === 2) {
    return {
      adj: [
        [m[1][1], -m[0][1]],
        [-m[1][0], m[0][0]],
      ],
      det: m[0][0] * m[1][1] - m[0][1] * m[1][0],
    };
  }
  const minor = (i: number, j: number): bigint => {
    const [r0, r1] = [0, 1, 2].filter((k) => k !== i);
    const [c0, c1] = [0, 1, 2].filter((k) => k !== j);
    return m[r0][c0] * m[r1][c1] - m[r0][c1] * m[r1][c0];
  };
  const adj = [0, 1, 2].map((i) => [0, 1, 2].map((j) => ((i + j) % 2 === 0 ? 1n : -1n) * minor(j, i)));
  return { adj, det: m[0][0] * adj[0][0] + m[0][1] * adj[1][0] + m[0][2] * adj[2][0] };
}

/** True if W keeps the metric of `basis` within `tolerance`: every entry of |RᵀR − 1| below it. */
export function keepsMetricExactly(w: Matrix, basis: Matrix, tolerance: number): boolean {
  const p = basis.map((row) => row.map(parts));
  const e = Math.min(...p.flat().map((x) => x.e));
  const b = p.map((row) => row.map((x) => x.m << BigInt(x.e - e)));
  const { adj, det } = adjugate(b);
  const wb = w.map((row) => row.map((x) => BigInt(x)));
  const g = times(transposed(b), b);
  const inner = times(times(times(times(transposed(adj), transposed(wb)), g), wb), adj);
  const t = parts(tolerance);
  const d2 = det * det;
  const abs = (x: bigint) => (x < 0n ? -x : x);
  // |inner_ij − δ_ij·det²| < t.m·2^t.e·det²
  return inner.every((row, i) =>
    row.every((x, j) => {
      const left = abs(x - (i === j ? d2 : 0n));
      return t.e >= 0 ? left < (t.m * d2) << BigInt(t.e) : left << BigInt(-t.e) < t.m * d2;
    }),
  );
}

/** The product of two integer matrices, exactly. */
export function integerProduct(a: Matrix, b: Matrix): number[][] {
  return a.map((row) => b[0].map((_, j) => row.reduce((s, x, k) => s + x * b[k][j], 0)));
}

/** The index of an integer matrix in a list of operations (by `matrix`), or −1. */
export function indexOfMatrix(list: readonly { readonly matrix: Matrix }[], m: Matrix): number {
  return list.findIndex((op) => op.matrix.every((row, i) => row.every((x, j) => x === m[i][j])));
}

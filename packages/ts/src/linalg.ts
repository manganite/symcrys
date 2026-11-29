/**
 * 3×3 linear algebra on Cartesian vectors and matrices. Matrices are row-major: `m[i][j]` is row
 * i, column j, and a matrix acts on a column vector from the left.
 */

import { deepFreeze } from './freeze.js';
import { EPSILON, JACOBI_SETTLED, SINGULAR_RATIO, SNAP_EPSILON } from './tolerances.js';

/** A Cartesian vector. */
export type Vec3 = readonly [number, number, number];

/** A Cartesian 3×3 matrix, as three rows. */
export type Mat3 = readonly [Vec3, Vec3, Vec3];

// Frozen: they are shared by the modules and put into cached lists.
export const IDENTITY: Mat3 = deepFreeze([
  [1, 0, 0],
  [0, 1, 0],
  [0, 0, 1],
] as const);

export const INVERSION: Mat3 = deepFreeze([
  [-1, 0, 0],
  [0, -1, 0],
  [0, 0, -1],
] as const);

/** Builds a matrix from a row accessor. */
function build(f: (i: number, j: number) => number): Mat3 {
  return [
    [f(0, 0), f(0, 1), f(0, 2)],
    [f(1, 0), f(1, 1), f(1, 2)],
    [f(2, 0), f(2, 1), f(2, 2)],
  ];
}

/** The dot product of two vectors of three components. */
export function dot(a: Vec3, b: Vec3): number {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

/** The cross product a × b. */
export function cross(a: Vec3, b: Vec3): Vec3 {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}

/** 2^k for any integer k from −1074 to 1023, exactly. */
export const pow2 = (k: number): number =>
  k > 1000 ? 2 ** 1000 * 2 ** (k - 1000) : k < -1000 ? 2 ** -1000 * 2 ** (k + 1000) : 2 ** k;

/** The band of magnitudes within which a vector is not scaled: 2⁻³⁰⁰ to 2³⁰⁰, about 10⁻⁹⁰ to 10⁹⁰. */
const UNSCALED_BELOW = 2 ** 300;
const UNSCALED_ABOVE = 2 ** -300;

/**
 * The scale of a vector whose largest entry in magnitude is x: 1 if x lies within 2⁻³⁰⁰ to 2³⁰⁰,
 * where products of three such numbers neither overflow nor underflow, and otherwise a power of 2
 * near x (within a factor of 2). Multiplying and dividing by a power of 2 is exact wherever the
 * result neither overflows nor underflows, so a computation on scaled numbers has the digits of
 * the unscaled one; inside the band nothing is scaled at all. 1 for 0.
 */
export function scaleOf(x: number): number {
  const m = Math.abs(x);
  if (m === 0 || !Number.isFinite(m) || (m >= UNSCALED_ABOVE && m <= UNSCALED_BELOW)) return 1;
  return pow2(Math.max(-1074, Math.min(1023, Math.floor(Math.log2(m)))));
}

/** The vector of length 1 in the direction of `v` (NaN components for the zero vector). */
export function normalize(v: Vec3): Vec3 {
  // Scaled by a power of 2 near the largest component first, so that hypot neither overflows nor
  // loses subnormal digits.
  const m = scaleOf(Math.max(Math.abs(v[0]), Math.abs(v[1]), Math.abs(v[2])));
  const w = [v[0] / m, v[1] / m, v[2] / m];
  const n = Math.hypot(w[0], w[1], w[2]);
  return [w[0] / n, w[1] / n, w[2] / n];
}

/** The product a·b. */
export function multiply(a: Mat3, b: Mat3): Mat3 {
  return build((i, j) => a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j]);
}

/** The matrix applied to a vector, m·v. */
export function apply(m: Mat3, v: Vec3): Vec3 {
  return [
    m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
    m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
    m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
  ];
}

export function transpose(a: Mat3): Mat3 {
  return build((i, j) => a[j][i]);
}

export function det(a: Mat3): number {
  return (
    a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) -
    a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0]) +
    a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
  );
}

export function trace(a: Mat3): number {
  return a[0][0] + a[1][1] + a[2][2];
}

/** The rotation by `angle` (radians, right-handed) about the axis `a` (Rodrigues' formula). */
export function rotationAbout(a: Vec3, angle: number): Mat3 {
  const [x, y, z] = normalize(a);
  const c = Math.cos(angle);
  const s = Math.sin(angle);
  const k = 1 - c;
  return [
    [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
    [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
    [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
  ];
}

/** Proper rotation by `angleDeg` degrees about the z axis (counter-clockwise seen from +z). */
export function rotationZ(angleDeg: number): Mat3 {
  const r = (angleDeg * Math.PI) / 180;
  const c = Math.cos(r);
  const s = Math.sin(r);
  return snap([
    [c, -s, 0],
    [s, c, 0],
    [0, 0, 1],
  ]);
}

/** Proper rotation by `angleDeg` degrees about the x axis. */
export function rotationX(angleDeg: number): Mat3 {
  const r = (angleDeg * Math.PI) / 180;
  const c = Math.cos(r);
  const s = Math.sin(r);
  return snap([
    [1, 0, 0],
    [0, c, -s],
    [0, s, c],
  ]);
}

/** Proper rotation by `angleDeg` degrees about the y axis. */
export function rotationY(angleDeg: number): Mat3 {
  const r = (angleDeg * Math.PI) / 180;
  const c = Math.cos(r);
  const s = Math.sin(r);
  return snap([
    [c, 0, s],
    [0, 1, 0],
    [-s, 0, c],
  ]);
}

/**
 * Exact values for snapping: the entries of every point-group operation in the frames of symcrys
 * (0, ±1, and ±1/2, ±√3/2 in the trigonal and hexagonal groups), and ±√2/2, the entries of the
 * 45° setting frame (rotationZ(45), which is snapped as well).
 */
const SNAP_VALUES = [0, 1, -1, 0.5, -0.5, Math.SQRT1_2, -Math.SQRT1_2, Math.sqrt(3) / 2, -Math.sqrt(3) / 2];

/** Replaces each entry within `epsilon` (default SNAP_EPSILON) of an exact value by that value (this also turns −0 into 0). */
export function snap(a: Mat3, epsilon = SNAP_EPSILON): Mat3 {
  return build((i, j) => {
    const v = a[i][j];
    for (const s of SNAP_VALUES) if (Math.abs(v - s) < epsilon) return s;
    return v;
  });
}

/** True if all entries agree within EPSILON. */
export function matricesEqual(a: Mat3, b: Mat3): boolean {
  for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) if (Math.abs(a[i][j] - b[i][j]) > EPSILON) return false;
  return true;
}

/** The length of a vector, its components scaled by a power of 2 near the largest first (Infinity if it is longer than the largest double). */
export function lengthOf(v: readonly number[]): number {
  const m = scaleOf(Math.max(...v.map(Math.abs)));
  return m * Math.hypot(...v.map((x) => x / m));
}

/** The lengths of the columns of `a`. */
export const columnLengths = (a: Mat3): [number, number, number] =>
  [0, 1, 2].map((j) => lengthOf([a[0][j], a[1][j], a[2][j]])) as [number, number, number];

/**
 * The columns of `a` divided by their scales (`scaleOf` of their largest entry), A = Ã·D, with the
 * scales D: Ã computes with the digits of A, exactly scaled, and a column inside the band is left
 * as it is.
 */
export function scaledColumns(a: Mat3): { columns: Mat3; scales: [number, number, number] } {
  const scales = [0, 1, 2].map((j) => scaleOf(Math.max(Math.abs(a[0][j]), Math.abs(a[1][j]), Math.abs(a[2][j])))) as [
    number,
    number,
    number,
  ];
  return { columns: build((i, j) => a[i][j] / scales[j]), scales };
}

/** The determinant of `a` and the inverse by its adjugate, unscaled. */
function adjugateInverse(a: Mat3): Mat3 {
  const d = det(a);
  const c = (i: number, j: number): number => {
    const [r0, r1] = [0, 1, 2].filter((k) => k !== i);
    const [s0, s1] = [0, 1, 2].filter((k) => k !== j);
    return a[r0][s0] * a[r1][s1] - a[r0][s1] * a[r1][s0];
  };
  return build((i, j) => ((i + j) % 2 === 0 ? 1 : -1) * (c(j, i) / d));
}

/**
 * True if `a` is singular within rounding: |det a| at most `SINGULAR_RATIO` times the product of
 * its column lengths, decided on the columns scaled by powers of 2 (`scaledColumns`), so that the
 * criterion does not depend on the scale of the columns (a basis of edges 10²⁰⁰ or 10⁻²⁰⁰ is
 * regular). The one criterion for `inverse` and for the bases of the cell functions. Also true for
 * a zero column and for a matrix with NaN or an infinite entry.
 */
export function isSingular(a: Mat3): boolean {
  if (!a.every((row) => row.every(Number.isFinite))) return true;
  const u = scaledColumns(a).columns;
  const bound = [0, 1, 2].reduce((p, j) => p * Math.hypot(u[0][j], u[1][j], u[2][j]), 1);
  // A comparison that is false for 0, so a matrix with a zero column counts as singular.
  return !(Math.abs(det(u)) > SINGULAR_RATIO * bound);
}

/**
 * The inverse of a regular matrix, by the adjugate of the matrix with its columns scaled by powers
 * of 2, A = Ã·D, so A⁻¹ = D⁻¹·Ã⁻¹; throws for a singular one (`isSingular`), whatever the scale of
 * its entries. An entry of the inverse beyond the range of a double is infinite; the functions that
 * return one check their result.
 */
export function inverse(a: Mat3): Mat3 {
  if (isSingular(a)) throw new RangeError('inverse: singular matrix');
  const { columns, scales } = scaledColumns(a);
  const x = adjugateInverse(columns);
  return build((i, j) => x[i][j] / scales[i]);
}

/** The transformed matrix s·a·sᵀ, for an orthogonal s. */
export function conjugate(a: Mat3, s: Mat3): Mat3 {
  return multiply(multiply(s, a), transpose(s));
}

/**
 * The operator norm ‖M‖₂: the largest length of M·v over unit vectors v, the square root of the
 * largest eigenvalue of MᵀM, found by Jacobi rotations of that symmetric matrix.
 */
export function operatorNorm(m: Mat3): number {
  const a = multiply(transpose(m), m).map((row) => [...row]);
  for (let sweep = 0; sweep < 50; sweep++) {
    const off = Math.abs(a[0][1]) + Math.abs(a[0][2]) + Math.abs(a[1][2]);
    if (off <= JACOBI_SETTLED * (Math.abs(a[0][0]) + Math.abs(a[1][1]) + Math.abs(a[2][2])) || off === 0) break;
    for (const [p, q] of [
      [0, 1],
      [0, 2],
      [1, 2],
    ] as const) {
      if (a[p][q] === 0) continue;
      // The rotation in the plane p, q that zeroes a[p][q].
      const theta = (a[q][q] - a[p][p]) / (2 * a[p][q]);
      const t = Math.sign(theta || 1) / (Math.abs(theta) + Math.sqrt(theta * theta + 1));
      const c = 1 / Math.sqrt(t * t + 1);
      const s = t * c;
      for (let k = 0; k < 3; k++) {
        const akp = a[k][p];
        const akq = a[k][q];
        a[k][p] = c * akp - s * akq;
        a[k][q] = s * akp + c * akq;
      }
      for (let k = 0; k < 3; k++) {
        const apk = a[p][k];
        const aqk = a[q][k];
        a[p][k] = c * apk - s * aqk;
        a[q][k] = s * apk + c * aqk;
      }
    }
  }
  return Math.sqrt(Math.max(0, a[0][0], a[1][1], a[2][2]));
}

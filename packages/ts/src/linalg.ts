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

/** The vector of length 1 in the direction of `v` (NaN components for the zero vector). */
export function normalize(v: Vec3): Vec3 {
  const n = Math.hypot(v[0], v[1], v[2]);
  return [v[0] / n, v[1] / n, v[2] / n];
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

/** The lengths of the columns of `a`. */
export const columnLengths = (a: Mat3): [number, number, number] =>
  [0, 1, 2].map((j) => Math.hypot(a[0][j], a[1][j], a[2][j])) as [number, number, number];

/**
 * True if `a` is singular within rounding: with its columns scaled to length 1, |det| at most
 * `SINGULAR_RATIO`, so that the criterion does not depend on the scale of the columns (a basis of
 * edges 10²⁰⁰ or 10⁻²⁰⁰ is regular). The one criterion for `inverse` and for the bases of the cell
 * functions. Also true for a zero column and for a matrix with NaN or an infinite entry.
 */
export function isSingular(a: Mat3): boolean {
  const lengths = columnLengths(a);
  if (!lengths.every((l) => Number.isFinite(l) && l > 0)) return true;
  // A comparison that is false for NaN, so a matrix with NaN counts as singular.
  return !(Math.abs(det(build((i, j) => a[i][j] / lengths[j]))) > SINGULAR_RATIO);
}

/**
 * The inverse of a regular matrix (by the adjugate of the matrix with its columns scaled to length
 * 1, A = Ã·D, so A⁻¹ = D⁻¹·Ã⁻¹); throws for a singular one (`isSingular`), whatever the scale of its
 * entries. An entry of the inverse beyond the range of a double is infinite; the functions that
 * return one check their result.
 */
export function inverse(a: Mat3): Mat3 {
  if (isSingular(a)) throw new RangeError('inverse: singular matrix');
  const lengths = columnLengths(a);
  const u = build((i, j) => a[i][j] / lengths[j]);
  const d = det(u);
  const c = (i: number, j: number): number => {
    const [r0, r1] = [0, 1, 2].filter((k) => k !== i);
    const [s0, s1] = [0, 1, 2].filter((k) => k !== j);
    return u[r0][s0] * u[r1][s1] - u[r0][s1] * u[r1][s0];
  };
  return build((i, j) => (((i + j) % 2 === 0 ? 1 : -1) * (c(j, i) / d)) / lengths[i]);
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

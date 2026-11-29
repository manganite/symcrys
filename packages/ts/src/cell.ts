/**
 * Unit cell, metric and angles, for any cell (docs/conventions.md, "Cell, metric and indices").
 * Plain data in and out: a basis is a 3×3 matrix whose columns are a, b, c in Cartesian
 * coordinates, as `latticeBasis` gives it; lengths in any unit, angles in degrees.
 */

import {
  checkFields,
  checkObject,
  checkOptions,
  representable,
  shown,
  TOLERANCE_KEYS,
  everyEntry,
  checkArgumentCount,
} from './checks.js';
import {
  columnLengths,
  cross,
  dot,
  inverse,
  isSingular,
  pow2,
  scaleOf,
  scaledColumns,
  transpose,
  type Mat3,
  type Vec3,
} from './linalg.js';
import { checkTimeReversal, type CartesianOperation as MagneticOperation } from './operations.js';
import { FLAT_CELL_RADICAND, INTEGER_EPSILON, toleranceOf, type ToleranceOptions } from './tolerances.js';
import { deepFreeze } from './freeze.js';
import { keptIndices } from './residual.js';

/** The lattice parameters of a cell: edge lengths and angles in degrees (α between b and c, β between a and c, γ between a and b). */
export interface LatticeParameters {
  /** Edge length a. */
  readonly a: number;
  /** Edge length b. */
  readonly b: number;
  /** Edge length c. */
  readonly c: number;
  /** Angle α between b and c, in degrees. */
  readonly alpha: number;
  /** Angle β between a and c, in degrees. */
  readonly beta: number;
  /** Angle γ between a and b, in degrees. */
  readonly gamma: number;
}

/** The three cell angles in degrees. */
export interface CellAngles {
  /** Angle α between b and c, in degrees. */
  readonly alpha: number;
  /** Angle β between a and c, in degrees. */
  readonly beta: number;
  /** Angle γ between a and b, in degrees. */
  readonly gamma: number;
}

/** An operation of a list given to `residualOperationsOf`: at least its matrix W; other fields are kept as they are, not checked. */
export interface CellOperation {
  /** The integer 3×3 matrix W acting on lattice coordinates (the `matrix` of an operation). */
  readonly matrix: Mat3;
}

/**
 * The result of `residualOperationsOf`: the kept operations of the caller and their indices in the
 * list given, so that data of the caller's own can be filtered in step.
 */
export interface ResidualOperations<T> {
  /** The kept records of the caller, as they are, in the order of the list. */
  readonly operations: readonly T[];
  /** The indices of the kept operations in the list given, ascending. */
  readonly indices: readonly number[];
}

/** Options of `isValidCell`. */
export interface IsValidCellOptions {
  /**
   * The smallest accepted ratio V/(abc) of the cell volume to the volume of the box of its edge
   * lengths, from 0 to 1 (1 only for orthogonal axes); default 0, which accepts every cell that
   * `isValidCell` otherwise accepts. A ratio near 0 is a nearly flat cell.
   */
  readonly minVolumeRatio?: number;
}

const DEG = Math.PI / 180;

/** Cosine of an angle in degrees, exact at the multiples of 30° that cells use (90°, 60°, 120°, 180°). */
function cosDeg(x: number): number {
  const r = x % 360;
  const exact: Record<number, number> = { 0: 1, 60: 0.5, 90: 0, 120: -0.5, 180: -1, 240: -0.5, 270: 0, 300: 0.5 };
  const k = r < 0 ? r + 360 : r;
  return k in exact ? exact[k] : Math.cos(x * DEG);
}

/** The radicand of the volume, 1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ. */
function radicand({ alpha, beta, gamma }: CellAngles): number {
  const [ca, cb, cg] = [alpha, beta, gamma].map(cosDeg);
  return 1 - ca * ca - cb * cb - cg * cg + 2 * ca * cb * cg;
}

function anglesOk({ alpha, beta, gamma }: CellAngles): boolean {
  return [alpha, beta, gamma].every((x) => typeof x === 'number' && Number.isFinite(x) && x > 0 && x < 180);
}

/**
 * Whether three angles (degrees) belong to a cell: each between 0° and 180°, and the three axes not
 * in one plane (the volume radicand 1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ exceeds 10⁻¹², i.e.
 * V/(abc) > 10⁻⁶: a cell that is flat within rounding is refused). With
 * `minVolumeRatio` (from 0 to 1, default 0) also refuses nearly flat cells, whose ratio V/(abc), the
 * square root of the radicand, is smaller. The parameters of a whole cell may be passed; its edges
 * are not read. Throws a RangeError for a `minVolumeRatio` that is not a number from 0 to 1, an
 * angle that is not a finite number, and a field other than the angles and the edges.
 */
export function isValidCell(angles: CellAngles, options?: IsValidCellOptions): boolean {
  checkArgumentCount('isValidCell', arguments.length, 2);
  checkOptions(options, ['minVolumeRatio'], 'isValidCell');
  checkObject(angles, 'isValidCell takes the angles { alpha, beta, gamma }');
  // The parameters of a whole cell pass too; its edges are not read.
  checkFields(angles, ['alpha', 'beta', 'gamma', 'a', 'b', 'c'], 'isValidCell: the record of the angles');
  // Numbers out of range are no cell (false); anything else is wrong input.
  for (const name of ['alpha', 'beta', 'gamma'] as const) {
    const x = (angles as Partial<CellAngles>)[name];
    if (!(typeof x === 'number' && Number.isFinite(x))) {
      throw new RangeError(`The angle ${name} must be a finite number of degrees, not ${shown(x)}`);
    }
  }
  if (!anglesOk(angles)) return false;
  const min = options?.minVolumeRatio ?? 0;
  if (!(typeof min === 'number' && min >= 0 && min <= 1))
    throw new RangeError(`isValidCell: minVolumeRatio must be a number from 0 to 1, not ${String(min)}`);
  const r = radicand(angles);
  if (!(r > FLAT_CELL_RADICAND)) return false;
  return Math.sqrt(r) >= min;
}

function checkEdges(p: LatticeParameters): void {
  checkObject(p, 'latticeFromParameters takes the parameters { a, b, c, alpha, beta, gamma }');
  checkFields(p, ['a', 'b', 'c', 'alpha', 'beta', 'gamma'], 'latticeFromParameters: the record of the parameters');
  const { a, b, c } = p;
  for (const [name, x] of [
    ['a', a],
    ['b', b],
    ['c', c],
  ] as const) {
    if (typeof x !== 'number' || !Number.isFinite(x) || x <= 0) {
      throw new RangeError(`latticeFromParameters: edge ${name} must be a positive number, not ${shown(x)}`);
    }
  }
}

/**
 * The Cartesian basis of a cell as the columns of a 3×3 matrix, in the frame of this library for a
 * general cell: a along x, b in the xy plane (y > 0 for γ < 180°), c towards +z. It is the frame of
 * `latticeBasis` where that exists (hexagonal axes: x ∥ a, z ∥ c), so a cell with the angles of a
 * family has that family's basis scaled by the edge lengths. For the monoclinic family with unique
 * axis b, b lies along y (docs/conventions.md, "Cell, metric and indices"). The basis is
 * right-handed. Throws a RangeError for an edge that is not positive and for angles that give no cell.
 */
export function latticeFromParameters(parameters: LatticeParameters): Mat3 {
  checkArgumentCount('latticeFromParameters', arguments.length, 1);
  checkEdges(parameters);
  const { alpha, beta, gamma } = parameters;
  if (!isValidCell({ alpha, beta, gamma })) {
    throw new RangeError(
      `latticeFromParameters: angles ${parameters.alpha}°, ${parameters.beta}°, ${parameters.gamma}° give no cell`,
    );
  }
  const ca = cosDeg(parameters.alpha);
  const cb = cosDeg(parameters.beta);
  const cg = cosDeg(parameters.gamma);
  const sg = Math.sqrt(1 - cg * cg);
  const volumeRatio = Math.sqrt(radicand(parameters));
  // columns: a = (a, 0, 0), b = (b cos γ, b sin γ, 0), c = (c cos β, c (cos α − cos β cos γ)/sin γ, c V/(abc sin γ))
  const cy = (parameters.c * (ca - cb * cg)) / sg;
  const cz = (parameters.c * volumeRatio) / sg;
  return deepFreeze([
    [parameters.a + 0, parameters.b * cg + 0, parameters.c * cb + 0],
    [0, parameters.b * sg + 0, cy + 0],
    [0, 0, cz + 0],
  ]);
}

function columns(basis: Mat3): [Vec3, Vec3, Vec3] {
  return [0, 1, 2].map((j) => [basis[0][j], basis[1][j], basis[2][j]] as const) as [Vec3, Vec3, Vec3];
}

const norm = (v: Vec3): number => Math.hypot(v[0], v[1], v[2]);

function checkBasis(basis: Mat3, who: string): void {
  const ok =
    Array.isArray(basis) &&
    basis.length === 3 &&
    everyEntry(
      basis,
      (r) => Array.isArray(r) && r.length === 3 && everyEntry(r, (x) => typeof x === 'number' && Number.isFinite(x)),
    );
  if (!ok) throw new RangeError(`${who}: the basis must be a 3×3 matrix of finite numbers`);
  if (!columnLengths(basis).every(Number.isFinite)) {
    throw new RangeError(`${who}: an edge of the basis is longer than the largest double (about 1.8e308)`);
  }
  if (isSingular(basis)) throw new RangeError(`${who}: singular basis`);
}

/**
 * The lattice parameters of a basis given as the columns of a Cartesian matrix: the edge lengths and
 * the angles in degrees. Independent of the orientation of the basis in the Cartesian frame (and
 * of its handedness). Throws a RangeError for a singular matrix.
 */
export function latticeParameters(basis: Mat3): LatticeParameters {
  checkArgumentCount('latticeParameters', arguments.length, 1);
  checkBasis(basis, 'latticeParameters');
  const [a, b, c] = columns(basis);
  // norm and angleOf scale their vectors, so the edges of a cell may lie near either end of the range.
  return deepFreeze({
    a: norm(a),
    b: norm(b),
    c: norm(c),
    alpha: angleOf(b, c),
    beta: angleOf(a, c),
    gamma: angleOf(a, b),
  });
}

/**
 * The metric tensor G = AᵀA of a basis A (columns a, b, c): g_ij = a_i · a_j, in the unit of the edge
 * lengths squared. Throws a RangeError for a singular basis and for a metric that a double cannot
 * hold (an entry beyond about 1.8·10³⁰⁸, or the square of an edge below the smallest double).
 */
export function metricTensor(basis: Mat3): Mat3 {
  checkArgumentCount('metricTensor', arguments.length, 1);
  checkBasis(basis, 'metricTensor');
  // AᵀA as it stands where no product of two entries overflows or loses digits below the normal
  // doubles, and no sum overflows: the digits of the unscaled formula, the metric of an integer cell
  // exactly.
  const plain = unscaledMetric(basis);
  if (plain) return deepFreeze(plain);
  // Otherwise g_ij = s_i·s_j·(ã_i · ã_j) for the columns scaled by powers of 2, a_i = s_i·ã_i, so
  // that no product overflows or vanishes where g_ij does not; the larger scale is applied first.
  const { columns: u, scales } = scaledColumns(basis);
  const unit = columns(u);
  const g = unit.map((x, i) =>
    unit.map((y, j) => {
      const [big, small] = scales[i] >= scales[j] ? [scales[i], scales[j]] : [scales[j], scales[i]];
      return dot(x, y) * big * small + 0;
    }),
  ) as unknown as Mat3;
  representable(g, 'metricTensor');
  if (!g.every((row, i) => row[i] > 0)) {
    throw new RangeError(
      'metricTensor: the result cannot be represented: the square of an edge length lies below the smallest double',
    );
  }
  return deepFreeze(g);
}

/**
 * A product that lies below 2⁻¹⁰²² has lost digits, by at most 2⁻¹⁰²² each: a sum of three such
 * terms keeps its digits where it is at least 2⁻⁹⁶⁰.
 */
const MIN_NORMAL = 2 ** -1022;
const UNDERFLOW_HARMLESS = 2 ** -960;

/**
 * G = AᵀA term by term, or undefined where a product or a sum overflows, a product that lost digits
 * below the normal doubles enters an entry below 2⁻⁹⁶⁰, or a diagonal entry vanishes.
 */
function unscaledMetric(basis: Mat3): Mat3 | undefined {
  const g = [0, 1, 2].map(() => [0, 0, 0]);
  for (let i = 0; i < 3; i++)
    for (let j = 0; j < 3; j++) {
      let sum = 0;
      let lost = false;
      for (let k = 0; k < 3; k++) {
        const [x, y] = [basis[k][i], basis[k][j]];
        const term = x * y;
        if (!Number.isFinite(term)) return undefined;
        if (x !== 0 && y !== 0 && Math.abs(term) < MIN_NORMAL) lost = true;
        sum += term;
      }
      if (!Number.isFinite(sum) || (lost && Math.abs(sum) < UNDERFLOW_HARMLESS)) return undefined;
      g[i][j] = sum + 0;
    }
  return g.every((row, i) => row[i] > 0) ? (g as unknown as Mat3) : undefined;
}

/**
 * The reciprocal basis B = A⁻ᵀ of a basis A (columns a, b, c) as the columns a*, b*, c*, with
 * a_i · a*_j = δ_ij (no factor 2π), in the inverse unit of the edge lengths. Throws a RangeError
 * for a singular basis and for an entry beyond the range of a double.
 */
export function reciprocalBasis(basis: Mat3): Mat3 {
  checkArgumentCount('reciprocalBasis', arguments.length, 1);
  checkBasis(basis, 'reciprocalBasis');
  return deepFreeze(representable(transpose(inverse(basis)), 'reciprocalBasis'));
}

function vector(v: Vec3, name: string): Vec3 {
  if (!Array.isArray(v) || v.length !== 3 || !everyEntry(v, (x) => typeof x === 'number' && Number.isFinite(x))) {
    throw new RangeError(`${name} must be three finite numbers`);
  }
  if (v.every((x) => x === 0)) throw new RangeError(`${name} must not be the zero vector`);
  return v;
}

/** `v` divided by a power of 2 near its largest component: the same direction and digits, entries of at most 2. */
const scaled = (v: Vec3): Vec3 => {
  const m = scaleOf(Math.max(Math.abs(v[0]), Math.abs(v[1]), Math.abs(v[2])));
  return [v[0] / m, v[1] / m, v[2] / m];
};

/**
 * The angle in degrees between two vectors, from atan2 of |u × v| and u · v, each vector scaled by its
 * largest component first, so that neither product overflows or vanishes.
 */
function angleOf(u: Vec3, v: Vec3): number {
  const [p, q] = [scaled(u), scaled(v)];
  return Math.atan2(norm(cross(p, q)), dot(p, q)) / DEG + 0;
}

/** A non-zero finite x as m·2^e with 1 ≤ |m| < 2, exactly. */
function binary(x: number): { m: number; e: number } {
  let e = Math.floor(Math.log2(Math.abs(x)));
  let m = x / pow2(e);
  if (Math.abs(m) >= 2) [m, e] = [m / 2, e + 1];
  else if (Math.abs(m) < 1) [m, e] = [m * 2, e - 1];
  return { m, e };
}

/**
 * Σ_j u_j·f_j up to a positive factor, the factor f_j = x_j·l_j^power (power ±1) taken by mantissa
 * and exponent and scaled by the largest one, so that no term overflows and none but the negligible
 * ones vanish, whatever the scales of x and l.
 */
function scaledSum(u: Mat3, x: Vec3, lengths: readonly number[], power: 1 | -1): Vec3 {
  const terms = [0, 1, 2].flatMap((j) => {
    if (x[j] === 0) return [];
    const a = binary(x[j]);
    const b = binary(lengths[j]);
    return [{ j, m: power === 1 ? a.m * b.m : a.m / b.m, e: power === 1 ? a.e + b.e : a.e - b.e }];
  });
  const top = Math.max(...terms.map((t) => t.e));
  const f = [0, 0, 0];
  for (const t of terms) f[t.j] = t.m * pow2(Math.max(t.e - top, -1074));
  return [0, 1, 2].map((i) => u[i][0] * f[0] + u[i][1] * f[1] + u[i][2] * f[2]) as unknown as Vec3;
}

/**
 * The Cartesian direction of `uvw` in `basis`, up to a positive factor: Σ_j ã_j·(u_j·s_j), the
 * columns scaled by powers of 2 (`scaledColumns`), so that it has the digits of A·uvw.
 */
const cartesianDirection = (basis: Mat3, uvw: Vec3): Vec3 => {
  const { columns, scales } = scaledColumns(basis);
  return scaledSum(columns, uvw, scales, 1);
};

/**
 * The Cartesian direction of the normal of the plane `hkl` in `basis`, up to a positive factor:
 * h·a* + k·b* + l·c* = Ã⁻ᵀ·(D⁻¹·hkl), A = Ã·D with the columns scaled by powers of 2, so that it has
 * the digits of A⁻ᵀ·hkl.
 */
const planeNormal = (basis: Mat3, hkl: Vec3): Vec3 => {
  const { columns, scales } = scaledColumns(basis);
  return scaledSum(transpose(inverse(columns)), hkl, scales, -1);
};

/** The angle in degrees between two lattice directions [uvw] (coordinates in the basis, columns a, b, c), 0° to 180°. Throws a RangeError for a zero vector. */
export function angleBetweenDirections(basis: Mat3, direction1: Vec3, direction2: Vec3): number {
  checkArgumentCount('angleBetweenDirections', arguments.length, 3);
  checkBasis(basis, 'angleBetweenDirections');
  return angleOf(
    cartesianDirection(basis, vector(direction1, 'direction1')),
    cartesianDirection(basis, vector(direction2, 'direction2')),
  );
}

/**
 * The angle in degrees between the normals of two planes (hkl), 0° to 180°: the angle between the
 * reciprocal vectors h·a* + k·b* + l·c*. For two faces this is 180° minus the interior dihedral
 * angle. Throws a RangeError for a zero vector.
 */
export function angleBetweenPlanes(basis: Mat3, plane1: Vec3, plane2: Vec3): number {
  checkArgumentCount('angleBetweenPlanes', arguments.length, 3);
  checkBasis(basis, 'angleBetweenPlanes');
  return angleOf(planeNormal(basis, vector(plane1, 'plane1')), planeNormal(basis, vector(plane2, 'plane2')));
}

/**
 * The unit normal of a plane (hkl) in a cell, a Cartesian vector: h·a* + k·b* + l·c* normalised, the
 * pole of the face. With `latticeBasis` of a point group whose family has fixed
 * cell angles, or `latticeFromParameters` for a real cell; Miller indices of hexagonal axes are three, without i.
 * Throws a RangeError for a basis that is not a regular 3 × 3 matrix and for a zero vector.
 */
export function faceNormal(basis: Mat3, hkl: Vec3): Vec3 {
  checkArgumentCount('faceNormal', arguments.length, 2);
  checkBasis(basis, 'faceNormal');
  const v = scaled(planeNormal(basis, vector(hkl, 'hkl')));
  const n = norm(v);
  return Object.freeze(v.map((x) => x / n + 0)) as unknown as Vec3;
}

/**
 * The operations that leave the metric of a cell unchanged: those W (`matrix`, the integer matrices
 * on the coordinates of a lattice direction, as `operations` gives them) with WᵀGW = G, G the metric
 * tensor of `basis`. It is the point symmetry of a distorted lattice among the operations of a group;
 * the list is taken as it is, not closed into a group. The result is the kept records of the caller
 * (`operations`, as they are, other fields included) and their indices in the list (`indices`,
 * ascending). The deviation is measured in the Cartesian frame: the largest entry of RᵀR − 1 for
 * R = B·W·B⁻¹, below `tolerance` (default `EPSILON`), so the result depends neither on the unit of
 * the edge lengths nor on the basis of the cell; where rounding could hide the answer it is decided
 * exactly for the numbers given. The tolerance is not transitive, so the kept operations need not
 * form a group: where two of them have a product that stands in the list and is dropped, the
 * tolerance lies between two distortions of the cell, and a RangeError names the three. Throws a
 * RangeError as well for a W that is not an integer matrix with det W = ±1.
 */
export function residualOperationsOf<T extends CellOperation>(
  operations: readonly T[],
  basis: Mat3,
  options?: ToleranceOptions,
): ResidualOperations<T> {
  checkOptions(options, TOLERANCE_KEYS, 'residualOperationsOf');
  checkBasis(basis, 'residualOperationsOf');
  const tolerance = toleranceOf(options, 'metric');
  if (!Array.isArray(operations)) throw new RangeError('residualOperationsOf: operations must be a list');
  // Array.from: a hole of a sparse list is undefined, and refused, not skipped.
  Array.from(operations).forEach((op, i) => {
    const m = (op as { readonly matrix?: unknown } | null)?.matrix;
    const ok =
      Array.isArray(m) &&
      m.length === 3 &&
      everyEntry(
        m,
        (r) => Array.isArray(r) && r.length === 3 && everyEntry(r, (x) => typeof x === 'number' && Number.isFinite(x)),
      );
    if (!ok) throw new RangeError(`residualOperationsOf: operation ${i} has no 3×3 matrix of finite numbers`);
    // W is an integer matrix; a Cartesian matrix (±√3/2) passed as `matrix` would give a wrong answer.
    if (!(m as number[][]).every((r) => r.every((x) => Math.abs(x - Math.round(x)) < INTEGER_EPSILON))) {
      throw new RangeError(
        `residualOperationsOf: the matrix of operation ${i} is not an integer matrix in the lattice basis (the field matrix of an operation, not cartesian): ${shown(m)}`,
      );
    }
  });
  const indices = keptIndices(operations, basis, tolerance, 'residualOperationsOf', true);
  // The result is frozen, not the operations in it, which are the caller's.
  return Object.freeze({
    operations: Object.freeze(indices.map((i) => operations[i])),
    indices: Object.freeze(indices),
  });
}

/**
 * An operation of the magnetic API passed to `residualOperationsOf`: its matrix and whether it is
 * combined with time reversal. The field is optional in the type, so that the operations of
 * `changeOfCoordinates` pass, whose type cannot say that they have it; an operation without it is
 * a RangeError.
 */
export interface MagneticCellOperation extends CellOperation {
  /** Whether the operation is combined with time reversal; required. */
  readonly timeReversal?: boolean;
}

/**
 * The operations of a list that keep the metric of a cell: W with WᵀGW = G, G the metric tensor
 * of `basis`. The operations are read by `matrix`, the integer matrix W on lattice coordinates, as
 * `operations` gives them; the list is taken as it is. The result is the kept records of the caller
 * (`operations`, as they are) and their indices in the list (`indices`, ascending). The deviation
 * is measured in the Cartesian frame, the largest entry of RᵀR − 1 for R = B·W·B⁻¹ (`tolerance`,
 * default `EPSILON`), so it does not depend on the basis of the cell; where rounding could hide the
 * answer it is decided exactly for the numbers given. Where two kept operations have a product
 * (time reversal included) that stands in the list and is dropped, the tolerance lies between two
 * distortions of the cell, and a RangeError names the three. Every operation must say whether it is
 * combined with time reversal (`timeReversal`), which is kept; one that does not (an operation of
 * the crystallographic API) is a RangeError, as is a W with det W ≠ ±1.
 */
export function residualMagneticOperationsOf<T extends MagneticCellOperation>(
  operations: readonly T[],
  basis: Mat3,
  options?: ToleranceOptions,
): ResidualOperations<T> {
  checkArgumentCount('residualOperationsOf', arguments.length, 3);
  if (Array.isArray(operations)) checkTimeReversal(operations as unknown as readonly MagneticOperation[]);
  return residualOperationsOf(operations, basis, options);
}

/**
 * Points of a plane group: their orbit, site symmetry and Wyckoff position (docs/conventions.md,
 * "Plane groups"). Points come from callers as floating-point coordinates in the
 * lattice basis; whether an operation fixes a point is decided within a tolerance, as for the
 * point groups (`siteSymmetryOf`). Internal.
 */

import { planeWyckoffRows } from './planeWyckoff.js';
import { deepFreeze } from '../freeze.js';
import { shown, everyEntry } from '../checks.js';
import { pow2, scaleOf } from '../linalg.js';
import { gcd } from '../integers.js';
import {
  compose,
  equalModLattice,
  formatOperation,
  parseOperation,
  reduceModLattice,
  toPlain,
  type ExactOperation,
  type PlainOperation,
} from './affine.js';
import { planeGroupEntry, planeGroupOperations } from './planeGroups.js';
import { dot2 } from './planeLattice.js';
import { REDUCED_SLACK, ROUNDING_EPSILON, toleranceOf, type ToleranceOptions } from '../tolerances.js';

/** The site symmetry of a point under a plane group. */
export interface PlaneSiteSymmetry {
  /**
   * Indices into the operations of the group (`planeGroupOperations`) of those that map the point
   * to itself modulo the lattice, ascending.
   */
  readonly operations: readonly number[];
  /**
   * The operations of the site symmetry, each with the lattice translation that makes it fix the
   * point (not only modulo the lattice).
   */
  readonly fixing: readonly PlainOperation[];
  /**
   * The point set onto the element of its site symmetry, in [0, 1), which removes the deviation
   * within the tolerance.
   */
  readonly point: readonly number[];
  /** The number of points in the conventional cell equivalent to it. */
  readonly multiplicity: number;
}

/** The Wyckoff position of a point. */
export interface PlaneWyckoffPosition {
  /** The Wyckoff letter, as ITA prints it. */
  readonly letter: string;
  /** The multiplicity, as ITA prints it. */
  readonly multiplicity: number;
  /** The oriented site-symmetry symbol, as ITA prints it. */
  readonly siteSymmetry: string;
}

function tolerance(options?: ToleranceOptions): number {
  // Modulo the lattice two coordinates differ by at most 1/2, so a tolerance of 1/2 or more says nothing.
  return toleranceOf(options, 'points');
}

/**
 * The largest coordinate of a point of the plane: beyond about 2⁵² a double has no fractional part,
 * so the position of a point in its cell is lost long before; 10⁶ cells keep about 10 decimals of it.
 */
export const MAX_COORDINATE = 1e6;

/** Checks a point of the plane: two finite coordinates of at most `MAX_COORDINATE` in magnitude. */
export function checkPlanePoint(point: readonly number[]): void {
  if (
    !Array.isArray(point) ||
    point.length !== 2 ||
    !everyEntry(point, (x) => typeof x === 'number' && Number.isFinite(x))
  ) {
    throw new RangeError(`A point of the plane has two finite coordinates, not ${shown(point)}`);
  }
  if (point.some((x) => Math.abs(x) > MAX_COORDINATE)) {
    throw new RangeError(
      `A point of the plane has coordinates of at most ${MAX_COORDINATE} in magnitude, not ${shown(point)}: reduce it modulo the integer translations first`,
    );
  }
}

/**
 * A coordinate modulo the lattice, in [0, 1): a number just below 0, whose difference from its
 * floor rounds to 1, gives 0; −0 gives 0. The one reduction of the coordinates of a point of the
 * plane (`mod1` of rational.ts is that of a rational).
 */
export const mod1 = (v: number): number => {
  const r = v - Math.floor(v);
  return r >= 1 ? 0 : r + 0;
};

function image(op: PlainOperation, p: readonly number[]): number[] {
  return op.matrix.map((row, i) => row[0] * p[0] + row[1] * p[1] + op.translation[i]);
}

/** True if the two points agree modulo the lattice within `tol` in each coordinate. */
function sameModLattice(p: readonly number[], q: readonly number[], tol: number): boolean {
  return p.every((v, i) => {
    const d = v - q[i];
    return Math.abs(d - Math.round(d)) < tol;
  });
}

/**
 * A plane group as a list of operations, one per coset of the integer translations (the centred
 * copies of a centred group included): the operations as plain numbers and the group table modulo
 * them (`table[a][b]` is the index of the operation that equals a∘b modulo them), so that closing a set of operations works on
 * indices. Computed once per plane group, or per call for a list of a caller (`listGroupData`).
 */
export interface GroupData {
  readonly ops: readonly PlainOperation[];
  readonly table: readonly (readonly number[])[];
}

const groupCache = new Map<string, GroupData>();
function groupData(key: string): GroupData {
  const k = planeGroupEntry(key).symbol;
  let data = groupCache.get(k);
  if (!data) {
    const exact = planeGroupOperations(k);
    const table = exact.map((a) =>
      exact.map((b) => {
        const product = compose(a, b);
        const i = exact.findIndex((op) => equalModLattice(op, product));
        if (i < 0) throw new Error(`The operations of ${k} are not closed modulo the lattice`);
        return i;
      }),
    );
    data = deepFreeze({ ops: exact.map(toPlain), table });
    groupCache.set(k, data);
  }
  return data;
}

const plainOperations = (key: string): readonly PlainOperation[] => groupData(key).ops;

/**
 * The group data of a list of operations of a caller (exact, in the lattice basis), checked to be a
 * group modulo the integer translations: one operation per coset of them, closed under products.
 * Throws a RangeError naming two operations equal modulo the integer translations, or a product
 * missing from the list. An empty list is the group 1.
 */
export function listGroupData(operations: readonly ExactOperation[]): GroupData {
  if (operations.length === 0) {
    const one = parseOperation('x,y');
    return { ops: [toPlain(one)], table: [[0]] };
  }
  operations.forEach((a, i) => {
    const j = operations.findIndex((b) => equalModLattice(a, b));
    if (j < i) {
      throw new RangeError(
        `The operations ${j} and ${i} (${formatOperation(a)}) are equal modulo the integer translations: give one operation per coset of the integer translations`,
      );
    }
  });
  const table = operations.map((a, i) =>
    operations.map((b, j) => {
      const product = compose(a, b);
      const k = operations.findIndex((op) => equalModLattice(op, product));
      if (k < 0) {
        throw new RangeError(
          `The operations are not a group: ${i === j ? `the square of operation ${i}` : `the product of operations ${i} and ${j}`}, ${formatOperation(reduceModLattice(product))}, is not among them modulo the integer translations (give all operations, not only generators)`,
        );
      }
      return k;
    }),
  );
  return { ops: operations.map(toPlain), table };
}

/**
 * The orbit of a point under a plane group: the images of the point set onto its Wyckoff position
 * (`planeSiteOfPosition`), each in [0, 1), in the order of the operations that first produce them,
 * with the operations that map the point there: one entry per coset of the site symmetry.
 */
export function planeOrbit(
  key: string,
  point: readonly number[],
  options?: ToleranceOptions,
): { point: number[]; operations: number[] }[] {
  // The point is first set onto its Wyckoff position, and the entries are the left cosets
  // g·H of its site symmetry H: merging images by a distance is not transitive and depends on a
  // threshold.
  return orbitIn(groupData(key), planeSiteOfPosition(key, point, options));
}

/**
 * The orbit of a point under a group (`GroupData`) given its site symmetry: one entry per left coset
 * g·H of the site symmetry H, in the order of the operations, with the image of the point set on
 * the site in [0, 1).
 */
export function orbitIn(
  data: GroupData,
  site: { readonly operations: readonly number[]; readonly point: readonly number[] },
): { point: number[]; operations: number[] }[] {
  const { ops, table } = data;
  const done = new Set<number>();
  const out: { point: number[]; operations: number[] }[] = [];
  ops.forEach((op, i) => {
    if (done.has(i)) return;
    const coset = [...new Set(site.operations.map((h) => table[i][h]))].sort((a, b) => a - b);
    for (const j of coset) done.add(j);
    out.push({ point: image(op, site.point).map(mod1), operations: coset });
  });
  return out;
}

/** The operations of `indices`, each shifted by the lattice translation that brings its image of `p` nearest to `p`. */
function fixingOperations(ops: readonly PlainOperation[], indices: readonly number[], p: readonly number[]) {
  return indices.map((i) => {
    const op = ops[i];
    const n = image(op, p).map((v, k) => Math.round(v - p[k]));
    return { matrix: op.matrix.map((r) => [...r]), translation: op.translation.map((t, k) => t - n[k]) };
  });
}

/** The site symmetry of a point under a plane group, by the distance to the element (`siteSymmetryIn`). */
export function planeSiteSymmetry(
  key: string,
  point: readonly number[],
  options?: ToleranceOptions,
): PlaneSiteSymmetry {
  return siteSymmetryIn(groupData(key), point, options);
}

/**
 * A common denominator of the coordinates of the symmetry elements of the plane, 2⁴·3³·5·7·11. A
 * translation is read with a denominator of at most 12, so it divides 2³·3²·5·7·11; an element
 * divides it by det(I − W) or by the factor of its mirror line: a twofold or fourfold rotation and
 * a mirror by 2, a threefold or sixfold rotation by 3 (det(I − W) = 1 for a sixfold rotation).
 */
const ELEMENT_DENOMINATOR = 166320;

/** The numerator of a coordinate of an element over `ELEMENT_DENOMINATOR`, an integer. */
const numerator = (v: number): number => Math.round(v * ELEMENT_DENOMINATOR);

/** The coordinate N/`ELEMENT_DENOMINATOR` in [0, 1), the nearest double of that fraction. */
const onFraction = (n: number): number =>
  (((n % ELEMENT_DENOMINATOR) + ELEMENT_DENOMINATOR) % ELEMENT_DENOMINATOR) / ELEMENT_DENOMINATOR;

/**
 * The nearest point to `p` on a line n·x = c + m (m integer, n a primitive integer normal, its first
 * nonzero component positive), per coordinate: along a line parallel to an axis the fixed coordinate
 * is the nearest double of its fraction and the other stays p's; along another line both move by
 * the same amount s, |s| = |n·p − c − m|/‖n‖₁, the distance. The one projection of a point onto a line
 * of the plane, for a key and for a list of operations.
 */
function ontoLine(p: readonly number[], n: readonly number[], c: number): { on: number[]; d: number } {
  const np = n[0] * p[0] + n[1] * p[1];
  const N = numerator(c) + Math.round(np - numerator(c) / ELEMENT_DENOMINATOR) * ELEMENT_DENOMINATOR;
  const s = (np - N / ELEMENT_DENOMINATOR) / (Math.abs(n[0]) + Math.abs(n[1]));
  const d = Math.abs(s);
  if (n[1] === 0) return { on: [onFraction(N), p[1]], d };
  if (n[0] === 0) return { on: [p[0], onFraction(N)], d };
  return { on: [p[0] - s * Math.sign(n[0]), p[1] - s * Math.sign(n[1])], d };
}

/** Bézout: [λ, u, v] with u·a + v·b = λ = gcd(|a|, |b|) > 0, for integers a, b not both 0. */
function bezout(a: number, b: number): [number, number, number] {
  let [r0, r1, u0, u1, v0, v1] = [a, b, 1, 0, 0, 1];
  while (r1 !== 0) {
    const q = Math.trunc(r0 / r1);
    [r0, r1, u0, u1, v0, v1] = [r1, r0 - q * r1, u1, u0 - q * u1, v1, v0 - q * v1];
  }
  return r0 < 0 ? [-r0, -u0, -v0] : [r0, u0, v0];
}

/** The primitive integer vector along `v`, its first nonzero component positive. */
function primitiveNormal(v: readonly number[]): number[] {
  const g = gcd(Math.abs(v[0]), Math.abs(v[1])) * (v[0] !== 0 ? Math.sign(v[0]) : Math.sign(v[1]));
  return [v[0] / g, v[1] / g];
}

/** True for W = 1 with an integer translation: an operation that fixes every point of the plane. */
const isLatticeTranslation = (op: PlainOperation): boolean =>
  op.matrix[0][0] === 1 &&
  op.matrix[0][1] === 0 &&
  op.matrix[1][0] === 0 &&
  op.matrix[1][1] === 1 &&
  op.translation.every((v) => Math.abs(v - Math.round(v)) < ROUNDING_EPSILON);

/**
 * `planeSiteSymmetry` under any group (`GroupData`): a plane group, or a list of a caller. The tolerance
 * measures the distance to the symmetry element, per coordinate modulo the lattice, as the Wyckoff
 * position of a key does: the site symmetry is that of the most special element (a rotation point or
 * a mirror line, the fixed set of an operation) within the tolerance of the point, of elements fixed
 * by equally many operations the nearest, and the point is set onto it.
 */
export function siteSymmetryIn(
  data: GroupData,
  point: readonly number[],
  options?: ToleranceOptions,
): PlaneSiteSymmetry {
  checkPlanePoint(point);
  const tol = tolerance(options);
  const ops = data.ops;
  const p = point.map(mod1);
  // Each candidate: the nearest translate of the fixed set of one operation, as a point and the
  // direction of a line (none for a rotation point), or the whole plane, the fixed set of the
  // identity.
  let best: { indices: number[]; distance: number; on: number[] } | undefined;
  const consider = (on: number[], line: number[] | 'plane' | undefined, distance: number): void => {
    if (!(distance < tol)) return;
    // The operations that fix the element pointwise: for the plane those with W = 1 and an integer
    // translation; for a rotation point those that fix it; for a line those that fix its point `on`
    // and its direction exactly, W·d = d in integers. An element enters by its own distance only: the
    // plane, or a line, is not fixed by an operation that merely moves the given point less than a
    // rounding error, whatever the tolerance.
    const fixesDirection = (op: PlainOperation, d: readonly number[]): boolean =>
      op.matrix[0][0] * d[0] + op.matrix[0][1] * d[1] === d[0] &&
      op.matrix[1][0] * d[0] + op.matrix[1][1] * d[1] === d[1];
    const indices =
      line === 'plane'
        ? ops.flatMap((op, i) => (isLatticeTranslation(op) ? [i] : []))
        : ops.flatMap((op, i) =>
            (!line || fixesDirection(op, line)) && sameModLattice(image(op, on), on, ROUNDING_EPSILON) ? [i] : [],
          );
    if (
      !best ||
      indices.length > best.indices.length ||
      (indices.length === best.indices.length && distance < best.distance)
    ) {
      best = { indices, distance, on };
    }
  };
  /** The distance per coordinate of two points modulo the lattice. */
  const apart = (x: readonly number[], y: readonly number[]): number =>
    Math.max(...x.map((v, k) => Math.abs(v - y[k] - Math.round(v - y[k]))));
  for (const op of ops) {
    const [[a, b], [c, d]] = op.matrix;
    // The translation modulo the lattice, so that the windows below find the nearest elements also for
    // a translation given with whole cells added.
    const w = op.translation.map(mod1);
    const det = a * d - b * c;
    if (a === 1 && b === 0 && c === 0 && d === 1) {
      // The identity fixes the plane; a translation, nothing.
      if (isLatticeTranslation(op)) consider([...p], 'plane', 0);
    } else if (det === 1) {
      // A rotation: the fixed points x = (I − W)⁻¹(w + t), t integer; the nearest to p is reached
      // from t near (I − W)p − w.
      const m = [
        [1 - a, -b],
        [-c, 1 - d],
      ];
      const dm = m[0][0] * m[1][1] - m[0][1] * m[1][0];
      const t0 = [0, 1].map((k) => Math.round(m[k][0] * p[0] + m[k][1] * p[1] - w[k]));
      for (let i = -1; i <= 1; i++)
        for (let j = -1; j <= 1; j++) {
          const rhs = [w[0] + t0[0] + i, w[1] + t0[1] + j];
          const x = [(m[1][1] * rhs[0] - m[0][1] * rhs[1]) / dm, (-m[1][0] * rhs[0] + m[0][0] * rhs[1]) / dm];
          // The rotation point as the nearest doubles of its fractions, in [0, 1), and its distance from
          // there, as the key measures it.
          const on = x.map((v) => onFraction(numerator(v)));
          consider(on, undefined, apart(p, on));
        }
    } else {
      // A reflection: the rows of I − W are multiples of the normal n of its line, r = g·n for a
      // nonzero row; (I − W)x = w + t has a solution exactly when the other row h·n agrees, then the
      // line is n·x = (w + t)ₖ/g. The translates t = 0, …, |g| − 1 give every line modulo the
      // lattice. A glide reflection has none.
      const rows = [
        [1 - a, -b],
        [-c, 1 - d],
      ];
      const k = rows[0][0] !== 0 || rows[0][1] !== 0 ? 0 : 1;
      const n = primitiveNormal(rows[k]);
      // The rows are g·n and h·n; with Bézout's u·g + v·h = λ = gcd(g, h), which is 1 or 2 for a
      // reflection, λ·n·x = u(wₖ + tₖ) + v(w₁₋ₖ + t₁₋ₖ), so the lines modulo
      // the lattice are among n·x = (u·wₖ + v·w₁₋ₖ + t)/λ, t = 0, …, λ − 1, kept when both rows agree.
      const g = rows[k][0] !== 0 ? rows[k][0] / n[0] : rows[k][1] / n[1];
      const other = rows[1 - k];
      const h = other[0] !== 0 ? other[0] / n[0] : other[1] !== 0 ? other[1] / n[1] : 0;
      const [lambda, u, v] = bezout(g, h);
      const fractional = (x: number): boolean => Math.abs(x - Math.round(x)) > ROUNDING_EPSILON;
      for (let t = 0; t < lambda; t++) {
        const line = (u * w[k] + v * w[1 - k] + t) / lambda;
        if (fractional(g * line - w[k]) || fractional(h * line - w[1 - k])) continue;
        const { on, d: distance } = ontoLine(p, n, line);
        consider(on, [-n[1], n[0]], distance);
      }
    }
  }
  // The identity is in every group, at distance 0.
  const { indices, on } = best!;
  const q = on.map(mod1);
  return {
    operations: indices,
    fixing: fixingOperations(ops, indices, q),
    point: q,
    multiplicity: ops.length / indices.length,
  };
}

/**
 * Per Wyckoff position of a plane group, in the order of `planeWyckoffRows`: the indices into the
 * operations of the group of those that fix its first coordinate doublet for every value of its
 * parameters, modulo the lattice (W·p(x, y) + w ≡ p(x, y), exactly), ascending.
 */
export function planeWyckoffSiteOperations(key: string): readonly (readonly number[])[] {
  const k = planeGroupEntry(key).symbol;
  let rows = siteOperationsCache.get(k);
  if (!rows) {
    const ops = planeGroupOperations(k);
    rows = deepFreeze(
      planeWyckoffRows(k).map(([, , , coordinates]) => {
        const position = parseOperation(coordinates[0]);
        return ops.flatMap((op, i) => (equalModLattice(compose(op, position), position) ? [i] : []));
      }),
    );
    siteOperationsCache.set(k, rows);
  }
  return rows;
}
const siteOperationsCache = new Map<string, readonly (readonly number[])[]>();

/** A coordinate expression of a Wyckoff position, parsed once. */
const expressionCache = new Map<string, PlainOperation>();
function parsed(expression: string): PlainOperation {
  let op = expressionCache.get(expression);
  if (!op) {
    op = toPlain(parseOperation(expression));
    expressionCache.set(expression, op);
  }
  return op;
}

/** The distance of a point to one Wyckoff position, and the nearest point of the position. */
export interface PositionDistance {
  /** The index of the position in ITA's order (`planeWyckoffRows`). */
  readonly row: number;
  /** The nearest point of the position's point set, in [0, 1). */
  readonly point: number[];
  /** The distance: per lattice coordinate without a basis, Euclidean with one. */
  readonly distance: number;
}

/** The free directions of a coordinate expression (the columns of W that are not zero, independent ones). */
function freeDirections(op: PlainOperation): number[][] {
  const cols = [0, 1].map((k) => [op.matrix[0][k], op.matrix[1][k]]).filter((v) => v[0] !== 0 || v[1] !== 0);
  if (cols.length === 2 && Math.abs(cols[0][0] * cols[1][1] - cols[0][1] * cols[1][0]) === 0) return [cols[0]];
  return cols;
}

type Mat2 = readonly (readonly number[])[];

/** A vector of lattice coordinates in Cartesian coordinates: B·r (B with the columns a, b). */
const cartesian = (b: Mat2, r: readonly number[]): number[] => [
  b[0][0] * r[0] + b[0][1] * r[1],
  b[1][0] * r[0] + b[1][1] * r[1],
];

/** The length of a vector of lattice coordinates: per coordinate (the larger component), or Euclidean in the basis B. */
function norm(r: readonly number[], b: Mat2 | undefined): number {
  if (!b) return Math.max(Math.abs(r[0]), Math.abs(r[1]));
  const x = cartesian(b, r);
  return Math.hypot(x[0], x[1]);
}

/** `v` divided by a power of 2 near its largest component, and that power: the digits of v, exactly scaled. */
function scaled2(v: readonly number[]): { x: number[]; s: number; e: number } {
  const s = scaleOf(Math.max(Math.abs(v[0]), Math.abs(v[1])));
  return { x: [v[0] / s, v[1] / s], s, e: Math.round(Math.log2(s)) };
}

/**
 * a·b/(b·b) for Cartesian vectors given scaled by powers of 2 (`scaled2`), 0 where it lies within
 * its rounding: a·b is formed with an error of up to 2ε·|a|·|b|, so a quotient below 4ε·|a|/|b| is
 * that of vectors orthogonal within rounding (a rectangular cell of very different edges, rotated,
 * its entries rounded).
 */
function projectionRatio(a: { x: number[]; e: number }, b: { x: number[]; e: number }): number {
  const q = dot2(a.x, b.x) / dot2(b.x, b.x);
  const rounding = (4 * Number.EPSILON * Math.hypot(a.x[0], a.x[1])) / Math.hypot(b.x[0], b.x[1]);
  return Math.abs(q) <= rounding ? 0 : q * pow2(a.e - b.e);
}

/**
 * The nearest point of the line ℝv (v a primitive integer vector) to r, both in lattice
 * coordinates, in the basis B: the multiple t of v and the Euclidean distance. With w such that
 * det[v w] = 1, r = t_v·v + s·w, both coordinates formed in lattice coordinates; the distance is
 * |s| times the height |det B|/|B·v| of the cell over B·v, and t = t_v + s·(B·w · B·v)/(B·v · B·v).
 * The long edge of a cell does not take the digits of the short one, as B·r − t·B·v would.
 */
function nearestOnLine(r: readonly number[], v: readonly number[], b: Mat2): { t: number; d: number } {
  const w = complement(v);
  const along = r[0] * w[1] - r[1] * w[0];
  const across = v[0] * r[1] - v[1] * r[0];
  const [y, z] = [scaled2(cartesian(b, v)), scaled2(cartesian(b, w))];
  const [p, q] = [scaled2([b[0][0], b[1][0]]), scaled2([b[0][1], b[1][1]])];
  const det = Math.abs(p.x[0] * q.x[1] - q.x[0] * p.x[1]);
  // |det B| / |B·v| = det·s_a·s_b/(|y|·s_y), the powers of 2 combined by their exponents.
  const height = (det / Math.hypot(y.x[0], y.x[1])) * pow2(p.e + q.e - y.e);
  const t = across === 0 ? along : along + across * projectionRatio(z, y);
  return { t, d: Math.abs(across) * height };
}

/** A reduced basis of a lattice: the integer columns u (lattice coordinates) and the Cartesian columns a, b they give. */
export interface ReducedBasis {
  readonly u: readonly (readonly number[])[];
  readonly a: readonly number[];
  readonly b: readonly number[];
}

/**
 * A reduced basis of the lattice of the basis B (columns a, b), by Lagrange and Gauss: |a′·b′| ≤
 * a′·a′/2 and a′·a′ ≤ b′·b′. Each step subtracts the nearest multiple of the shorter Cartesian
 * vector from the longer, as Euclid's algorithm does, so the number of steps grows with the
 * logarithm of the shear; the Cartesian vectors are reduced themselves, not through their metric,
 * which would lose the short ones to rounding. In a reduced basis both triangles of the cell are
 * non-obtuse, so the lattice vector nearest to a vector is a corner of the cell that holds it,
 * within ±1 of its rounded coordinates.
 */
export function reducedBasis(basis: Mat2, who: string, shownBasis: unknown = basis): ReducedBasis {
  let a = [basis[0][0], basis[1][0]];
  let b = [basis[0][1], basis[1][1]];
  let ua = [1, 0];
  let ub = [0, 1];
  for (let step = 0; step < 200; step++) {
    // The products of vectors scaled by powers of 2 (`scaled2`): the digits of the unscaled ones,
    // and none overflows or vanishes for edges at either end of the range.
    const common = Math.max(scaled2(a).s, scaled2(b).s);
    const [ac, bc] = [a.map((x) => x / common), b.map((x) => x / common)];
    if (dot2(ac, ac) > dot2(bc, bc)) [a, b, ua, ub] = [b, a, ub, ua];
    // μ = a·b/(a·a), 0 for a cell orthogonal within rounding (`projectionRatio`).
    const mu = projectionRatio(scaled2(b), scaled2(a));
    // Reduced up to rounding: a hexagonal cell has |a·b| = a·a/2 exactly, where rounding the ratio
    // either way would step back and forth between two reduced bases.
    if (Math.abs(mu) <= 0.5 * (1 + REDUCED_SLACK)) return { u: [ua, ub], a, b };
    const m = Math.round(mu);
    const next = [ub[0] - m * ua[0], ub[1] - m * ua[1]];
    if (!(Math.abs(mu) < 2 ** 53 && next.every(Number.isSafeInteger))) {
      throw new RangeError(
        `${who}: the basis ${shown(shownBasis)} is too oblique to be reduced in doubles: a step of the reduction needs a multiple of one edge beyond 2^53`,
      );
    }
    b = [b[0] - m * a[0], b[1] - m * a[1]];
    ub = next;
  }
  throw new Error(`reducedBasis: no reduced basis of ${shown(basis)} after 200 steps`);
}

/** An integer vector w with det[v w] = 1, for a primitive integer vector v (extended Euclid). */
function complement(v: readonly number[]): number[] {
  // x·v₀ + y·v₁ = 1, then w = (−y, x).
  let [r0, r1, x0, x1, y0, y1] = [v[0], v[1], 1, 0, 0, 1];
  while (r1 !== 0) {
    const q = Math.floor(r0 / r1);
    [r0, r1, x0, x1, y0, y1] = [r1, r0 - q * r1, x1, x0 - q * x1, y1, y0 - q * y1];
  }
  // r0 = ±1 for a primitive v.
  return [-y0 * r0, x0 * r0];
}

/**
 * The distance of a point (lattice basis) to every Wyckoff position of a plane group, in
 * ITA's order, with the nearest point of each: the point set of a position is the union of its
 * coordinate expressions with every centring and lattice translation, a point, a line or
 * the plane. Without a basis the distance is the larger of the two coordinate differences, with
 * one (the Cartesian columns a, b) Euclidean. A point position is sought within ±1 of the rounded
 * coordinates in a reduced basis; the lines along a primitive direction v are the family
 * c + k·w + ℝv (w with det[v w] = 1), and the nearest is k = round(s) for the w-coordinate s of the
 * point, in any basis.
 */
export function planeWyckoffDistances(
  key: string,
  given: readonly number[],
  basis?: Mat2,
  shownBasis: unknown = basis,
): PositionDistance[] {
  checkPlanePoint(given);
  // Reduced when a point position needs it, so that a group without one does not depend on it.
  let reducedOnce: ReducedBasis | undefined;
  const reduced = (): ReducedBasis => (reducedOnce ??= reducedBasis(basis!, 'wyckoffDistances', shownBasis));
  // Modulo the lattice first, so that large coordinates keep their digits.
  const point = given.map(mod1);
  const entry = planeGroupEntry(key);
  const centrings = [[0, 0], ...entry.centring.map((t) => parsed(t).translation)];
  return planeWyckoffRows(key).map(([, , , coordinates], row) => {
    let best = { point: [...point], distance: Infinity };
    // A line c + ℝv in the basis (Euclidean); without a basis lines go through ontoLine.
    const consider = (origin: readonly number[], v: readonly number[]) => {
      const r = [point[0] - origin[0], point[1] - origin[1]];
      const { t, d } = nearestOnLine(r, v, basis!);
      // The coordinate along the line modulo the lattice needs its digits below 1.
      if (!(Math.abs(t) < 2 ** 52)) {
        throw new RangeError(
          `wyckoffDistances: the nearest point of a line position lies ${Math.abs(t)} lattice translations along the line in the basis ${shown(shownBasis)}: its coordinates cannot be given in doubles`,
        );
      }
      if (d < best.distance) best = { point: [origin[0] + t * v[0], origin[1] + t * v[1]], distance: d };
    };
    for (const expression of coordinates) {
      const op = parsed(expression);
      const free = freeDirections(op);
      for (const shift of centrings) {
        const c = [op.translation[0] + shift[0], op.translation[1] + shift[1]];
        if (free.length === 2) {
          best = { point: [...point], distance: 0 };
          continue;
        }
        if (free.length === 1) {
          // The family of lines c + k·w + ℝv: every lattice translate lies on one of them.
          const g = gcd(free[0][0], free[0][1]);
          const v = [free[0][0] / g, free[0][1] / g];
          if (!basis) {
            // Per coordinate, the one projection onto a line (ontoLine), as for a list of operations.
            const n = primitiveNormal([v[1], -v[0]]);
            const { on, d } = ontoLine(point, n, n[0] * c[0] + n[1] * c[1]);
            if (d < best.distance) best = { point: on, distance: d };
            continue;
          }
          const w = complement(v);
          const q = [point[0] - c[0], point[1] - c[1]];
          const k0 = Math.round(v[0] * q[1] - v[1] * q[0]);
          for (let k = k0 - 1; k <= k0 + 1; k++) consider([c[0] + k * w[0], c[1] + k * w[1]], v);
          continue;
        }
        const base = [Math.round(point[0] - c[0]), Math.round(point[1] - c[1])];
        if (!basis) {
          for (let i = -1; i <= 1; i++)
            for (let j = -1; j <= 1; j++) {
              const origin = [c[0] + base[0] + i, c[1] + base[1] + j];
              const d = norm([point[0] - origin[0], point[1] - origin[1]], undefined);
              // The point as the nearest doubles of its fractions, in [0, 1), as for a list.
              if (d < best.distance) best = { point: origin.map((x) => onFraction(numerator(x))), distance: d };
            }
          continue;
        }
        // The point in the reduced basis: q = x·u_a + y·u_b in lattice coordinates, (x, y) = U⁻¹·q
        // exactly (det U = ±1); the translates within ±1 of (x, y).
        const { u, a, b } = reduced();
        const q = [point[0] - c[0] - base[0], point[1] - c[1] - base[1]];
        const R = cartesian(basis!, q);
        const detU = u[0][0] * u[1][1] - u[1][0] * u[0][1];
        const m0 = [
          Math.round((u[1][1] * q[0] - u[1][0] * q[1]) / detU),
          Math.round((u[0][0] * q[1] - u[0][1] * q[0]) / detU),
        ];
        for (let i = -1; i <= 1; i++)
          for (let j = -1; j <= 1; j++) {
            const m = [m0[0] + i, m0[1] + j];
            // Measured in the reduced Cartesian vectors, not through B·(q − U·m), which would cancel.
            const d = Math.hypot(R[0] - m[0] * a[0] - m[1] * b[0], R[1] - m[0] * a[1] - m[1] * b[1]);
            if (d < best.distance) {
              best = {
                point: [
                  c[0] + base[0] + u[0][0] * m[0] + u[1][0] * m[1],
                  c[1] + base[1] + u[0][1] * m[0] + u[1][1] * m[1],
                ],
                distance: d,
              };
            }
          }
      }
    }
    return { row, point: best.point.map(mod1), distance: best.distance };
  });
}

/**
 * The Wyckoff position a point lies on within the tolerance: the most special
 * position (the smallest multiplicity) whose point set lies within the tolerance of the point,
 * measured per coordinate modulo the lattice, the nearest among positions of equal multiplicity;
 * the general position always holds the point. Returns the row and the nearest point on it.
 */
export function planePosition(key: string, point: readonly number[], options?: ToleranceOptions): PositionDistance {
  const tol = tolerance(options);
  const rows = planeWyckoffRows(key);
  const within = planeWyckoffDistances(key, point).filter((d) => d.distance < tol);
  within.sort((a, b) => rows[a.row][0] - rows[b.row][0] || a.distance - b.distance);
  return within[0];
}

/**
 * The site symmetry of a point under a plane group, as one notion with its Wyckoff position:
 * the point is set onto the position it lies on within the tolerance (`planePosition`),
 * and the site symmetry is that of the point there.
 */
export function planeSiteOfPosition(
  key: string,
  point: readonly number[],
  options?: ToleranceOptions,
): PlaneSiteSymmetry {
  const { row, point: onPosition } = planePosition(key, point, options);
  const multiplicity = planeWyckoffRows(key)[row][0];
  // The site symmetry follows from the position, not from a second tolerance:
  // the point lies on it, so its |G|/multiplicity operations are those whose images of the point
  // lie nearest to it (all of them at rounding distance).
  const ops = plainOperations(key);
  const order = ops.length / multiplicity;
  const offset = (op: PlainOperation) =>
    Math.max(
      ...image(op, onPosition).map((v, k) => {
        const d = v - onPosition[k];
        return Math.abs(d - Math.round(d));
      }),
    );
  const indices = ops
    .map((op, i) => ({ i, d: offset(op) }))
    .sort((a, b) => a.d - b.d || a.i - b.i)
    .slice(0, order)
    .map((e) => e.i)
    .sort((a, b) => a - b);
  const { table } = groupData(key);
  if (!indices.every((a) => indices.every((b) => indices.includes(table[a][b])))) {
    throw new Error(`${key}: the operations nearest to fixing ${shown(onPosition)} on position ${row} form no group`);
  }
  return { operations: indices, fixing: fixingOperations(ops, indices, onPosition), point: onPosition, multiplicity };
}

/**
 * The Wyckoff position of a point under a plane group, as ITA prints it: the position it lies on
 * within the tolerance (`planePosition`).
 */
export function planeWyckoffPositionOf(
  key: string,
  point: readonly number[],
  options?: ToleranceOptions,
): PlaneWyckoffPosition {
  const { row } = planePosition(key, point, options);
  const [multiplicity, letter, siteSymmetry] = planeWyckoffRows(key)[row];
  return { letter, multiplicity, siteSymmetry };
}

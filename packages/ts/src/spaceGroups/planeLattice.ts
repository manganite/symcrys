/**
 * The lattices of the plane: the crystal families with their Bravais lattices and cell restrictions,
 * computed from the plane groups and the holohedries (equal to ITA 2016 Table 2.1.1.1, p. 143, block
 * "Two dimensions"), the Laue class of a plane point group
 * (ITA 2016 § 3.2.1.1, p. 720), and the cell functions for d = 2. Internal; the
 * entry point is `symcrys/plane`.
 */

import { keptIndices } from '../residual.js';
import { scaleOf } from '../linalg.js';
import { FLAT_CELL_RATIO, INTEGER_EPSILON, SINGULAR_RATIO } from '../tolerances.js';
import { checkFields, checkObject, representable, shown, everyEntry } from '../checks.js';
import { nullspace } from '../integers.js';
import type { PlaneSystem } from './planeGroupData.js';
import {
  PLANE_POINT_GROUP_KEYS,
  planePointGroupOperations,
  planePointGroupSettingCount,
  planePointGroupSystem,
  type PlanePointGroupKey,
} from './planePointGroups.js';

/**
 * A Bravais lattice of the plane, by its ITA symbol: family symbol and centring.
 *
 * @remarks Source: ITA (2016), Table 2.1.1.1, p. 143.
 */
export type PlaneBravaisLattice = 'mp' | 'op' | 'oc' | 'tp' | 'hp';

/** A parameter of a plane cell: the edge lengths a, b and the angle γ between them. */
export type PlaneCellParameter = 'a' | 'b' | 'gamma';

/** The angles of a plane cell fixed by its crystal system, in degrees. */
export interface PlaneFixedAngles {
  /** The angle γ between a and b, where the system fixes it. */
  readonly gamma?: number;
}

/**
 * The restrictions on the cell parameters of a crystal system of the plane.
 *
 * @remarks Source: ITA (2016), Table 2.1.1.1, p. 143.
 */
export interface CellRestrictions {
  /**
   * The parameters to be determined, e.g. `['a']` for square.
   *
   * @remarks Source: the column "Parameters to be determined" of ITA (2016), Table 2.1.1.1, p. 143.
   */
  readonly parameters: readonly PlaneCellParameter[];
  /** Pairs of parameters that are equal: `[['a', 'b']]` for square and hexagonal. */
  readonly equal: readonly (readonly PlaneCellParameter[])[];
  /** The angles fixed to a value, in degrees: gamma 90 for rectangular and square, 120 for hexagonal; none for oblique. */
  readonly angles: PlaneFixedAngles;
  /**
   * The angles conventionally taken non-acute (≥ 90°): `['gamma']` for oblique.
   *
   * @remarks Source: the footnote § of ITA (2016), Table 2.1.1.1, p. 143.
   */
  readonly nonAcute: readonly PlaneCellParameter[];
}

/**
 * Vocabulary: the symbol of the crystal family of each crystal system of the plane, the first letter
 * of a Bravais-lattice symbol (ITA 2016 Table 2.1.1.1, p. 143, column "Symbol").
 */
const PLANE_FAMILY_SYMBOLS: Readonly<Record<PlaneSystem, 'm' | 'o' | 't' | 'h'>> = Object.freeze({
  oblique: 'm',
  rectangular: 'o',
  square: 't',
  hexagonal: 'h',
});

/** The four crystal systems of the plane. */
export const PLANE_SYSTEMS = Object.freeze(Object.keys(PLANE_FAMILY_SYMBOLS) as PlaneSystem[]);

/**
 * The holohedry of a crystal system of the plane: of its point groups the Laue class of the highest
 * order, the point symmetry of its lattice (2, 2mm, 4mm, 6mm).
 */
export function planeHolohedry(system: PlaneSystem): PlanePointGroupKey {
  const own = PLANE_POINT_GROUP_KEYS.filter((k) => planePointGroupSystem(k) === system);
  const order = (k: PlanePointGroupKey) => planePointGroupOperations(k).length;
  return own.map(planeLaueClass).reduce((a, b) => (order(b) > order(a) ? b : a));
}

/**
 * The restrictions on the conventional cell of a crystal system of the plane, computed from its
 * holohedry: the metric tensors G = [[a², ab cos γ], [ab cos γ, b²]] that every operation W of the
 * holohedry keeps (WᵀGW = G) form a linear space; a = b where it has g₁₁ = g₂₂ throughout, γ is
 * fixed where cos γ = g₁₂/√(g₁₁g₂₂) is the same for every G of the space (g₁₂ = 0 throughout, or
 * a = b and g₁₂ a fixed multiple of g₁₁: 0 or −1/2), and the parameters to be determined are the
 * others. Convention data: an angle the holohedry leaves free is taken
 * non-acute (ITA 2016 Table 2.1.1.1, p. 143, footnote §).
 */
export function planeCellRestrictions(system: PlaneSystem): CellRestrictions {
  // The conditions on (g11, g12, g22), one row per entry of WᵀGW − G, solved exactly over the integers.
  const rows: number[][] = [];
  for (const op of planePointGroupOperations(planeHolohedry(system))) {
    const [[p, q], [r, s]] = op.matrix;
    // (WᵀGW)_ij = Σ W_ki G_kl W_lj, with G = [[g11, g12], [g12, g22]].
    const entry = (i: number, j: number): number[] => {
      const w = [
        [p, q],
        [r, s],
      ];
      const c = [0, 0, 0];
      for (let k = 0; k < 2; k++)
        for (let l = 0; l < 2; l++) {
          const f = w[k][i] * w[l][j];
          c[k === 0 && l === 0 ? 0 : k === 1 && l === 1 ? 2 : 1] += f;
        }
      c[i === 0 && j === 0 ? 0 : i === 1 && j === 1 ? 2 : 1] -= 1;
      return c;
    };
    rows.push(entry(0, 0), entry(0, 1), entry(1, 1));
  }
  // What is read below is a property of the space, not of its basis: g₁₁ = g₂₂ and g₁₂ = 0 throughout,
  // and g₁₂/g₁₁ of a space of dimension 1.
  const basis = nullspace(rows);
  const equalAB = basis.every((g) => g[0] === g[2]);
  // cos γ = g12/√(g11 g22) is the same for every G of the space when g12 = k·g11 with a = b, or g12 = 0.
  const fixedCos = basis.every((g) => g[1] === 0)
    ? 0
    : equalAB && basis.length === 1
      ? basis[0][1] / basis[0][0]
      : undefined;
  const gamma = fixedCos === undefined ? undefined : Math.round((Math.acos(fixedCos) * 180) / Math.PI);
  const parameters: PlaneCellParameter[] = [
    'a',
    ...(equalAB ? [] : ['b' as const]),
    ...(gamma === undefined ? ['gamma' as const] : []),
  ];
  return {
    parameters,
    equal: equalAB ? [['a', 'b']] : [],
    angles: gamma === undefined ? {} : { gamma },
    nonAcute: gamma === undefined ? ['gamma'] : [],
  };
}

/**
 * The Bravais lattice of a plane group: the family symbol of its system and its lattice letter
 * (`'oc'` for `cm`); the lattices of a system are those of its plane groups.
 */
export function planeBravaisLattice(system: PlaneSystem, groupSymbol: string): PlaneBravaisLattice {
  return `${PLANE_FAMILY_SYMBOLS[system]}${groupSymbol[0]}` as PlaneBravaisLattice;
}

const matrixKey = (m: readonly (readonly number[])[]): string => m.map((r) => r.join(',')).join(';');

/**
 * The Laue class of a plane point group: the point group with the twofold rotation added, which is
 * the symmetry centre of the plane ("its Laue class is obtained if a symmetry centre is added to its
 * point group", ITA 2016 § 3.2.1.1, p. 720). One of the six Laue classes 2, 2mm, 4, 4mm, 6, 6mm.
 */
export function planeLaueClass(key: PlanePointGroupKey): PlanePointGroupKey {
  const ops = planePointGroupOperations(key).map((op) => op.matrix);
  const wanted = new Set([...ops, ...ops.map((m) => m.map((r) => r.map((x) => -x + 0)))].map(matrixKey));
  for (const k of PLANE_POINT_GROUP_KEYS) {
    for (let s = 1; s <= planePointGroupSettingCount(k); s++) {
      const have = new Set(planePointGroupOperations(k, s).map((op) => matrixKey(op.matrix)));
      if (have.size === wanted.size && [...wanted].every((m) => have.has(m))) return k;
    }
  }
  throw new Error(`No Laue class for the plane point group ${key}`);
}

// --- cells ------------------------------------------------------------------------------------------

/** A 2 × 2 matrix, as two rows: a basis has the columns a and b. */
export type Mat2 = readonly [readonly [number, number], readonly [number, number]];

/** The parameters of a plane cell: the edge lengths a, b and the angle γ between them in degrees. */
export interface LatticeParameters {
  /** Edge length a. */
  readonly a: number;
  /** Edge length b. */
  readonly b: number;
  /** Angle γ between a and b, in degrees. */
  readonly gamma: number;
}

const DEG = Math.PI / 180;

/** cos of an angle in degrees, exact at the angles of the plane lattices (60°, 90°, 120°, …). */
function cosDeg(x: number): number {
  const exact: Record<number, number> = { 0: 1, 60: 0.5, 90: 0, 120: -0.5, 180: -1 };
  return x in exact ? exact[x] : Math.cos(x * DEG);
}

/**
 * The Cartesian basis of a plane cell as the columns of a 2 × 2 matrix: a along x, b at γ from a
 * towards +y, so the basis is right-handed. Throws a RangeError for an edge that is not a positive
 * finite number, for γ outside (0°, 180°), and for a cell that is flat within rounding (sin γ, the
 * ratio V/(ab), at most 10⁻⁶, as the cells of the point groups).
 */
export function planeLatticeFromParameters(p: LatticeParameters, who: string): Mat2 {
  checkObject(p, `${who} takes the parameters { a, b, gamma }`);
  checkFields(p, ['a', 'b', 'gamma'], `${who}: the record of the parameters`);
  for (const name of ['a', 'b'] as const) {
    const x = p[name];
    if (!(typeof x === 'number' && Number.isFinite(x) && x > 0)) {
      throw new RangeError(`${who}: edge ${name} must be a positive number, not ${shown(x)}`);
    }
  }
  const g = p.gamma;
  if (!(typeof g === 'number' && Number.isFinite(g) && g > 0 && g < 180)) {
    throw new RangeError(`${who}: gamma must be an angle in degrees between 0 and 180, not ${shown(g)}`);
  }
  const c = cosDeg(g);
  const s = Math.sqrt(1 - c * c);
  if (!(s > FLAT_CELL_RATIO))
    throw new RangeError(`${who}: gamma ${g}° gives no cell (a and b parallel within rounding)`);
  const basis: Mat2 = [
    [p.a + 0, p.b * c + 0],
    [0, p.b * s + 0],
  ];
  // The basis check of the cell functions: regular, its edges doubles.
  planeBasisColumns(basis, who);
  return basis;
}

/**
 * The columns a, b of a basis, checked: two rows of two finite numbers, and regular by the criterion
 * of the point groups (`isSingular`): the determinant above 10⁻⁹ of the product of the column
 * lengths, decided on the columns scaled by powers of 2, whatever the scale of the columns.
 */
export function planeBasisColumns(basis: unknown, who: string): [readonly number[], readonly number[]] {
  const ok =
    Array.isArray(basis) &&
    basis.length === 2 &&
    everyEntry(
      basis,
      (row) =>
        Array.isArray(row) && row.length === 2 && everyEntry(row, (x) => typeof x === 'number' && Number.isFinite(x)),
    );
  if (!ok) throw new RangeError(`${who}: the basis must be a 2 × 2 matrix of finite numbers, not ${shown(basis)}`);
  const b = basis as unknown as Mat2;
  const [u, v] = scaledPair([b[0][0], b[1][0]], [b[0][1], b[1][1]]);
  const bound = Math.hypot(u.x[0], u.x[1]) * Math.hypot(v.x[0], v.x[1]);
  const lengths = Number.isFinite(Math.hypot(b[0][0], b[1][0])) && Number.isFinite(Math.hypot(b[0][1], b[1][1]));
  const det = u.x[0] * v.x[1] - v.x[0] * u.x[1];
  // A comparison that is false for 0, so a zero column counts as singular.
  if (!(lengths && Math.abs(det) > SINGULAR_RATIO * bound)) {
    throw new RangeError(`${who}: singular basis ${shown(basis)}`);
  }
  return [
    [b[0][0], b[1][0]],
    [b[0][1], b[1][1]],
  ];
}

/** The dot product of two vectors of the plane (−0 written as 0). */
export const dot2 = (u: readonly number[], v: readonly number[]): number => u[0] * v[0] + u[1] * v[1] + 0;

/**
 * Two vectors divided by powers of 2 near their largest components, v = s·x: x has entries of at most
 * 2 and the digits of v, exactly scaled.
 */
function scaledPair(
  a: readonly number[],
  b: readonly number[],
): [{ x: number[]; s: number }, { x: number[]; s: number }] {
  return [a, b].map((v) => {
    const s = scaleOf(Math.max(Math.abs(v[0]), Math.abs(v[1])));
    return { x: [v[0] / s, v[1] / s], s };
  }) as [{ x: number[]; s: number }, { x: number[]; s: number }];
}

/** The parameters a, b, γ of a basis (columns a, b), independent of its orientation and handedness. */
export function planeLatticeParameters(basis: unknown, who: string): LatticeParameters {
  const [a, b] = planeBasisColumns(basis, who);
  // The angle from the vectors scaled by powers of 2, so that neither product overflows or vanishes.
  const [u, v] = scaledPair(a, b).map((p) => p.x);
  const cross = u[0] * v[1] - u[1] * v[0];
  return {
    a: Math.hypot(a[0], a[1]),
    b: Math.hypot(b[0], b[1]),
    gamma: Math.atan2(Math.abs(cross), dot2(u, v)) / DEG + 0,
  };
}

/** The metric tensor G = AᵀA of a basis A (columns a, b). */
export function planeMetricTensor(basis: unknown, who: string): Mat2 {
  const [a, b] = planeBasisColumns(basis, who);
  // AᵀA as it stands where no product of two entries overflows or loses digits below the normal
  // doubles: the digits of the unscaled formula, the metric of an integer cell exactly.
  // A product below 2⁻¹⁰²² has lost at most 2⁻¹⁰²²: harmless in an entry of at least 2⁻⁹⁶⁰.
  const entry = (u: readonly number[], v: readonly number[]): number | undefined => {
    const terms = [u[0] * v[0], u[1] * v[1]];
    const lost = [0, 1].some((k) => u[k] !== 0 && v[k] !== 0 && Math.abs(terms[k]) < 2 ** -1022);
    const sum = terms[0] + terms[1];
    return terms.every(Number.isFinite) && Number.isFinite(sum) && !(lost && Math.abs(sum) < 2 ** -960)
      ? sum + 0
      : undefined;
  };
  const [gaa, gab, gbb] = [entry(a, a), entry(a, b), entry(b, b)];
  if (gaa !== undefined && gab !== undefined && gbb !== undefined && gaa > 0 && gbb > 0) {
    return [
      [gaa, gab],
      [gab, gbb],
    ];
  }
  // Otherwise g_ij = s_i·s_j·(x_i · x_j) for the columns scaled by powers of 2, a_i = s_i·x_i, so
  // that no product overflows or vanishes where g_ij does not.
  const [u, v] = scaledPair(a, b);
  const times = (d: number, s: number, t: number) => (s >= t ? d * s * t : d * t * s) + 0;
  const ab = times(dot2(u.x, v.x), u.s, v.s);
  const g: Mat2 = [
    [times(dot2(u.x, u.x), u.s, u.s), ab],
    [ab, times(dot2(v.x, v.x), v.s, v.s)],
  ];
  representable(g, who);
  if (!(g[0][0] > 0 && g[1][1] > 0)) {
    throw new RangeError(
      `${who}: the result cannot be represented: the square of an edge length lies below the smallest double`,
    );
  }
  return g;
}

/**
 * The operations of a list whose integer matrix W keeps the metric of a cell, WᵀGW = G, measured as
 * the largest entry of RᵀR − 1 for R = B·W·B⁻¹ within `tolerance` (`keepsMetric`); the list is taken
 * as it is, and the result is the indices of the kept operations, ascending (the plane form of
 * `residualOperationsOf` of cell.ts). With `closed`, a kept set that is not closed under products is
 * a RangeError (`keptIndices`). Throws a RangeError for a list that is not one, an operation
 * without a 2 × 2 matrix of integers (`matrix`, not a Cartesian matrix) or with det W ≠ ±1, and a
 * basis as `planeBasisColumns`.
 */
export function planeResidualOperations<T extends { readonly matrix: readonly (readonly number[])[] }>(
  operations: readonly T[],
  basis: unknown,
  tolerance: number,
  who: string,
  closed: boolean,
): number[] {
  const columns = planeBasisColumns(basis, who);
  if (!Array.isArray(operations)) throw new RangeError(`${who}: operations must be a list`);
  // Array.from: a hole of a sparse list is undefined, and refused, not skipped.
  Array.from(operations).forEach((op, i) => {
    const m = (op as { readonly matrix?: unknown } | null)?.matrix;
    const ok =
      Array.isArray(m) &&
      m.length === 2 &&
      everyEntry(
        m,
        (r) => Array.isArray(r) && r.length === 2 && everyEntry(r, (x) => typeof x === 'number' && Number.isFinite(x)),
      );
    if (!ok) throw new RangeError(`${who}: operation ${i} has no 2 × 2 matrix of finite numbers`);
    // W is an integer matrix in the lattice basis; anything else would give a wrong answer.
    if (!(m as number[][]).every((r) => r.every((x) => Math.abs(x - Math.round(x)) < INTEGER_EPSILON))) {
      throw new RangeError(
        `${who}: the matrix of operation ${i} is not an integer matrix in the lattice basis: ${shown(m)}`,
      );
    }
    // The other fields are the caller's and kept, but the plane has no time reversal: an operation
    // that carries it is no operation of the plane.
    const t = (op as { readonly timeReversal?: unknown }).timeReversal;
    if (t !== undefined && t !== false) {
      throw new RangeError(
        `${who}: operation ${i} has timeReversal ${shown(t)}; the plane has no time reversal (leave timeReversal out or set it false)`,
      );
    }
  });
  const b = [
    [columns[0][0], columns[1][0]],
    [columns[0][1], columns[1][1]],
  ];
  // The plane has no time reversal (refused above unless false), so the list is read as it is.
  return keptIndices(operations, b, tolerance, who, closed);
}

/** The reciprocal basis A⁻ᵀ of a basis A (columns a, b) as the columns a*, b*, with a_i · a*_j = δ_ij. */
export function planeReciprocalBasis(basis: unknown, who: string): Mat2 {
  const [a, b] = planeBasisColumns(basis, who);
  // A = Ã·D with the columns scaled by powers of 2: A⁻ᵀ = Ã⁻ᵀ·D⁻¹, with the digits of A⁻ᵀ, and the
  // determinant neither overflows nor vanishes.
  const [{ x: u, s: la }, { x: v, s: lb }] = scaledPair(a, b);
  const det = u[0] * v[1] - u[1] * v[0];
  // Ã = [[u0, v0], [u1, v1]]; Ã⁻ᵀ = [[v1, -u1], [-v0, u0]] / det; column j divided by the scale of edge j.
  return representable(
    [
      [v[1] / det / la + 0, -u[1] / det / lb + 0],
      [-v[0] / det / la + 0, u[0] / det / lb + 0],
    ] as Mat2,
    who,
  );
}

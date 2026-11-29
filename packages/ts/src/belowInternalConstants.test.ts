/**
 * Tolerances below the internal constants (GUIDE.md, "Correctness and tests"): where a key and a
 * list of its operations answer the same question, they are compared on both sides of the
 * tolerance, at tolerances from 3·10⁻¹⁵ to 3·10⁻⁴, below and above the internal constants
 * (`ROUNDING_EPSILON`, `SNAP_EPSILON`, `INTEGER_EPSILON`, `EXACT_FRACTION_EPSILON`, `IDEAL_RESIDUAL`,
 * 10⁻⁹; `EXACT_PRODUCT_EPSILON`, 10⁻⁶): the point or direction, the indices of the operations, the
 * multiplicity and the orbit. The other functions that take a tolerance give for an exact list at
 * tolerances below these constants the answer of their key, or of the default tolerance.
 *
 * The expected values come from print and from the geometry of the offset:
 * - the plane groups: every special Wyckoff position of ITA (6th ed., 2016) Chapter 2.2,
 *   pp. 176–192 (references/itc/vol-a-2016-plane-groups.md), every printed point at general
 *   parameter values, moved by δ·(1, φ), φ = (√5 − 1)/2, so that its distance to the element (per
 *   coordinate, "Points" in docs/conventions.md) lies between 0.07·δ and δ (0.07 for a line along
 *   [2, 1]); on the element the point is fixed by the operations of its site symmetry;
 * - the point groups: the elements of the general positions of ITA (6th ed.) Table 3.2.3.2,
 *   pp. 745–769 (references/itc/vol-a-table-3.2.3.2-general-positions.md), each a rotation axis or
 *   a mirror plane of a printed W, a direction on it moved by δ off it; its site symmetry is the
 *   printed W that fix the direction, by exact integer arithmetic.
 * At a tolerance of 30·δ the point (direction) lies on the element, with the printed multiplicity;
 * at δ/30 it is a general point (direction) of the group.
 */

import { describe, expect, it } from 'vitest';
import * as classes from './index.js';
import * as magnetic from './magnetic.js';
import * as plane from './plane.js';
import { expectHeader, readReference, sameAxes, tableRows, RHOMBOHEDRAL_IN_HEXAGONAL } from './testUtils/references.js';
import { applyToPoint, parseOperation } from './spaceGroups/affine.js';
import { rational, toNumber } from './spaceGroups/rational.js';

const DELTAS = [1e-13, 1e-12, 1e-11, 1e-10, 1e-9, 1e-8, 1e-7, 1e-6, 1e-5];
const PHI = (Math.sqrt(5) - 1) / 2;

// --- the plane groups ------------------------------------------------------------------------------

/** General parameter values x = 13/97, y = 29/101, so that no point falls on a more special position by chance. */
const PARAMETERS = [rational(13, 97), rational(29, 101)];

interface PlaneRow {
  multiplicity: number;
  letter: string;
  points: number[][];
}

/** Per plane group: the general multiplicity and the special positions with their printed points (without the centring). */
const PLANE_GROUPS = readReference('itc/vol-a-2016-plane-groups.md')
  .split('\n## ')
  .slice(1)
  .map((section) => {
    const symbol = /^\d+ — (\S+),/.exec(section)?.[1] ?? '';
    const rows: PlaneRow[] = section
      .split('\n')
      .filter((l) => /^\| \d/.test(l))
      .map((l) => {
        const [m, letter, , coordinates] = l
          .split('|')
          .slice(1, -1)
          .map((x) => x.trim());
        const points = coordinates.split('; ').map((c) =>
          applyToPoint(parseOperation(c), PARAMETERS).map((v) => {
            const x = toNumber(v);
            return x - Math.floor(x);
          }),
        );
        return { multiplicity: Number(m), letter, points };
      });
    return { symbol, general: rows[0].multiplicity, special: rows.slice(1) };
  })
  .filter((g) => g.special.length > 0);

const mod1 = (x: number) => x - Math.floor(x);
/** The distance per coordinate of two points modulo the lattice. */
const apart = (p: readonly number[], q: readonly number[]) =>
  Math.max(...p.map((v, i) => Math.abs(v - q[i] - Math.round(v - q[i]))));

/** The image W·x + w of a point. */
const image = (
  op: { readonly matrix: readonly (readonly number[])[]; readonly translation: readonly number[] },
  x: readonly number[],
) => op.matrix.map((r, i) => r[0] * x[0] + r[1] * x[1] + op.translation[i]);

/** The key and the list of its operations for a point at a tolerance, compared, and the multiplicity. */
function planeBoth(symbol: string, point: number[], tolerance: number) {
  const ops = plane.operations(symbol as plane.PlaneGroupKey);
  const key = plane.siteSymmetry(symbol as plane.PlaneGroupKey, { point }, { tolerance });
  const list = plane.siteSymmetryOf(ops, { point }, { tolerance });
  expect(list, `siteSymmetryOf against siteSymmetry`).toEqual(key);
  const orbitKey = plane.orbit(symbol as plane.PlaneGroupKey, { point }, { tolerance });
  expect(plane.orbitOf(ops, { point }, { tolerance }), 'orbitOf against orbit').toEqual(orbitKey);
  expect(orbitKey).toHaveLength(key.multiplicity);
  return key;
}

describe('plane groups: a point near a Wyckoff position, by key and by list, on both sides of the tolerance', () => {
  for (const { symbol, general, special } of PLANE_GROUPS) {
    it(`${symbol}: every point of every special position, δ from 10⁻¹³ to 10⁻⁵`, () => {
      for (const row of special) {
        for (const [point, delta] of row.points.flatMap((p) => DELTAS.map((d) => [p, d] as const))) {
          const q = [mod1(point[0] + delta), mod1(point[1] + delta * PHI)];
          const on = planeBoth(symbol, q, 30 * delta);
          expect(on.multiplicity, `${row.multiplicity}${row.letter} at δ = ${delta}, tolerance 30δ`).toBe(
            row.multiplicity,
          );
          // Set onto the element: fixed by the operations of its site symmetry, and moved by no more
          // than q lies from the printed point (the offset as a double).
          const ops = plane.operations(symbol as plane.PlaneGroupKey);
          for (const i of on.operations) expect(apart(image(ops[i], on.point), on.point), 'fixed').toBeLessThan(1e-15);
          expect(apart(on.point, q)).toBeLessThanOrEqual(apart(q, point));
          const off = planeBoth(symbol, q, delta / 30);
          expect(off.multiplicity, `${row.multiplicity}${row.letter} at δ = ${delta}, tolerance δ/30`).toBe(general);
          expect(apart(off.point, q), 'left where it is').toBe(0);
        }
      }
    });
  }

  // A point 2·10⁻¹⁰ from an element, at tolerances on both sides of that distance.
  it('pm, p2, p2mm, p4mm, p6mm: a point 2·10⁻¹⁰ from an element, at tolerances 10⁻¹¹ to 10⁻⁵ (#310)', () => {
    const cases: [string, number[], number, number][] = [
      // group, point, multiplicity on the element, general multiplicity
      ['pm', [2e-10, 0.2], 1, 2],
      ['p2', [2e-10, 0], 1, 2],
      ['p2mm', [2e-10, 0.3], 2, 4],
      ['p4mm', [2e-10, 0.3], 4, 8],
      ['p6mm', [2e-10, 2e-10], 1, 6],
    ];
    for (const [symbol, point, onElement, offElement] of cases) {
      for (const tolerance of [1e-11, 1e-10]) {
        expect(planeBoth(symbol, point, tolerance).multiplicity, `${symbol} at ${tolerance}`).toBe(offElement);
      }
      for (const tolerance of [1e-9, 1e-5]) {
        const key = planeBoth(symbol, point, tolerance);
        expect(key.multiplicity, `${symbol} at ${tolerance}`).toBe(onElement);
      }
    }
  });
});

describe('plane groups: a list given otherwise answers as the key', () => {
  it('at the tolerance equal to the distance, the point is not on the element (p4, (1 − 10⁻⁹, 10⁻⁹) at 10⁻⁹)', () => {
    for (const point of [
      [1 - 1e-9, 1e-9],
      [-1e-9, 1e-9],
    ]) {
      const key = plane.siteSymmetry('p4', { point }, { tolerance: 1e-9 });
      expect(key.multiplicity).toBe(4);
      expect(plane.siteSymmetryOf(plane.operations('p4'), { point }, { tolerance: 1e-9 })).toEqual(key);
    }
  });

  it('with whole cells added to the translations and in reverse order: the same multiplicity and point', () => {
    for (const { symbol, special } of PLANE_GROUPS) {
      const ops = plane.operations(symbol as plane.PlaneGroupKey);
      const shifted = ops
        .map((op, i) => ({ matrix: op.matrix, translation: op.translation.map((t, k) => t + (i % 3) - k * 7) }))
        .reverse();
      for (const row of special) {
        for (const [point, delta] of row.points.flatMap((p) => [1e-11, 1e-7].map((d) => [p, d] as const))) {
          const q = [mod1(point[0] - delta), mod1(point[1] + delta * PHI)];
          for (const tolerance of [30 * delta, delta / 30]) {
            const key = plane.siteSymmetry(symbol as plane.PlaneGroupKey, { point: q }, { tolerance });
            const list = plane.siteSymmetryOf(shifted, { point: q }, { tolerance });
            expect(list.multiplicity, `${symbol} ${row.letter} at ${tolerance}`).toBe(key.multiplicity);
            expect(list.point).toEqual(key.point);
          }
        }
      }
    }
  });

  for (const k of [30, 100]) {
    it(`in the basis P = [[1, ${k}], [${k}, ${k * k + 1}]]: the multiplicity of the key at the point in the old basis`, () => {
      // det P = 1: the same group in another basis of its lattice, W′ = P⁻¹WP; a point x′ = P⁻¹x. The
      // tolerance is per coordinate of the basis of the list, where a line of normal n lies |n·x − c|/‖n‖₁
      // away, ‖n‖₁ up to about k²: 10⁻⁹ keeps every element of the old basis farther than 0.1 off.
      const linearPart = [
        [1, k],
        [k, k * k + 1],
      ] as unknown as plane.Mat2;
      for (const symbol of ['p4mm', 'p6mm', 'c2mm']) {
        const ops = plane.operations(symbol as plane.PlaneGroupKey);
        for (const point of [
          [0.25, 0.25],
          [0.1, 0.1],
          [0.3, 0],
        ]) {
          const change = plane.changeOfCoordinates({ linearPart }, { operations: ops, points: [point] });
          const key = plane.siteSymmetry(symbol as plane.PlaneGroupKey, { point }, { tolerance: 1e-9 });
          const list = plane.siteSymmetryOf(
            change.operations!,
            { point: change.points![0] as number[] },
            { tolerance: 1e-9 },
          );
          expect(list.multiplicity, `${symbol} at [${point}]`).toBe(key.multiplicity);
        }
      }
    });
  }
});

// --- the point groups ------------------------------------------------------------------------------

type V = number[];
type M = number[][];
const mulMV = (m: M, v: V): V => m.map((r) => r[0] * v[0] + r[1] * v[1] + r[2] * v[2]);
const crossV = (a: V, b: V): V => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dotV = (a: V, b: V) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = (v: V): V => v.map((x) => x / Math.hypot(...v));
const det3 = (m: M) => dotV(m[0], crossV(m[1], m[2]));
const isZero = (v: V) => v.every((x) => x === 0);

/** A coordinate triplet `x̃,ỹ,z̃` as the integer matrix W. */
function latticeMatrix(triplet: string): M {
  return triplet.split(',').map((expr) => {
    const row = [0, 0, 0];
    for (const t of expr.match(/[+-]?[xyz]/g) ?? []) row['xyz'.indexOf(t.slice(-1))] += t.startsWith('-') ? -1 : 1;
    return row;
  });
}

const ORTHONORMAL: M = [
  [1, 0, 0],
  [0, 1, 0],
  [0, 0, 1],
];
/** Columns a, b, c: a = x, b at 120° from a in the xy plane, c = z ("Cartesian frame"). */
const HEXAGONAL: M = [
  [1, -1 / 2, 0],
  [0, Math.sqrt(3) / 2, 0],
  [0, 0, 1],
];
const mulMM = (a: M, b: M): M => a.map((r) => [0, 1, 2].map((j) => r[0] * b[0][j] + r[1] * b[1][j] + r[2] * b[2][j]));

const headlineRows = tableRows(readReference('itc/vol-a-table-3.2.3.2-headlines.md'));
expectHeader(headlineRows, ['System', 'Short', 'Full', 'Schoenflies', 'Axes', 'Page']);
const positionRows = tableRows(readReference('itc/vol-a-table-3.2.3.2-general-positions.md'));
expectHeader(positionRows, ['Short', 'Axes', 'Page', 'Multiplicity', 'General position']);

/** Each printed entry: its setting in symcrys, the basis of its axes and its operations W. */
const POINT_GROUPS = positionRows.slice(1).map((r) => {
  const system = headlineRows.find((h) => h[1] === r[0] && h[4] === r[1])![0].toLowerCase();
  const basis =
    r[1] === 'rhombohedral axes'
      ? mulMM(HEXAGONAL, RHOMBOHEDRAL_IN_HEXAGONAL)
      : system === 'trigonal' || system === 'hexagonal'
        ? HEXAGONAL
        : ORTHONORMAL;
  const axis = /^unique axis (b|c)$/.exec(r[1])?.[1];
  const matches = classes.POINT_GROUP_KEYS.flatMap((key) =>
    classes
      .settings(key)
      .filter((s) => s.symbol === r[0] && (axis === undefined || s.uniqueAxis === axis) && sameAxes(r[1], s))
      .map((s) => ({ key, setting: s.index })),
  );
  if (matches.length !== 1) throw new Error(`No one setting for ${r[0]} ${r[1]}`);
  return {
    label: `${r[0]}${r[1] ? ` (${r[1]})` : ''}`,
    ...matches[0],
    basis,
    ws: r[4].split(/\s+/).map(latticeMatrix),
  };
});

/**
 * The elements of a group of integer matrices W: for each W ≠ 1 with a fixed direction, a lattice
 * direction u on its fixed space (the axis of a rotation; a general direction of the plane of a
 * reflection) and the vector of the offset off it, in the lattice basis.
 */
function elements(ws: M[]): { u: V; off: (basis: M) => V }[] {
  const found: { u: V; off: (basis: M) => V }[] = [];
  for (const w of ws) {
    const a = w.map((r, i) => r.map((x, j) => x - (i === j ? 1 : 0)));
    const rows = a.filter((r) => !isZero(r));
    if (rows.length === 0) continue;
    const pairs = [crossV(a[0], a[1]), crossV(a[0], a[2]), crossV(a[1], a[2])].filter((v) => !isZero(v));
    if (pairs.length > 0) {
      // Rank 2: the fixed space is a line (a rotation axis); none if det W = −1 (a rotoinversion).
      if (det3(w) < 0) continue;
      const u = pairs[0];
      found.push({
        u,
        off: (basis) => {
          const c = unit(mulMV(basis, u));
          // A direction off the axis away from every mirror that contains it: off the c axis at 15°
          // from a, between the mirrors of the hexagonal family.
          const g = [0.9659, 0.2588, 0.6];
          return unit(g.map((x, i) => x - dotV(g, c) * c[i]));
        },
      });
    } else {
      // Rank 1: a mirror plane r·u = 0; a general direction in it, the offset along its normal.
      const r = rows[0];
      const inPlane = [crossV(r, [1, 0, 0]), crossV(r, [0, 1, 0]), crossV(r, [0, 0, 1])].filter((v) => !isZero(v));
      const k1 = inPlane[0];
      const k2 = inPlane.find((v) => !isZero(crossV(v, k1)))!;
      const u = k1.map((x, i) => 13 * x + 29 * k2[i]);
      found.push({ u, off: (basis) => unit(crossV(mulMV(basis, k1), mulMV(basis, k2))) });
    }
  }
  return found;
}

describe('point groups: a direction near an element, by key and by list, on both sides of the tolerance', () => {
  for (const { label, key, setting, basis, ws } of POINT_GROUPS.filter((g) => elements(g.ws).length > 0)) {
    it(`${label}: every rotation axis and mirror plane, δ from 10⁻¹³ to 10⁻⁵, both entry points`, () => {
      for (const { u, off } of elements(ws)) {
        const stabiliser = ws.filter((w) => mulMV(w, u).every((x, i) => x === u[i])).length;
        const c = unit(mulMV(basis, u));
        const w = off(basis);
        for (const delta of DELTAS) {
          const v = c.map((x, i) => x + delta * w[i]) as [number, number, number];
          for (const [tolerance, multiplicity] of [
            [30 * delta, ws.length / stabiliser],
            [delta / 30, ws.length],
          ]) {
            for (const api of [classes, magnetic] as const) {
              const k = api.siteSymmetry(key, { cartesian: v }, { setting, tolerance });
              const ops = api.operations(key, { setting });
              const l = api.siteSymmetryOf(ops, v, { tolerance });
              const what = `[${u}] at δ = ${delta}, tolerance ${tolerance}`;
              expect(k.multiplicity, what).toBe(multiplicity);
              expect(l.multiplicity, what).toBe(multiplicity);
              expect(l.operations, what).toEqual(k.operations);
              l.direction.forEach((x, i) => expect(Math.abs(x - k.direction[i]), what).toBeLessThan(1e-15));
              expect(api.orbitOf(ops, v, { tolerance }), what).toHaveLength(multiplicity);
              if (api === classes) {
                expect(classes.wyckoffPosition(key, { cartesian: v }, { setting, tolerance }).multiplicity, what).toBe(
                  multiplicity,
                );
              }
            }
          }
        }
      }
    });
  }
});

// --- the other functions that take a tolerance ----------------------------------------------------

const SMALL = [1e-14, 1e-12, 1e-10];

describe('the other functions that take a tolerance answer an exact list below the internal constants', () => {
  it('pointGroupOf, isCentrosymmetricOf, isEnantiomorphicOf, allowedPropertiesOf, tensorFormOf and describeOperationsOf of every crystal class', () => {
    for (const key of classes.POINT_GROUP_KEYS) {
      const ops = classes.operations(key);
      const group = classes.pointGroup(key);
      for (const tolerance of SMALL) {
        expect(classes.pointGroupOf(ops, { tolerance }), `${key} at ${tolerance}`).toEqual({ key, setting: 1 });
        expect(classes.isCentrosymmetricOf(ops, { tolerance })).toBe(group.centrosymmetric);
        expect(classes.isEnantiomorphicOf(ops, { tolerance })).toBe(group.enantiomorphic);
        expect(classes.allowedPropertiesOf(ops, { tolerance })).toEqual(classes.allowedProperties(key));
        expect(classes.tensorFormOf(ops, 'piezoelectric', { tolerance }).parameters).toEqual(
          classes.tensorForm(key, 'piezoelectric').parameters,
        );
        expect(classes.describeOperationsOf(ops, { tolerance })).toEqual(classes.describeOperationsOf(ops));
      }
    }
  });

  it('pointGroupOf and allowedPropertiesOf of every magnetic point group', () => {
    for (const key of magnetic.POINT_GROUP_KEYS) {
      const ops = magnetic.operations(key);
      for (const tolerance of SMALL) {
        expect(magnetic.pointGroupOf(ops, { tolerance }), `${key} at ${tolerance}`).toEqual({ key, setting: 1 });
        expect(magnetic.allowedPropertiesOf(ops, { tolerance })).toEqual(magnetic.allowedProperties(key));
      }
    }
  });

  it('residualOperationsOf keeps every operation of a class in its reference basis', () => {
    for (const key of classes.POINT_GROUP_KEYS) {
      const ops = classes.operations(key);
      for (const tolerance of SMALL) {
        expect(
          classes.residualOperationsOf(ops, classes.latticeBasis(key), { tolerance }).operations,
          key,
        ).toHaveLength(ops.length);
      }
    }
  });

  it('changeOfCoordinates, toVoigt and fromVoigt of exact input', () => {
    // a′ = b, b′ = a: x′ = (y, x, z).
    const swap = {
      linearPart: [
        [0, 1, 0],
        [1, 0, 0],
        [0, 0, 1],
      ],
    } as const;
    const spec = { rank: 2, kind: 'polar', intrinsic: 'symmetric-last-pair' } as const;
    for (const tolerance of SMALL) {
      expect(classes.changeOfCoordinates(swap, { points: [[0.25, 0.5, 0.75]] }, { tolerance }).points).toEqual([
        [0.5, 0.25, 0.75],
      ]);
      expect(classes.toVoigt([1, 4, 5, 4, 2, 6, 5, 6, 3], spec, { tolerance, factors: [1] })).toEqual([
        1, 2, 3, 6, 5, 4,
      ]);
      expect(classes.fromVoigt([1, 2, 3, 6, 5, 4], spec, { tolerance, factors: [1] })).toEqual([
        1, 4, 5, 4, 2, 6, 5, 6, 3,
      ]);
    }
  });

  it('planeGroupOf, pointGroupOf and describeOperationsOf of every plane group, and wyckoffDistances in its cell', () => {
    for (const key of plane.PLANE_GROUP_KEYS) {
      const ops = plane.operations(key);
      for (const tolerance of SMALL) {
        expect(plane.planeGroupOf(ops, { tolerance }), `${key} at ${tolerance}`).toEqual({ key, setting: 1 });
        expect(plane.describeOperationsOf(ops, { tolerance })).toEqual(plane.describeOperationsOf(ops));
        expect(() => plane.wyckoffDistances(key, { point: [0.1, 0.2] }, { tolerance })).not.toThrow();
      }
    }
  });
});

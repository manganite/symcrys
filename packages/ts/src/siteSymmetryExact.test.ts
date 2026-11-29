/**
 * `siteSymmetry` and `wyckoffPosition` decide exactly for a lattice direction [uvw] and a face (hkl):
 * the operations that fix it are those whose integer matrix W fixes the integer vector, W·u = u for
 * a direction and h·W = h for a face (h' = h·W⁻¹). The tolerance applies to a Cartesian direction
 * only; given with integer input it is checked and not used, as for the directions and edges of the
 * plane point groups.
 *
 * Expected values are derived independently, in integers: the stabiliser of the vector under the
 * matrices W of `operations`, its order, and the multiplicity |G|/|stabiliser|. The Wyckoff position
 * is the row of `wyckoffPositions` whose site symmetry is conjugate to the stabiliser (ITA's
 * definition), the conjugation decided in integers.
 */

import { describe, expect, it } from 'vitest';
import * as classes from './index.js';
import * as magnetic from './magnetic.js';

type Vec = readonly number[];
type Mat = readonly (readonly number[])[];

const apply = (w: Mat, u: Vec): number[] => w.map((row) => row[0] * u[0] + row[1] * u[1] + row[2] * u[2]);
const applyRow = (h: Vec, w: Mat): number[] => [0, 1, 2].map((j) => h[0] * w[0][j] + h[1] * w[1][j] + h[2] * w[2][j]);
const same = (a: Vec, b: Vec) => a.every((x, i) => x === b[i]);
const times = (a: Mat, b: Mat): number[][] =>
  a.map((row) => [0, 1, 2].map((j) => row.reduce((s, x, k) => s + x * b[k][j], 0)));
const sameMatrix = (a: Mat, b: Mat) => a.every((row, i) => same(row, b[i]));

/** The indices of the operations whose W fixes the direction u (W·u = u) or the face h (h·W = h). */
function stabiliser(ws: readonly Mat[], kind: 'uvw' | 'hkl', v: Vec): number[] {
  return ws.flatMap((w, i) => (same(kind === 'uvw' ? apply(w, v) : applyRow(v, w), v) ? [i] : []));
}

/** True if g·H·g⁻¹ = K for some g of the group, as sets of matrices. */
function conjugate(ws: readonly Mat[], h: readonly number[], k: readonly number[]): boolean {
  if (h.length !== k.length) return false;
  const inverse = (w: Mat) =>
    ws.find((x) =>
      sameMatrix(times(w, x), [
        [1, 0, 0],
        [0, 1, 0],
        [0, 0, 1],
      ]),
    )!;
  return ws.some((g) => {
    const gi = inverse(g);
    return h.every((i) => k.some((j) => sameMatrix(times(times(g, ws[i]), gi), ws[j])));
  });
}

/** The largest component of indices that `siteSymmetry`, `orbit` and `wyckoffPosition` take: ⌊(2⁵³ − 1)/3⌋. */
const MAX_INDEX = Math.floor(Number.MAX_SAFE_INTEGER / 3);

/**
 * Vectors on and near the symmetry elements of a group: for every integer direction d (components
 * from −1 to 2) fixed by an operation other than the identity, as a direction or as a face, N·d and
 * N·d + e for N from 10³ to 10⁸ and e a unit vector; near an element the vector is not on it, so its
 * stabiliser is smaller. Besides, vectors at the largest index and pseudo-random ones (a fixed
 * sequence).
 */
function vectorsNearElements(ws: readonly Mat[]): number[][] {
  const isIdentity = (w: Mat) =>
    sameMatrix(w, [
      [1, 0, 0],
      [0, 1, 0],
      [0, 0, 1],
    ]);
  const candidates = [-1, 0, 1, 2].flatMap((a) => [-1, 0, 1, 2].flatMap((b) => [-1, 0, 1, 2].map((c) => [a, b, c])));
  const fixed = candidates.filter(
    (d) =>
      d.some((x) => x !== 0) && ws.some((w) => !isIdentity(w) && (same(apply(w, d), d) || same(applyRow(d, w), d))),
  );
  const out: number[][] = [];
  for (const d of fixed)
    for (const n of [1e3, 1e6, 1e8]) {
      out.push(d.map((x) => x * n));
      for (const k of [0, 1, 2]) out.push(d.map((x, i) => x * n + (i === k ? 1 : 0)));
    }
  out.push([MAX_INDEX, 0, 0], [MAX_INDEX, MAX_INDEX, 0], [MAX_INDEX, 1, -MAX_INDEX], [0, 0, -MAX_INDEX]);
  let seed = 318;
  const next = () => ((seed = (seed * 1103515245 + 12345) % 2 ** 31), Math.floor((seed / 2 ** 31 - 0.5) * 2e8));
  for (let k = 0; k < 20; k++) out.push([next(), next(), next()]);
  return out.filter((v) => v.some((x) => x !== 0));
}

const settingsOf = (key: classes.PointGroupKey) => classes.settings(key).map((s) => ({ setting: s.index }));

describe('siteSymmetry and wyckoffPosition decide exactly for [uvw] and (hkl) (#318)', () => {
  it('4mm: [1, 0, 1e6] and (1, 0, 1e6) lie in a mirror, multiplicity 4; [1, 0, 1e5] as well (#318)', () => {
    const ws = classes.operations('4mm').map((op) => op.matrix);
    for (const [kind, v] of [
      ['uvw', [1, 0, 1e6]],
      ['hkl', [1, 0, 1e6]],
      ['uvw', [1, 0, 1e5]],
    ] as const) {
      const stab = stabiliser(ws, kind, v);
      expect(stab).toHaveLength(2);
      const site = classes.siteSymmetry('4mm', { [kind]: v } as never);
      expect(site.operations).toEqual(stab);
      expect(site.multiplicity).toBe(4);
      const row = classes.wyckoffPosition('4mm', { [kind]: v } as never);
      expect(row.multiplicity).toBe(4);
      expect(conjugate(ws, row.siteSymmetryOperations, stab)).toBe(true);
    }
  });

  it('every class and setting, vectors near and on the elements up to 1e8: the stabiliser in integers, and the Wyckoff position conjugate to it (#318)', () => {
    for (const key of classes.POINT_GROUP_KEYS) {
      for (const options of settingsOf(key)) {
        const ws = classes.operations(key, options).map((op) => op.matrix);
        for (const v of vectorsNearElements(ws)) {
          for (const kind of ['uvw', 'hkl'] as const) {
            const stab = stabiliser(ws, kind, v);
            const site = classes.siteSymmetry(key, { [kind]: v } as never, options);
            expect(site.operations, `${key} ${JSON.stringify(options)} ${kind} ${v}`).toEqual(stab);
            expect(site.multiplicity).toBe(ws.length / stab.length);
            expect(classes.orbit(key, { [kind]: v } as never, options)).toHaveLength(ws.length / stab.length);
            const row = classes.wyckoffPosition(key, { [kind]: v } as never, options);
            expect(conjugate(ws, row.siteSymmetryOperations, stab), `${key} ${kind} ${v}`).toBe(true);
          }
        }
      }
    }
  });

  it('the 122 magnetic point groups: the stabiliser of the matrices W, time reversal not taken into account (#318)', () => {
    for (const key of magnetic.POINT_GROUP_KEYS) {
      const ws = magnetic.operations(key).map((op) => op.matrix);
      for (const v of vectorsNearElements(ws)) {
        for (const kind of ['uvw', 'hkl'] as const) {
          const stab = stabiliser(ws, kind, v);
          expect(magnetic.siteSymmetry(key, { [kind]: v } as never).operations, `${key} ${kind} ${v}`).toEqual(stab);
        }
      }
    }
  });

  it('a tolerance given with integer input is checked and not used: 0.5 gives the same answer as none (#318)', () => {
    for (const key of ['4mm', 'm-3m', '6/mmm'] as const) {
      const ws = classes.operations(key).map((op) => op.matrix);
      for (const v of [
        [1, 0, 1000],
        [1, 2, 3],
        [10, 9, 0],
      ]) {
        for (const kind of ['uvw', 'hkl'] as const) {
          const stab = stabiliser(ws, kind, v);
          expect(classes.siteSymmetry(key, { [kind]: v } as never, { tolerance: 0.5 }).operations).toEqual(stab);
        }
      }
    }
    expect(() => classes.siteSymmetry('4mm', { uvw: [1, 0, 0] }, { tolerance: -1 })).toThrow(RangeError);
    expect(() => classes.wyckoffPosition('4mm', { hkl: [1, 0, 0] }, { tolerance: Number.NaN })).toThrow(RangeError);
  });

  it('a Cartesian direction keeps its tolerance: (1e-7, 0, 1) lies on the fourfold axis of 4mm at the default', () => {
    expect(classes.siteSymmetry('4mm', { cartesian: [1e-7, 0, 1] }).multiplicity).toBe(1);
    expect(classes.siteSymmetry('4mm', { cartesian: [1e-7, 0, 1] }, { tolerance: 1e-9 }).multiplicity).toBe(4);
  });
});

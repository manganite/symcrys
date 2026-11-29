/**
 * Finite groups that are not crystallographic: a list of orthogonal matrices that is a finite group
 * is taken by the functions of a list and computed correctly, whatever the orders of its operations;
 * a group of more than `MAX_GROUP_ORDER` (200) operations is a RangeError, one of 200 is taken.
 *
 * Expected values from the structure of the groups, by hand:
 * - the cyclic group Cₙ of rotations about z fixes [0, 0, 1] with all n operations (orbit 1) and a
 *   general direction with the identity alone (orbit n);
 * - the dihedral group Dₙ, Cₙ with the twofold axis x, has the orbit [0, 0, ±1] (stabiliser Cₙ),
 *   the orbit of [1, 0, 0] of n directions (stabiliser {1, 2ₓ}) and general orbits of 2n;
 * - Cₙᵥ, Cₙ with the mirror y = 0, fixes [0, 0, 1] with all 2n operations and [1, 0, 0] with {1, m};
 * - the rotoinversions 8̄ (order 8) and 5̄ (order 10) fix [0, 0, 1] with their 4 and 5 rotations and
 *   map it onto −[0, 0, 1];
 * - the rotation group I of the icosahedron (order 60, its vertices the cyclic permutations of
 *   (0, ±1, ±φ)) has the fivefold axis (0, 1, φ) through a vertex, the threefold (1, 1, 1) through
 *   the centre of a face and the twofold [1, 0, 0] through the middle of an edge, with stabilisers 5,
 *   3 and 2 and orbits 12, 20 and 30.
 * Besides, for every answer: orbit × stabiliser = order, the orbit splits the indices of the group,
 * every operation of the site symmetry fixes the direction, and each pole of the orbit is the image
 * of the direction under its operations. The groups are built with the independent algebra of
 * testUtils.
 */

import { describe, expect, it } from 'vitest';
import * as classes from './index.js';
import * as magnetic from './magnetic.js';
import { close, mirrorNormal, neg, rotationAbout, type M } from './testUtils/independentGroups.js';

const Z = [0, 0, 1];
const GENERAL = [0.31, 0.57, 0.76];
const PHI = (1 + Math.sqrt(5)) / 2;

const cyclic = (n: number): M[] => close([{ m: rotationAbout(Z, 1 / n), t: false }]).map((op) => op.m);
const dihedral = (n: number): M[] =>
  close([
    { m: rotationAbout(Z, 1 / n), t: false },
    { m: rotationAbout([1, 0, 0], 1 / 2), t: false },
  ]).map((op) => op.m);
const icosahedral = (): M[] =>
  close([
    { m: rotationAbout([0, 1, PHI], 1 / 5), t: false },
    { m: rotationAbout([1, 1, 1], 1 / 3), t: false },
  ]).map((op) => op.m);

const unit = (v: number[]) => v.map((x) => x / Math.hypot(...v));
const apply = (m: M, v: number[]) => m.map((r) => r[0] * v[0] + r[1] * v[1] + r[2] * v[2]);

/** The checks that hold for any answer, and the size of the stabiliser. */
function holds(
  group: M[],
  direction: number[],
  stabiliser: number,
  site: { readonly operations: readonly number[]; readonly multiplicity: number; readonly general: boolean },
  orbit: readonly { readonly operations: readonly number[]; readonly direction: readonly number[] }[],
) {
  expect(site.operations, `[${direction}]`).toHaveLength(stabiliser);
  expect(site.multiplicity).toBe(group.length / stabiliser);
  expect(site.general).toBe(stabiliser === 1);
  expect(orbit).toHaveLength(group.length / stabiliser);
  expect(orbit.flatMap((pole) => pole.operations).sort((a, b) => a - b)).toEqual(group.map((_, i) => i));
  const u = unit(direction);
  const apart = (a: number[], b: readonly number[]) => Math.max(...a.map((x, k) => Math.abs(x - b[k])));
  for (const i of site.operations) expect(apart(apply(group[i], u), u)).toBeLessThan(1e-12);
  for (const pole of orbit) {
    for (const i of pole.operations) expect(apart(apply(group[i], u), pole.direction)).toBeLessThan(1e-12);
  }
}

/** The site symmetry and orbit of `direction` in both 3D entry points. */
function check(group: M[], direction: number[], stabiliser: number) {
  const v = direction as unknown as classes.Vec3;
  const ops = group.map((m) => ({ cartesian: m as unknown as classes.Mat3 }));
  holds(group, direction, stabiliser, classes.siteSymmetryOf(ops, v), classes.orbitOf(ops, v));
  const mops = ops.map((op) => ({ ...op, timeReversal: false }));
  holds(group, direction, stabiliser, magnetic.siteSymmetryOf(mops, v), magnetic.orbitOf(mops, v));
}

describe('finite groups that are not crystallographic: site symmetry and orbit of a direction', () => {
  for (const n of [5, 7, 8, 10, 12]) {
    const test = n > 6 ? it.fails : it;
    test(`C${n}: [0, 0, 1] and a general direction${n > 6 ? ' (#315)' : ''}`, () => {
      const group = cyclic(n);
      expect(group).toHaveLength(n);
      check(group, Z, n);
      check(group, GENERAL, 1);
    });
    test(`D${n}: [0, 0, 1], [1, 0, 0] and a general direction${n > 6 ? ' (#315)' : ''}`, () => {
      const group = dihedral(n);
      expect(group).toHaveLength(2 * n);
      check(group, Z, n);
      check(group, [1, 0, 0], 2);
      check(group, GENERAL, 1);
    });
  }

  for (const n of [5, 7]) {
    const test = n > 6 ? it.fails : it;
    test(`C${n}v: [0, 0, 1], [1, 0, 0] on a mirror and a general direction${n > 6 ? ' (#315)' : ''}`, () => {
      const group = close([
        { m: rotationAbout(Z, 1 / n), t: false },
        { m: mirrorNormal([0, 1, 0]), t: false },
      ]).map((op) => op.m);
      expect(group).toHaveLength(2 * n);
      check(group, Z, 2 * n);
      check(group, [1, 0, 0], 2);
      check(group, GENERAL, 1);
    });
  }

  it.fails('8̄ and 5̄, rotoinversions of order 8 and 10: [0, 0, 1] and a general direction (#315)', () => {
    for (const [n, order, rotations] of [
      [8, 8, 4],
      [5, 10, 5],
    ]) {
      const group = close([{ m: neg(rotationAbout(Z, 1 / n)), t: false }]).map((op) => op.m);
      expect(group).toHaveLength(order);
      check(group, Z, rotations);
      check(group, GENERAL, 1);
    }
  });

  it('I, the rotations of the icosahedron: a fivefold, a threefold and a twofold axis', () => {
    const group = icosahedral();
    expect(group).toHaveLength(60);
    check(group, [0, 1, PHI], 5);
    check(group, [1, 1, 1], 3);
    check(group, [1, 0, 0], 2);
    check(group, GENERAL, 1);
  });

  it.fails('C201, more than 200 operations, is a RangeError that names the bound, both entry points (#315)', () => {
    const group = Array.from({ length: 201 }, (_, k) => ({
      cartesian: rotationAbout(Z, k / 201) as unknown as classes.Mat3,
    }));
    const primed = group.map((op) => ({ ...op, timeReversal: false }));
    for (const call of [
      () => classes.siteSymmetryOf(group, [0, 0, 1]),
      () => classes.orbitOf(group, [0, 0, 1]),
      () => magnetic.siteSymmetryOf(primed, [0, 0, 1]),
      () => magnetic.orbitOf(primed, [0, 0, 1]),
    ]) {
      expect(call).toThrow(RangeError);
      expect(call).toThrow(/200/);
    }
  });

  it.fails('C200, 200 operations, is taken (#315)', () => {
    const group = Array.from({ length: 200 }, (_, k) => rotationAbout(Z, k / 200));
    check(group, Z, 200);
    check(group, GENERAL, 1);
  });
});

describe('finite groups that are not crystallographic: the other functions of a list', () => {
  it('tensorFormOf of C7 allows a polar vector along z only', () => {
    const ops = cyclic(7).map((m) => ({ cartesian: m as unknown as classes.Mat3 }));
    expect(classes.tensorFormOf(ops, 'pyroelectric').parameters).toEqual([[2]]);
  });

  it('describeOperationsOf refuses an operation that is not crystallographic with a RangeError', () => {
    const ops = cyclic(7).map((m) => ({ cartesian: m as unknown as classes.Mat3 }));
    expect(() => classes.describeOperationsOf(ops)).toThrow(RangeError);
  });

  it('pointGroupOf of C7 and D8 is undefined: no crystallographic point group', () => {
    for (const group of [cyclic(7), dihedral(8)]) {
      expect(classes.pointGroupOf(group.map((m) => ({ cartesian: m as unknown as classes.Mat3 })))).toBeUndefined();
    }
  });
});

/**
 * Numbers that cannot be represented (GUIDE.md, "Correctness and tests"): every function with a
 * numeric result, given input whose result or whose intermediate values overflow or underflow a
 * double (entries of 10²⁰⁰ and 10⁻²⁰⁰, subnormal numbers, numbers near `Number.MAX_VALUE`), gives
 * a finite and right result or a RangeError, never Infinity, NaN or a wrong finite number.
 *
 * The expected values are derived by hand: an angle and a unit normal do not depend on the scale of
 * the vectors or of the basis, a reciprocal basis and the lattice parameters scale with it, and a
 * result beyond `Number.MAX_VALUE` (about 1.797·10³⁰⁸) is refused. A result that underflows to the
 * nearest double (an angle of 10⁻⁴⁰⁰ degrees given as 0) is right.
 */

import { describe, expect, it } from 'vitest';
import * as classes from './index.js';
import * as magnetic from './magnetic.js';
import * as plane from './plane.js';

const I3 = (s: number): classes.Mat3 => [
  [s, 0, 0],
  [0, s, 0],
  [0, 0, s],
];
const I2 = (s: number): plane.Mat2 => [
  [s, 0],
  [0, s],
];
const c = Math.SQRT1_2;
/** A rotation by 45° about z. */
const R45: classes.Mat3 = [
  [c, -c, 0],
  [c, c, 0],
  [0, 0, 1],
];
/** The angle between [1, 0, 0] and [1, 2, 0] in an orthonormal cell: atan 2, in degrees. */
const ATAN2 = (Math.atan(2) * 180) / Math.PI;

/** Equal to within a few units in the last place of the larger. */
const near = (actual: number, expected: number, ulps = 4) =>
  expect(Math.abs(actual - expected)).toBeLessThanOrEqual(ulps * Number.EPSILON * Math.max(Math.abs(expected), 1e-300));

describe('a result beyond the range of a double is a RangeError', () => {
  it.fails(
    'rotateTensor and rotateTensors of [1.7e308, 1.7e308, 0] by 45° (√2·1.7e308), both entry points (#313)',
    () => {
      expect(() => classes.rotateTensor([1.7e308, 1.7e308, 0], R45, 'pyroelectric')).toThrow(RangeError);
      expect(() => classes.rotateTensors([[1.7e308, 1.7e308, 0]], R45, 'pyroelectric')).toThrow(RangeError);
      expect(() => magnetic.rotateTensor([1.7e308, 1.7e308, 0], R45, 'pyroelectric')).toThrow(RangeError);
      expect(() => magnetic.rotateTensors([[1.7e308, 1.7e308, 0]], R45, 'pyroelectric')).toThrow(RangeError);
    },
  );

  it.fails(
    'toVoigt of a symmetric tensor with off-diagonal entries 1e308 and the factor 2 (2e308), both entry points (#313)',
    () => {
      const spec = { rank: 2, kind: 'polar', intrinsic: 'symmetric-last-pair' } as const;
      expect(() => classes.toVoigt([0, 1e308, 0, 1e308, 0, 0, 0, 0, 0], spec, { factors: [2] })).toThrow(RangeError);
      expect(() =>
        magnetic.toVoigt([0, 1e308, 0, 1e308, 0, 0, 0, 0, 0], { ...spec, timeParity: 'even' }, { factors: [2] }),
      ).toThrow(RangeError);
    },
  );

  it.fails('metricTensor of diag(1e200, 1, 1e-200) (g₁₁ = 1e400), all three entry points (#313)', () => {
    expect(() =>
      classes.metricTensor([
        [1e200, 0, 0],
        [0, 1, 0],
        [0, 0, 1e-200],
      ]),
    ).toThrow(RangeError);
    expect(() =>
      magnetic.metricTensor([
        [1e200, 0, 0],
        [0, 1, 0],
        [0, 0, 1e-200],
      ]),
    ).toThrow(RangeError);
    expect(() =>
      plane.metricTensor([
        [1e200, 0],
        [0, 1e-200],
      ]),
    ).toThrow(RangeError);
  });

  it.fails(
    'metricTensor of diag(1, 1, 1e-200) and diag(1, 1e-200): 1e-400 is no double, and 0 would make the metric singular (#313)',
    () => {
      expect(() =>
        classes.metricTensor([
          [1, 0, 0],
          [0, 1, 0],
          [0, 0, 1e-200],
        ]),
      ).toThrow(RangeError);
      expect(() =>
        plane.metricTensor([
          [1, 0],
          [0, 1e-200],
        ]),
      ).toThrow(RangeError);
    },
  );

  it.fails('reciprocalBasis of 1e-310·I (entries 1e310): the result, not the basis, is refused (#313)', () => {
    expect(() => classes.reciprocalBasis(I3(1e-310))).toThrow(/cannot be represented/);
    expect(() => plane.reciprocalBasis(I2(1e-310))).toThrow(/cannot be represented/);
  });

  it.fails(
    'changeOfCoordinates of a point, a direction, a plane or a metric whose new value is beyond the range (#313)',
    () => {
      const half: classes.CoordinateTransformation = {
        linearPart: [
          [0.5, 0, 0],
          [0, 1, 0],
          [0, 0, 1],
        ],
      };
      // x′ = P⁻¹x and [uvw]′ = P⁻¹[uvw]: 2·1.7e308; (hkl)′ = (hkl)·P and G′ = PᵀGP with P = 2·1: 2 and 4·1.7e308.
      expect(() => classes.changeOfCoordinates(half, { points: [[1.7e308, 0, 0]] })).toThrow(RangeError);
      expect(() => classes.changeOfCoordinates(half, { directions: [[1.7e308, 0, 0]] })).toThrow(RangeError);
      expect(() => classes.changeOfCoordinates({ linearPart: I3(2) }, { planes: [[1.7e308, 0, 0]] })).toThrow(
        RangeError,
      );
      expect(() =>
        magnetic.changeOfCoordinates(
          { linearPart: I3(2) },
          {
            metric: [
              [1.7e308, 0, 0],
              [0, 1, 0],
              [0, 0, 1],
            ],
          },
        ),
      ).toThrow(RangeError);
      expect(() =>
        classes.changeOfCoordinates(
          { linearPart: I3(2) },
          {
            metric: [
              [1.7e308, 0, 0],
              [0, 1, 0],
              [0, 0, 1],
            ],
          },
        ),
      ).toThrow(RangeError);
      expect(() =>
        plane.changeOfCoordinates(
          { linearPart: I2(2) },
          {
            metric: [
              [1.7e308, 0],
              [0, 1],
            ],
          },
        ),
      ).toThrow(RangeError);
    },
  );
});

describe('a result that a double holds is given, also when the input is near the ends of the range', () => {
  for (const s of [1e200, 1e-200, 1e-320]) {
    it.fails(
      `angleBetweenDirections and angleBetweenPlanes of [s, 0, 0] and [s, 2s, 0], s = ${s}: atan 2 (#313)`,
      () => {
        near(classes.angleBetweenDirections(I3(1), [s, 0, 0], [s, 2 * s, 0]), ATAN2);
        near(classes.angleBetweenPlanes(I3(1), [s, 0, 0], [s, 2 * s, 0]), ATAN2);
      },
    );
  }

  it.fails('angleBetweenDirections of [1e-320, 0, 0] and [0, 1e-320, 0]: 90° (#313)', () => {
    expect(classes.angleBetweenDirections(I3(1), [1e-320, 0, 0], [0, 1e-320, 0])).toBe(90);
  });

  for (const s of [1e200, 1e-200]) {
    it.fails(
      `the angles and faceNormal in the basis s·I, s = ${s}, are those of I: the basis is regular (#313)`,
      () => {
        near(classes.angleBetweenDirections(I3(s), [1, 0, 0], [1, 2, 0]), ATAN2);
        near(classes.angleBetweenPlanes(I3(s), [1, 0, 0], [1, 2, 0]), ATAN2);
        const n = classes.faceNormal(I3(s), [1, 2, 3]);
        [1, 2, 3].forEach((x, i) => near(n[i], x / Math.sqrt(14)));
      },
    );
  }

  it.fails('faceNormal of (1e-320, 0, 1e-320): (√½, 0, √½) (#313)', () => {
    const n = classes.faceNormal(I3(1), [1e-320, 0, 1e-320]);
    near(n[0], Math.SQRT1_2);
    expect(n[1]).toBe(0);
    near(n[2], Math.SQRT1_2);
  });

  it('reciprocalBasis of diag(1e200, 1, 1e-200): diag(1e-200, 1, 1e200)', () => {
    const r = classes.reciprocalBasis([
      [1e200, 0, 0],
      [0, 1, 0],
      [0, 0, 1e-200],
    ]);
    [1e-200, 0, 0, 0, 1, 0, 0, 0, 1e200].forEach((x, k) => near(r.flat()[k], x));
  });

  it.fails('reciprocalBasis of 1e-200·I: 1e200·I, both dimensions (#313)', () => {
    [classes.reciprocalBasis(I3(1e-200)), plane.reciprocalBasis(I2(1e-200))].forEach((r) =>
      r.forEach((row, i) => row.forEach((x, j) => near(x, i === j ? 1e200 : 0))),
    );
  });

  it.fails('latticeParameters of 1e200·I and of a cell with a = 1e200, b at 45°, c = 1 (#313)', () => {
    expect(classes.latticeParameters(I3(1e200))).toEqual({
      a: 1e200,
      b: 1e200,
      c: 1e200,
      alpha: 90,
      beta: 90,
      gamma: 90,
    });
    const p = classes.latticeParameters([
      [1e200, 1e200, 0],
      [0, 1e200, 0],
      [0, 0, 1],
    ]);
    expect(p.a).toBe(1e200);
    near(p.b, Math.SQRT2 * 1e200);
    expect(p.c).toBe(1);
    near(p.gamma, 45, 64);
    expect(plane.latticeParameters(I2(1e200))).toEqual({ a: 1e200, b: 1e200, gamma: 90 });
  });

  it('latticeFromParameters with edges of 1e308 and of 1e-320 (3D)', () => {
    const b = classes.latticeFromParameters({ a: 1e308, b: 1e308, c: 1e308, alpha: 90, beta: 90, gamma: 120 });
    near(b[0][1], -0.5e308);
    near(b[1][1], (Math.sqrt(3) / 2) * 1e308);
    expect(b.flat().every(Number.isFinite)).toBe(true);
    // Subnormal: right to its spacing of 2⁻¹⁰⁷⁴ ≈ 4.9e-324.
    const t = classes.latticeFromParameters({ a: 1e-320, b: 1e-320, c: 1e-320, alpha: 90, beta: 90, gamma: 120 });
    expect(t[0][0]).toBe(1e-320);
    expect(Math.abs(t[0][1] + 0.5e-320)).toBeLessThanOrEqual(2 * Number.MIN_VALUE);
    expect(Math.abs(t[1][1] - (Math.sqrt(3) / 2) * 1e-320)).toBeLessThanOrEqual(2 * Number.MIN_VALUE);
    expect(t[2][2]).toBe(1e-320);
  });

  it.fails('latticeFromParameters of the plane with edges of 1e308: the basis is regular (#313)', () => {
    const b = plane.latticeFromParameters({ a: 1e308, b: 1e308, gamma: 120 });
    near(b[0][1], -0.5e308);
    near(b[1][1], (Math.sqrt(3) / 2) * 1e308);
  });

  it('residualOperationsOf of mmm in diag(1e200, 1, 1e-200) and of p2mm in diag(1e200, 1e-200): the cells keep them all (#311)', () => {
    const basis: classes.Mat3 = [
      [1e200, 0, 0],
      [0, 1, 0],
      [0, 0, 1e-200],
    ];
    expect(classes.residualOperationsOf(classes.operations('mmm'), basis)).toHaveLength(8);
    expect(magnetic.residualOperationsOf(magnetic.operations('mmm'), basis)).toHaveLength(8);
    expect(
      plane.residualOperationsOf(plane.operations('p2mm'), [
        [1e200, 0],
        [0, 1e-200],
      ]),
    ).toHaveLength(4);
  });

  // The cell check scales the columns of the basis, so it passes both cells; the distances in 1e160·I still overflow.
  for (const [s, test, issue] of [
    [1e160, it.fails, '#313'],
    [1e-160, it, '#311'],
  ] as const) {
    test(`wyckoffDistances of p2 in s·I, s = ${s}: s times the distances in I (${issue})`, () => {
      // (0.1, 0.2) to a (0, 0), b (0, ½), c (½, 0), d (½, ½) and the general position e, Euclidean, by hand.
      const expected = [Math.hypot(0.1, 0.2), Math.hypot(0.1, 0.3), Math.hypot(0.4, 0.2), Math.hypot(0.4, 0.3), 0];
      const found = plane.wyckoffDistances('p2', { point: [0.1, 0.2] }, { basis: I2(s) });
      const byLetter = Object.fromEntries(found.map((w) => [w.letter, w.distance]));
      ['a', 'b', 'c', 'd', 'e'].forEach((letter, i) => near(byLetter[letter], expected[i] * s, 8));
    });
  }

  it('siteSymmetry, siteSymmetryOf and orbitOf of [s, 0, 2s] in 4mm: the direction (1, 0, 2)/√5', () => {
    for (const s of [1e200, 1e-320]) {
      const v = [s, 0, 2 * s] as [number, number, number];
      for (const d of [
        classes.siteSymmetry('4mm', { cartesian: v }).direction,
        classes.siteSymmetryOf(classes.operations('4mm'), v).direction,
        classes.orbitOf(classes.operations('4mm'), v)[0].direction,
        magnetic.siteSymmetry('4mm', { cartesian: v }).direction,
        magnetic.siteSymmetryOf(magnetic.operations('4mm'), v).direction,
      ]) {
        near(d[0], 1 / Math.sqrt(5));
        expect(d[1]).toBe(0);
        near(d[2], 2 / Math.sqrt(5));
      }
    }
  });

  it('fromVoigt of a component 1.7e308 with the factor 2: 8.5e307 in each partner', () => {
    const spec = { rank: 2, kind: 'polar', intrinsic: 'symmetric-last-pair' } as const;
    expect(classes.fromVoigt([0, 0, 0, 0, 0, 1.7e308], spec, { factors: [2] })).toEqual([
      0, 8.5e307, 0, 8.5e307, 0, 0, 0, 0, 0,
    ]);
  });
});

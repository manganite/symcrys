/**
 * Numbers that cannot be represented (GUIDE.md, "Correctness and tests"): every function with a
 * numeric result, given input whose result or whose intermediate values overflow or underflow a
 * double (entries of 10²⁰⁰ and 10⁻²⁰⁰, subnormal numbers, numbers near `Number.MAX_VALUE`), gives
 * a finite and right result or a RangeError, never Infinity, NaN or a wrong finite number.
 *
 * The expected values are derived by hand: an angle and a unit normal do not depend on the scale of
 * the vectors or of the basis, a reciprocal basis and the lattice parameters scale with it, and a
 * result beyond `Number.MAX_VALUE` (about 1.797·10³⁰⁸) is refused. A result that underflows to the
 * nearest double (an angle of 10⁻⁴⁰⁰ degrees given as 0) is right. A cell well inside the range
 * is computed as without scaling: the metric of an integer cell is exact, its reciprocal basis
 * correctly rounded.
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
  it('rotateTensor and rotateTensors of [1.7e308, 1.7e308, 0] by 45° (√2·1.7e308), both entry points (#313)', () => {
    expect(() => classes.rotateTensor([1.7e308, 1.7e308, 0], R45, 'pyroelectric')).toThrow(RangeError);
    expect(() => classes.rotateTensors([[1.7e308, 1.7e308, 0]], R45, 'pyroelectric')).toThrow(RangeError);
    expect(() => magnetic.rotateTensor([1.7e308, 1.7e308, 0], R45, 'pyroelectric')).toThrow(RangeError);
    expect(() => magnetic.rotateTensors([[1.7e308, 1.7e308, 0]], R45, 'pyroelectric')).toThrow(RangeError);
  });

  it('toVoigt of a symmetric tensor with off-diagonal entries 1e308 and the factor 2 (2e308), both entry points (#313)', () => {
    const spec = { rank: 2, kind: 'polar', intrinsic: 'symmetric-last-pair' } as const;
    expect(() => classes.toVoigt([0, 1e308, 0, 1e308, 0, 0, 0, 0, 0], spec, { factors: [2] })).toThrow(RangeError);
    expect(() =>
      magnetic.toVoigt([0, 1e308, 0, 1e308, 0, 0, 0, 0, 0], { ...spec, timeParity: 'even' }, { factors: [2] }),
    ).toThrow(RangeError);
  });

  it('metricTensor of diag(1e200, 1, 1e-200) (g₁₁ = 1e400), all three entry points (#313)', () => {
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

  it('metricTensor of diag(1, 1, 1e-200) and diag(1, 1e-200): 1e-400 is no double, and 0 would make the metric singular (#313)', () => {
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
  });

  it('reciprocalBasis of 1e-310·I (entries 1e310): the result, not the basis, is refused (#313)', () => {
    expect(() => classes.reciprocalBasis(I3(1e-310))).toThrow(/cannot be represented/);
    expect(() => plane.reciprocalBasis(I2(1e-310))).toThrow(/cannot be represented/);
  });

  it('changeOfCoordinates of a point, a direction, a plane or a metric whose new value is beyond the range (#313)', () => {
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
    expect(() => classes.changeOfCoordinates({ linearPart: I3(2) }, { planes: [[1.7e308, 0, 0]] })).toThrow(RangeError);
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
  });
});

describe('a result that a double holds is given, also when the input is near the ends of the range', () => {
  for (const s of [1e200, 1e-200, 1e-320]) {
    it(`angleBetweenDirections and angleBetweenPlanes of [s, 0, 0] and [s, 2s, 0], s = ${s}: atan 2 (#313)`, () => {
      near(classes.angleBetweenDirections(I3(1), [s, 0, 0], [s, 2 * s, 0]), ATAN2);
      near(classes.angleBetweenPlanes(I3(1), [s, 0, 0], [s, 2 * s, 0]), ATAN2);
    });
  }

  it('angleBetweenDirections of [1e-320, 0, 0] and [0, 1e-320, 0]: 90° (#313)', () => {
    expect(classes.angleBetweenDirections(I3(1), [1e-320, 0, 0], [0, 1e-320, 0])).toBe(90);
  });

  for (const s of [1e200, 1e-200]) {
    it(`the angles and faceNormal in the basis s·I, s = ${s}, are those of I: the basis is regular (#313)`, () => {
      near(classes.angleBetweenDirections(I3(s), [1, 0, 0], [1, 2, 0]), ATAN2);
      near(classes.angleBetweenPlanes(I3(s), [1, 0, 0], [1, 2, 0]), ATAN2);
      const n = classes.faceNormal(I3(s), [1, 2, 3]);
      [1, 2, 3].forEach((x, i) => near(n[i], x / Math.sqrt(14)));
    });
  }

  it('faceNormal of (1e-320, 0, 1e-320): (√½, 0, √½) (#313)', () => {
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

  it('reciprocalBasis of 1e-200·I: 1e200·I, both dimensions (#313)', () => {
    [classes.reciprocalBasis(I3(1e-200)), plane.reciprocalBasis(I2(1e-200))].forEach((r) =>
      r.forEach((row, i) => row.forEach((x, j) => near(x, i === j ? 1e200 : 0))),
    );
  });

  it('latticeParameters of 1e200·I and of a cell with a = 1e200, b at 45°, c = 1 (#313)', () => {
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

  it('latticeFromParameters of the plane with edges of 1e308: the basis is regular (#313)', () => {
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
    expect(classes.residualOperationsOf(classes.operations('mmm'), basis).operations).toHaveLength(8);
    expect(magnetic.residualOperationsOf(magnetic.operations('mmm'), basis).operations).toHaveLength(8);
    expect(
      plane.residualOperationsOf(plane.operations('p2mm'), [
        [1e200, 0],
        [0, 1e-200],
      ]).operations,
    ).toHaveLength(4);
  });

  for (const s of [1e160, 1e-160]) {
    it(`wyckoffDistances of p2 in s·I, s = ${s}: s times the distances in I`, () => {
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

/** Integer cells: a few chosen and 40 drawn with entries from −9 to 9 (a fixed sequence), the regular ones. */
function integerCells(n: 2 | 3): number[][][] {
  let seed = 330;
  const next = () => ((seed = (seed * 1103515245 + 12345) % 2 ** 31), (seed % 19) - 9);
  const chosen =
    n === 3
      ? [
          [
            [1, 1, 1],
            [0, 2, 3],
            [0, 0, 5],
          ],
          [
            [3, -1, 2],
            [1, 4, 0],
            [-2, 1, 5],
          ],
        ]
      : [
          [
            [1, 2],
            [0, 1],
          ],
          [
            [3, -1],
            [2, 7],
          ],
        ];
  const drawn = Array.from({ length: 40 }, () => Array.from({ length: n }, () => Array.from({ length: n }, next)));
  return [...chosen, ...drawn].filter((a) => exactAdjugate(a).det !== 0n);
}

/** The determinant and the adjugate of an integer matrix, exactly. */
function exactAdjugate(a: readonly (readonly number[])[]): { det: bigint; adj: bigint[][] } {
  const m = a.map((row) => row.map(BigInt));
  if (m.length === 2) {
    return {
      det: m[0][0] * m[1][1] - m[0][1] * m[1][0],
      adj: [
        [m[1][1], -m[0][1]],
        [-m[1][0], m[0][0]],
      ],
    };
  }
  const minor = (i: number, j: number) => {
    const [r0, r1] = [0, 1, 2].filter((k) => k !== i);
    const [s0, s1] = [0, 1, 2].filter((k) => k !== j);
    return m[r0][s0] * m[r1][s1] - m[r0][s1] * m[r1][s0];
  };
  const adj = [0, 1, 2].map((i) => [0, 1, 2].map((j) => ((i + j) % 2 === 0 ? 1n : -1n) * minor(j, i)));
  return { det: m[0][0] * adj[0][0] + m[0][1] * adj[1][0] + m[0][2] * adj[2][0], adj };
}

describe('a cell well inside the range of a double keeps the digits of the unscaled computation', () => {
  // The metric of an integer cell is an integer matrix, exactly: every product and sum of AᵀA is
  // an integer below 2⁵³. The reciprocal basis A⁻ᵀ of an integer cell has the entries adj(A)_ji / det A,
  // a quotient of two exact integers, so its correctly rounded value is one division of doubles.
  it('metricTensor of an integer cell is AᵀA exactly, all three entry points (#330)', () => {
    for (const a of integerCells(3)) {
      const g = [0, 1, 2].map((i) => [0, 1, 2].map((j) => a.reduce((s, row) => s + row[i] * row[j], 0)));
      for (const api of [classes, magnetic]) expect(api.metricTensor(a as unknown as classes.Mat3)).toEqual(g);
    }
    for (const a of integerCells(2)) {
      const g = [0, 1].map((i) => [0, 1].map((j) => a.reduce((s, row) => s + row[i] * row[j], 0)));
      expect(plane.metricTensor(a as unknown as plane.Mat2)).toEqual(g);
    }
  });

  it('reciprocalBasis of an integer cell is adj(A)ᵀ / det A correctly rounded, all three entry points (#330)', () => {
    for (const n of [2, 3] as const) {
      for (const a of integerCells(n)) {
        const { det, adj } = exactAdjugate(a);
        // (A⁻ᵀ)_ij = (A⁻¹)_ji = adj(A)_ji / det A.
        const expected = a.map((_, i) => a.map((_, j) => Number(adj[j][i]) / Number(det) + 0));
        const apis = n === 3 ? [classes.reciprocalBasis, magnetic.reciprocalBasis] : [plane.reciprocalBasis];
        // The digits; the sign of a zero is not a digit.
        for (const reciprocal of apis)
          expect(reciprocal(a as never).map((row) => row.map((x) => x + 0))).toEqual(expected);
      }
    }
  });

  it('metricTensor of a column with an entry far below its largest: g₁₂ = 1e150·0 + 1e-300·1 = 1e-300 exactly, all three entry points', () => {
    const basis: classes.Mat3 = [
      [1e150, 0, 0],
      [1e-300, 1, 0],
      [0, 0, 1],
    ];
    for (const api of [classes, magnetic]) expect(api.metricTensor(basis)[0][1]).toBe(1e-300);
    expect(
      plane.metricTensor([
        [1e150, 0],
        [1e-300, 1],
      ])[0][1],
    ).toBe(1e-300);
  });

  it('symmetryDirections of the hexagonal classes: [010] lies along (−1/2, √3/2, 0), √3/2 correctly rounded (#330)', () => {
    for (const key of ['6/mmm', '622', '-6m2', '6mm'] as const) {
      const along = classes
        .symmetryDirections(key)
        .flatMap((p) => p.directions)
        .find((d) => d.lattice.join() === '0,1,0');
      expect(along?.cartesian).toEqual([-0.5, Math.sqrt(3) / 2, 0]);
    }
  });
});

describe('wyckoffDistances of the plane in a cell whose edges differ by many orders of magnitude', () => {
  // In a rectangular cell with a = r·(1, 0) and b = (0, 1/r), the distance of (x, y) to a point
  // position (x₀, y₀) is r·|x − x₀| up to (|y − y₀|/r)² / (2r|x − x₀|), negligible here, with the
  // differences taken modulo 1 to the nearest translate; the distance to a line along a is
  // |y − y₀|/r, to a line along b r·|x − x₀|. Rotating the cell does not change a distance.
  const pointDistances = (r: number): Record<string, number> => ({ a: 0.1 * r, b: 0.1 * r, c: 0.4 * r, d: 0.4 * r });
  const rotation = (deg: number) => {
    const [c30, s30] = [Math.cos((deg * Math.PI) / 180), Math.sin((deg * Math.PI) / 180)];
    return (b: number[][]) => [
      [c30 * b[0][0] - s30 * b[1][0], c30 * b[0][1] - s30 * b[1][1]],
      [s30 * b[0][0] + c30 * b[1][0], s30 * b[0][1] + c30 * b[1][1]],
    ];
  };
  const distances = (key: plane.PlaneGroupKey, basis: number[][]) =>
    Object.fromEntries(
      plane.wyckoffDistances(key, { point: [0.1, 0.2] }, { basis }).map((d) => [d.letter, d.distance]),
    );
  const close = (actual: number, expected: number) =>
    expect(Math.abs(actual - expected)).toBeLessThanOrEqual(1e-12 * Math.abs(expected));

  it('p1, p2 and p2mm in diag(1e200, 1e-200): the distances, not an internal error (#330)', () => {
    const basis = [
      [1e200, 0],
      [0, 1e-200],
    ];
    expect(distances('p1', basis)).toEqual({ a: 0 });
    const p2 = distances('p2', basis);
    for (const [letter, d] of Object.entries(pointDistances(1e200))) close(p2[letter], d);
    expect(p2.e).toBe(0);
    const p2mm = distances('p2mm', basis);
    close(p2mm.a, 0.1e200);
    close(p2mm.e, 0.2e-200);
    expect(p2mm.i).toBe(0);
  });

  it('p1 and pg, which have the general position alone, in an oblique and in an extreme basis: the distance 0', () => {
    for (const basis of [
      [
        [1, 1e16],
        [0, 1e16],
      ],
      [
        [1e308, 0],
        [0, 1e-308],
      ],
    ]) {
      expect(distances('p1', basis)).toEqual({ a: 0 });
    }
    expect(
      distances('pg', [
        [1e308, 0],
        [0, 1e-308],
      ]),
    ).toEqual({ a: 0 });
  });

  it('p2 in 1.7e308·1: the distances r·|Δ|, the largest 0.5·1.7e308', () => {
    const r = 1.7e308;
    const d = distances('p2', [
      [r, 0],
      [0, r],
    ]);
    const expected: Record<string, number> = {
      a: Math.hypot(0.1, 0.2) * r,
      b: Math.hypot(0.1, 0.3) * r,
      c: Math.hypot(0.4, 0.2) * r,
      d: Math.hypot(0.4, 0.3) * r,
    };
    for (const [letter, value] of Object.entries(expected)) close(d[letter], value);
    expect(d.e).toBe(0);
  });

  it('a basis the computation cannot hold is a RangeError that names the basis given', () => {
    // A step of the reduction needs the multiple 1e16 of a, beyond 2⁵³.
    expect(() =>
      distances('p2', [
        [1, 1e16],
        [0, 1e16],
      ]),
    ).toThrow(/\[\[1,10000000000000000\],\[0,10000000000000000\]\] is too oblique to be reduced in doubles/);
    expect(() =>
      distances('p2', [
        [1e308, 0],
        [0, 1e-308],
      ]),
    ).toThrow(/differ by a factor beyond 2\^2000/);
    // cos γ = 1e-12: the foot of the perpendicular on a line along b lies about 1e287 translations along it.
    expect(() =>
      distances('pm', [
        [1e150, 1e-162],
        [0, 1e-150],
      ]),
    ).toThrow(/nearest point of a line position lies .* lattice translations along the line/);
  });

  for (const r of [1e4, 1e16, 1e100]) {
    it(`p2mm in diag(${r}, 1/${r}), also rotated by 30°: the distance to the lines along a is |y − y₀|/r (#330)`, () => {
      const basis = [
        [r, 0],
        [0, 1 / r],
      ];
      for (const b of [basis, rotation(30)(basis)]) {
        const d = distances('p2mm', b);
        // e (x, 0) and f (x, 1/2) run along a; g (0, y) and h (1/2, y) along b.
        close(d.e, 0.2 / r);
        close(d.f, 0.3 / r);
        close(d.g, 0.1 * r);
        close(d.h, 0.4 * r);
        for (const [letter, expected] of Object.entries(pointDistances(r))) close(d[letter], expected);
      }
    });
  }
});

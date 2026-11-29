/**
 * The check whether an operation W keeps the metric of a cell (`residualOperationsOf` of all three
 * entry points, `wyckoffDistances` with a basis): it does not depend on the basis in which the cell
 * is given, and W is an operation of the lattice, det W = ±1.
 *
 * Expected values are derived independently:
 * - for a cell with integer basis vectors, by exact integer arithmetic: W keeps the metric exactly
 *   when WᵀGW = G for the integer matrix G = BᵀB;
 * - for a valid cell in another basis B·U (U unimodular), by construction: U⁻¹WU keeps it exactly
 *   when W keeps the metric of B;
 * - for a small shear by hand: B = [[1, e·L], [0, L]] and W = diag(−1, 1) give
 *   R = B·W·B⁻¹ = [[−1, 2e], [0, 1]], so RᵀR − 1 has the largest entry 2e (for e < 1/2);
 * - an operation of a lattice maps a cell onto a cell of the same volume, so det W = ±1.
 */

import { describe, expect, it } from 'vitest';
import * as classes from './index.js';
import * as magnetic from './magnetic.js';
import * as plane from './plane.js';

type M = number[][];
const mul = (a: M, b: M): M => a.map((r) => b[0].map((_, j) => r.reduce((s, _, k) => s + r[k] * b[k][j], 0)));
const transpose = (a: M): M => a[0].map((_, j) => a.map((r) => r[j]));
const big = (a: M) => a.map((r) => r.map((x) => BigInt(x)));
const mulBig = (a: bigint[][], b: bigint[][]) =>
  a.map((r) => b[0].map((_, j) => r.reduce((s, _, k) => s + r[k] * b[k][j], 0n)));

/** The indices of the W that keep the metric of an integer basis B exactly: WᵀGW = G, G = BᵀB, in integers. */
function keptExactly(ws: readonly M[], basis: M): number[] {
  const b = big(basis);
  const g = mulBig(big(transpose(basis)), b);
  return ws.flatMap((w, i) => {
    const wg = mulBig(mulBig(big(transpose(w)), g), big(w));
    return wg.every((r, k) => r.every((x, l) => x === g[k][l])) ? [i] : [];
  });
}

/** The indices into `ops` of the records `residualOperationsOf` kept. */
const indicesOf = <T>(ops: readonly T[], kept: readonly T[]) => kept.map((k) => ops.indexOf(k));

const matrices3 = (key: classes.PointGroupKey) => classes.operations(key).map((op) => op.matrix as unknown as M);

/** a = (1, 0, 0), b = (10⁶, 10⁶, 0) at 45° to a, c = (0, 0, 1): a monoclinic cell, unique axis c. */
const SKEW3: M = [
  [1, 1e6, 0],
  [0, 1e6, 0],
  [0, 0, 1],
];

describe('the metric check does not depend on the basis of the cell', () => {
  it.fails('residualOperationsOf of mmm in a cell with γ = 45°: 1, 2 along c, −1 and m ⊥ c (#311)', () => {
    const ws = matrices3('mmm');
    const expected = keptExactly(ws, SKEW3);
    expect(expected).toHaveLength(4);
    const ops = classes.operations('mmm');
    expect(indicesOf(ops, classes.residualOperationsOf(ops, SKEW3 as unknown as classes.Mat3))).toEqual(expected);
    const mops = magnetic.operations('mmm');
    expect(indicesOf(mops, magnetic.residualOperationsOf(mops, SKEW3 as unknown as magnetic.Mat3))).toEqual(expected);
  });

  it.fails('wyckoffDistances of p2mm in a cell with γ = 45° is refused: the cell is not rectangular (#311)', () => {
    expect(() =>
      plane.wyckoffDistances(
        'p2mm',
        { point: [0.1, 0.2] },
        {
          basis: [
            [1, 1e6],
            [0, 1e6],
          ],
        },
      ),
    ).toThrow(/contradicts the cell restrictions of p2mm/);
  });

  it.fails('the same cell, scaled by 10⁻³, 1 and 10³ and in two other bases, keeps the same operations (#311)', () => {
    const ws = matrices3('mmm');
    const expected = keptExactly(ws, SKEW3);
    const unimodular: M[] = [
      [
        [1, 0, 0],
        [0, 1, 0],
        [0, 0, 1],
      ],
      [
        [1, 2, 0],
        [0, 1, 0],
        [0, 0, 1],
      ],
      [
        [2, 1, 0],
        [1, 1, 0],
        [0, 0, 1],
      ],
    ];
    const inverses: M[] = [
      unimodular[0],
      [
        [1, -2, 0],
        [0, 1, 0],
        [0, 0, 1],
      ],
      [
        [1, -1, 0],
        [-1, 2, 0],
        [0, 0, 1],
      ],
    ];
    unimodular.forEach((u, k) => {
      expect(mul(inverses[k], u)).toEqual(unimodular[0]);
      const ops = ws.map((w) => ({ matrix: mul(mul(inverses[k], w), u) as unknown as classes.Mat3 }));
      for (const s of [1e-3, 1, 1e3]) {
        const basis = mul(SKEW3, u).map((r) => r.map((x) => x * s)) as unknown as classes.Mat3;
        expect(indicesOf(ops, classes.residualOperationsOf(ops, basis)), `U ${k}, scale ${s}`).toEqual(expected);
      }
    });
  });

  it('cells with edges of very different lengths keep the operations of their lattice', () => {
    // A rectangular cell keeps the 4 operations of p4mm with W diagonal; a tetragonal cell the 16 of m-3m that keep c.
    const p4mm = plane.operations('p4mm');
    const rectangular = [
      [1, 0],
      [0, 1e6],
    ];
    const expectedPlane = keptExactly(
      p4mm.map((op) => op.matrix as unknown as M),
      rectangular,
    );
    expect(expectedPlane).toHaveLength(4);
    expect(indicesOf(p4mm, plane.residualOperationsOf(p4mm, rectangular as unknown as plane.Mat2))).toEqual(
      expectedPlane,
    );
    const tetragonal: M = [
      [1, 0, 0],
      [0, 1, 0],
      [0, 0, 1e6],
    ];
    const cubic = classes.operations('m-3m');
    const expected = keptExactly(matrices3('m-3m'), tetragonal);
    expect(expected).toHaveLength(16);
    expect(indicesOf(cubic, classes.residualOperationsOf(cubic, tetragonal as unknown as classes.Mat3))).toEqual(
      expected,
    );
    // A hexagonal cell with c = 10⁸ keeps the 24 operations of 6/mmm: its basis is far from orthonormal,
    // but the rounding of R is not.
    const hexagonal = classes.latticeFromParameters({ a: 1, b: 1, c: 1e8, alpha: 90, beta: 90, gamma: 120 });
    expect(classes.residualOperationsOf(classes.operations('6/mmm'), hexagonal)).toHaveLength(24);
  });

  it.fails('a plane cell with γ = 45°, scaled and in another basis, keeps the same operations of p2mm (#311)', () => {
    const cell: M = [
      [1, 1e6],
      [0, 1e6],
    ];
    const ws = plane.operations('p2mm').map((op) => op.matrix as unknown as M);
    const expected = keptExactly(ws, cell);
    expect(expected).toHaveLength(2);
    for (const [u, uInverse] of [
      [
        [
          [1, 0],
          [0, 1],
        ],
        [
          [1, 0],
          [0, 1],
        ],
      ],
      [
        [
          [2, 1],
          [1, 1],
        ],
        [
          [1, -1],
          [-1, 2],
        ],
      ],
    ] as M[][]) {
      const ops = ws.map((w) => ({ matrix: mul(mul(uInverse, w), u) }));
      for (const s of [1e-3, 1, 1e3]) {
        const basis = mul(cell, u).map((r) => r.map((x) => x * s)) as unknown as plane.Mat2;
        expect(indicesOf(ops, plane.residualOperationsOf(ops, basis)), `scale ${s}`).toEqual(expected);
      }
    }
  });

  // A shear of b = (e·L, L) by e: R of the reflection x ↦ −x has the off-diagonal entry 2e, and the cell keeps the
  // reflection when 2e < tolerance.
  for (const tolerance of [1e-5, 1e-9]) {
    it(`a shear of a square cell just below and above the tolerance ${tolerance}`, () => {
      const mirror = [
        {
          matrix: [
            [-1, 0],
            [0, 1],
          ],
        },
      ];
      for (const e of [0.45 * tolerance, 0.55 * tolerance]) {
        const basis = [
          [1, e],
          [0, 1],
        ] as unknown as plane.Mat2;
        expect(plane.residualOperationsOf(mirror, basis, { tolerance }), `e = ${e}`).toHaveLength(
          e < tolerance / 2 ? 1 : 0,
        );
      }
    });

    it(`a shear of a cell with b 10³ times longer than a, just below the tolerance ${tolerance}`, () => {
      const mirror = [
        {
          matrix: [
            [-1, 0],
            [0, 1],
          ],
        },
      ];
      const e = 0.45 * tolerance;
      const basis = [
        [1, e * 1e3],
        [0, 1e3],
      ] as unknown as plane.Mat2;
      expect(plane.residualOperationsOf(mirror, basis, { tolerance })).toHaveLength(1);
    });

    it.fails(`a shear of a cell with b 10³ times longer than a, just above the tolerance ${tolerance} (#311)`, () => {
      const mirror = [
        {
          matrix: [
            [-1, 0],
            [0, 1],
          ],
        },
      ];
      const e = 0.55 * tolerance;
      const basis = [
        [1, e * 1e3],
        [0, 1e3],
      ] as unknown as plane.Mat2;
      expect(plane.residualOperationsOf(mirror, basis, { tolerance })).toHaveLength(0);
    });
  }

  it.fails(
    'a valid hexagonal cell in a skew basis keeps all 12 operations of p6mm, or is refused where rounding hides it (#311)',
    () => {
      // B = Q·B₀·U: Q a rotation by 0.37 rad, B₀ a hexagonal cell with a = 1.3, U = [[1, N], [0, 1]]·[[1, 0], [1, 1]].
      // The operations U⁻¹WU are isometries of B by construction.
      const q = [
        [Math.cos(0.37), -Math.sin(0.37)],
        [Math.sin(0.37), Math.cos(0.37)],
      ];
      const b0 = [
        [1.3, -0.65],
        [0, (1.3 * Math.sqrt(3)) / 2],
      ];
      // At N = 1000 the rounding of R in so skew a basis exceeds the default tolerance: only a refusal is right.
      for (const n of [10, 100, 1000]) {
        const u = mul(
          [
            [1, n],
            [0, 1],
          ],
          [
            [1, 0],
            [1, 1],
          ],
        );
        const uInverse = mul(
          [
            [1, 0],
            [-1, 1],
          ],
          [
            [1, -n],
            [0, 1],
          ],
        );
        expect(mul(uInverse, u)).toEqual([
          [1, 0],
          [0, 1],
        ]);
        const ops = plane
          .operations('p6mm')
          .map((op) => ({ matrix: mul(mul(uInverse, op.matrix as unknown as M), u) }));
        const basis = mul(mul(q, b0), u) as unknown as plane.Mat2;
        let kept: readonly unknown[] | undefined;
        try {
          kept = plane.residualOperationsOf(ops, basis);
        } catch (error) {
          expect(error, `N = ${n}`).toBeInstanceOf(RangeError);
          expect(n, 'refused only where rounding hides the answer').toBe(1000);
          continue;
        }
        expect(kept, `N = ${n}`).toHaveLength(12);
      }
    },
  );
});

describe('residualOperationsOf refuses a matrix that is no operation of a lattice (det W ≠ ±1)', () => {
  it.fails('a singular W in the plane, in a cell with different edges and in the square cell (#312)', () => {
    for (const basis of [
      [
        [1, 0],
        [0, 1e6],
      ],
      [
        [1, 0],
        [0, 1],
      ],
    ]) {
      expect(() =>
        plane.residualOperationsOf(
          [
            {
              matrix: [
                [0, 0],
                [0, 1],
              ],
            },
          ],
          basis as unknown as plane.Mat2,
        ),
      ).toThrow(/operation 0 has the determinant/);
    }
  });

  it.fails('a W with det 2 in the plane (#312)', () => {
    expect(() =>
      plane.residualOperationsOf(
        [
          {
            matrix: [
              [2, 0],
              [0, 1],
            ],
          },
        ],
        [
          [1, 0],
          [0, 1],
        ],
      ),
    ).toThrow(/operation 0 has the determinant 2/);
  });

  it.fails('a singular W in 3D, both entry points (#312)', () => {
    const w = [
      [0, 0, 0],
      [0, 1, 0],
      [0, 0, 1],
    ] as unknown as classes.Mat3;
    for (const basis of [
      [
        [1, 0, 0],
        [0, 1e6, 0],
        [0, 0, 1e6],
      ],
      [
        [1, 0, 0],
        [0, 1, 0],
        [0, 0, 1],
      ],
    ] as unknown as classes.Mat3[]) {
      expect(() => classes.residualOperationsOf([{ matrix: w }], basis)).toThrow(/operation 0 has the determinant/);
      expect(() => magnetic.residualOperationsOf([{ matrix: w, timeReversal: false }], basis)).toThrow(
        /operation 0 has the determinant/,
      );
    }
  });
});

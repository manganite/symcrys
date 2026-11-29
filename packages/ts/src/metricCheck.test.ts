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
  it('residualOperationsOf of mmm in a cell with γ = 45°: 1, 2 along c, −1 and m ⊥ c (#311)', () => {
    const ws = matrices3('mmm');
    const expected = keptExactly(ws, SKEW3);
    expect(expected).toHaveLength(4);
    const ops = classes.operations('mmm');
    expect(indicesOf(ops, classes.residualOperationsOf(ops, SKEW3 as unknown as classes.Mat3).operations)).toEqual(
      expected,
    );
    const mops = magnetic.operations('mmm');
    expect(indicesOf(mops, magnetic.residualOperationsOf(mops, SKEW3 as unknown as magnetic.Mat3).operations)).toEqual(
      expected,
    );
  });

  it('wyckoffDistances of p2mm in a cell with γ = 45° is refused: the cell is not rectangular (#311)', () => {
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

  it('the same cell, scaled by 10⁻³, 1 and 10³ and in two other bases, keeps the same operations (#311)', () => {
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
        expect(indicesOf(ops, classes.residualOperationsOf(ops, basis).operations), `U ${k}, scale ${s}`).toEqual(
          expected,
        );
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
    expect(indicesOf(p4mm, plane.residualOperationsOf(p4mm, rectangular as unknown as plane.Mat2).operations)).toEqual(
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
    expect(
      indicesOf(cubic, classes.residualOperationsOf(cubic, tetragonal as unknown as classes.Mat3).operations),
    ).toEqual(expected);
    // A hexagonal cell with c = 10⁸ keeps the 24 operations of 6/mmm: its basis is far from orthonormal,
    // but the rounding of R is not.
    const hexagonal = classes.latticeFromParameters({ a: 1, b: 1, c: 1e8, alpha: 90, beta: 90, gamma: 120 });
    expect(classes.residualOperationsOf(classes.operations('6/mmm'), hexagonal).operations).toHaveLength(24);
  });

  it('a plane cell with γ = 45°, scaled and in another basis, keeps the same operations of p2mm (#311)', () => {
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
        expect(indicesOf(ops, plane.residualOperationsOf(ops, basis).operations), `scale ${s}`).toEqual(expected);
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
        expect(plane.residualOperationsOf(mirror, basis, { tolerance }).operations, `e = ${e}`).toHaveLength(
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
      expect(plane.residualOperationsOf(mirror, basis, { tolerance }).operations).toHaveLength(1);
    });

    it(`a shear of a cell with b 10³ times longer than a, just above the tolerance ${tolerance} (#311)`, () => {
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
      expect(plane.residualOperationsOf(mirror, basis, { tolerance }).operations).toHaveLength(0);
    });
  }

  it('a valid hexagonal cell in a skew basis keeps all 12 operations of p6mm (#311)', () => {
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
    // From N ≈ 300 the rounding of R in so skew a basis exceeds the default tolerance; the exact check decides.
    for (const n of [10, 100, 1000, 10000]) {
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
      const ops = plane.operations('p6mm').map((op) => ({ matrix: mul(mul(uInverse, op.matrix as unknown as M), u) }));
      const basis = mul(mul(q, b0), u) as unknown as plane.Mat2;
      const kept = plane.residualOperationsOf(ops, basis).operations;
      expect(kept, `N = ${n}`).toHaveLength(12);
    }
  });
});

describe('the metric check where rounding could hide the answer', () => {
  it('W = −1 and W = 1 keep every metric, also in a basis with nearly parallel columns', () => {
    // A valid cell in a basis whose columns are nearly parallel; ±1 keep every metric exactly.
    const basis = [
      [384.742361823655, 576.4651302504122, 192.44988210888314],
      [-802.9354414977407, -1201.9885099686744, -400.58019248658553],
      [-547.3605442843112, -819.1980899670799, -272.87358639051723],
    ] as unknown as classes.Mat3;
    expect(classes.residualOperationsOf(classes.operations('-1'), basis, { tolerance: 1e-9 }).operations).toHaveLength(
      2,
    );
    expect(
      magnetic.residualOperationsOf(magnetic.operations("-1'"), basis, { tolerance: 1e-9 }).operations,
    ).toHaveLength(2);
  });

  it('wyckoffDistances of p2 takes any basis of its lattice, also a skew one at a small tolerance', () => {
    const q = [
      [Math.cos(0.37), -Math.sin(0.37)],
      [Math.sin(0.37), Math.cos(0.37)],
    ];
    for (const n of [1000, 10000]) {
      const u = mul(
        [
          [1, n],
          [0, 1],
        ],
        [
          [1, 0],
          [3, 1],
        ],
      );
      const basis = mul(
        mul(q, [
          [1.3, 0.2],
          [0, 1.1],
        ]),
        u,
      ) as unknown as plane.Mat2;
      expect(plane.wyckoffDistances('p2', { point: [0.1, 0.2] }, { basis, tolerance: 1e-9 })).toHaveLength(5);
    }
  });

  it('a unimodular W with entries beyond the products a double holds exactly is no refused determinant', () => {
    // U = [[1, N], [0, 1]]·[[1, 0], [1, 1]] with N = 10⁴: U⁻¹WU of p4mm has entries of about 10⁸, products of 10¹⁶.
    const n = 10000;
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
    const ops = plane.operations('p4mm').map((op) => ({ matrix: mul(mul(uInverse, op.matrix as unknown as M), u) }));
    expect(plane.residualOperationsOf(ops, u as unknown as plane.Mat2).operations).toHaveLength(8);
  });

  it('a deviation of exactly the tolerance drops the operation, one ulp below the tolerance keeps it', () => {
    // B = [[1, e], [0, 1]] and W = diag(−1, 1): R = [[−1, 2e], [0, 1]] exactly, the largest entry of
    // RᵀR − 1 is 2e. With e = 2⁻⁴⁰ the rounding of R hides the side of the tolerance 2e; the exact check decides.
    const e = 2 ** -40;
    const mirror = [{ matrix: [[-1, 0], [0, 1]] }]; // prettier-ignore
    const basis = [[1, e], [0, 1]] as unknown as plane.Mat2; // prettier-ignore
    expect(plane.residualOperationsOf(mirror, basis, { tolerance: 2 * e }).operations).toHaveLength(0);
    expect(
      plane.residualOperationsOf(mirror, basis, { tolerance: 2 * e * (1 + Number.EPSILON) }).operations,
    ).toHaveLength(1);
  });

  it('a W within rounding of an integer matrix is that matrix, on either path', () => {
    const near = [{ matrix: [[1, 0], [0, -1 + 1e-12]] }]; // prettier-ignore
    const basis = [[1, 1e-3], [0, 1e3]] as unknown as plane.Mat2; // prettier-ignore
    // R = [[1, −2e/L], [0, −1]] for e = 10⁻³, L = 10³: with the doubles of 10⁻³ and 2·10⁻⁶, 2e/L lies
    // just above the tolerance 2·10⁻⁶ (2.00000000000000004·10⁻⁶ against 1.99999999999999991·10⁻⁶).
    expect(plane.residualOperationsOf(near, basis, { tolerance: 2e-6 }).operations).toHaveLength(0);
    expect(plane.residualOperationsOf(near, basis, { tolerance: 3e-6 }).operations).toHaveLength(1);
  });

  it('cells of latticeFromParameters, also rotated, keep their operations at a tolerance of 10⁻¹⁴', () => {
    const rotation = mul(
      [
        [Math.cos(0.7), -Math.sin(0.7), 0],
        [Math.sin(0.7), Math.cos(0.7), 0],
        [0, 0, 1],
      ],
      [
        [1, 0, 0],
        [0, Math.cos(1.1), -Math.sin(1.1)],
        [0, Math.sin(1.1), Math.cos(1.1)],
      ],
    );
    for (const [key, a, c, gamma, order] of [
      ['m-3m', 1.7, 1.7, 90, 48],
      ['6/mmm', 1.3, 2.1, 120, 24],
    ] as const) {
      const cell = classes.latticeFromParameters({ a, b: a, c, alpha: 90, beta: 90, gamma }) as unknown as M;
      for (const basis of [cell, mul(rotation, cell)]) {
        expect(
          classes.residualOperationsOf(classes.operations(key), basis as unknown as classes.Mat3, { tolerance: 1e-14 })
            .operations,
        ).toHaveLength(order);
      }
    }
  });
});

describe('residualOperationsOf refuses a matrix that is no operation of a lattice (det W ≠ ±1)', () => {
  it('a singular W in the plane, in a cell with different edges and in the square cell (#312)', () => {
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
      expect(
        () =>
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
          ).operations,
      ).toThrow(/operation 0 has the determinant/);
    }
  });

  it('a W with det 2 in the plane (#312)', () => {
    expect(
      () =>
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
        ).operations,
    ).toThrow(/operation 0 has the determinant 2/);
  });

  it('a singular W in 3D, both entry points (#312)', () => {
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
      expect(() => classes.residualOperationsOf([{ matrix: w }], basis).operations).toThrow(
        /operation 0 has the determinant/,
      );
      expect(() => magnetic.residualOperationsOf([{ matrix: w, timeReversal: false }], basis).operations).toThrow(
        /operation 0 has the determinant/,
      );
    }
  });
});

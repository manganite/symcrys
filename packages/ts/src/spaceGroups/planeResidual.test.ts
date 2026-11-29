/**
 * `residualOperationsOf` of the plane (#119): the operations of a list whose matrix W keeps the metric
 * of a cell, WᵀGW = G. Expected values by the definition, R = A·W·A⁻¹ orthogonal (RᵀR − 1 below the
 * tolerance), computed here independently of the library, and by the lattice symmetry the restrictions of ITA Table 2.1.1.1 name (a square cell
 * keeps 4mm, a rectangular one 2mm, an oblique one 2).
 */

import { describe, expect, it } from 'vitest';
import * as plane from '../plane.js';

type M2 = readonly (readonly number[])[];
const cell = (a: number, b: number, gammaDeg: number): M2 => {
  const g = (gammaDeg * Math.PI) / 180;
  return [
    [a, b * Math.cos(g)],
    [0, b * Math.sin(g)],
  ];
};
/** W keeps the metric by the definition: R = A·W·A⁻¹ orthogonal, every entry of RᵀR − 1 below the tolerance. */
function keeps(w: M2, basis: M2, tol = 1e-6): boolean {
  const det = basis[0][0] * basis[1][1] - basis[0][1] * basis[1][0];
  const inv = [
    [basis[1][1] / det, -basis[0][1] / det],
    [-basis[1][0] / det, basis[0][0] / det],
  ];
  const mul = (a: M2, b: M2) => [0, 1].map((i) => [0, 1].map((j) => a[i][0] * b[0][j] + a[i][1] * b[1][j]));
  const r = mul(mul(basis, w), inv);
  const rtr = mul([[r[0][0], r[1][0]], [r[0][1], r[1][1]]], r); // prettier-ignore
  return [0, 1].every((i) => [0, 1].every((j) => Math.abs(rtr[i][j] - (i === j ? 1 : 0)) < tol));
}

describe('residualOperationsOf of the plane', () => {
  const cases: [string, M2, number][] = [
    ['p4mm', cell(3, 3, 90), 8],
    ['p4mm', cell(3, 3.1, 90), 4],
    ['p4mm', cell(3, 3, 91), 4],
    ['p4mm', cell(3, 3.1, 93), 2],
    ['p6mm', cell(2, 2, 120), 12],
    ['p6mm', cell(2, 2.2, 120), 2],
    ['p6mm', cell(2, 2, 118), 4],
    ['c2mm', cell(3, 5, 90), 8],
    ['c2mm', cell(3, 5, 95), 4],
  ];
  for (const [key, basis, count] of cases) {
    it(`${key} in a cell ${basis.map((r) => r.map((x) => x.toFixed(3)).join(' ')).join('; ')}`, () => {
      const ops = plane.operations(key as plane.PlaneGroupKey);
      const kept = plane.residualOperationsOf(ops, basis as plane.Mat2).operations;
      expect(kept).toHaveLength(count);
      // Exactly the operations that keep the metric by the definition, in the order of the list.
      expect(kept).toEqual(ops.filter((op) => keeps(op.matrix, basis)));
      // The operations themselves, not copies; the list frozen.
      expect(kept.every((op) => ops.includes(op))).toBe(true);
      expect(Object.isFrozen(kept)).toBe(true);
    });
  }

  it('takes the tolerance of the metric, per entry of RᵀR − 1 for R = B·W·B⁻¹', () => {
    const ops = plane.operations('p4mm');
    // b longer by δ: the fourfold rotation gives R = [[0, −1/(1+δ)], [1+δ, 0]], RᵀR − 1 = diag((1+δ)² − 1,
    // 1/(1+δ)² − 1), about 2δ: 2·10⁻⁵ for δ = 10⁻⁵, above the default 10⁻⁵.
    const near = cell(1, 1 + 1e-5, 90) as plane.Mat2;
    expect(plane.residualOperationsOf(ops, near).operations).toHaveLength(4);
    expect(plane.residualOperationsOf(ops, near, { tolerance: 1e-4 }).operations).toHaveLength(8);
    // A tolerance up to the bound of the metric, 1, which the bound of operations (0.1) would refuse:
    // b = 1.3 gives 1.3² − 1 = 0.69.
    expect(plane.residualOperationsOf(ops, cell(1, 1.3, 90) as plane.Mat2, { tolerance: 0.8 }).operations).toHaveLength(
      8,
    );
    expect(plane.residualOperationsOf(ops, cell(1, 1.3, 90) as plane.Mat2, { tolerance: 0.6 }).operations).toHaveLength(
      4,
    );
    expect(() => plane.residualOperationsOf(ops, near, { tolerance: 1 }).operations).toThrow(RangeError);
  });

  it('does not depend on the unit of the lengths', () => {
    const ops = plane.operations('p4mm');
    const basis = cell(3, 3.1, 90);
    const scaled = basis.map((r) => r.map((x) => x * 1e6));
    expect(plane.residualOperationsOf(ops, scaled as unknown as plane.Mat2).operations).toEqual(
      plane.residualOperationsOf(ops, basis as plane.Mat2).operations,
    );
  });

  it('refuses a Cartesian matrix and a singular basis', () => {
    expect(
      () =>
        plane.residualOperationsOf(
          [
            {
              matrix: [
                [0.5, -0.866],
                [0.866, 0.5],
              ],
            },
          ],
          cell(1, 1, 120) as plane.Mat2,
        ).operations,
    ).toThrow(RangeError);
    expect(
      () =>
        plane.residualOperationsOf(plane.operations('p2'), [
          [1, 2],
          [1, 2],
        ]).operations,
    ).toThrow(RangeError);
  });
});

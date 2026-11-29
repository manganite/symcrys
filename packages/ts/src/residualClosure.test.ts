/**
 * `residualOperationsOf` refuses a kept set that is not closed under products, in all three entry
 * points: the operations that keep a metric within a tolerance need not form a group, since the
 * tolerance is not transitive. Refused is a product of two kept operations that stands in the list
 * but is dropped; the error names the two and their product.
 *
 * Expected values are derived independently: which W keep the metric is decided exactly in rational
 * arithmetic on the doubles of the basis (`testUtils/exactMetric.ts`), products in integers. By
 * hand for the cubic case: in B = diag(1, b, c) the exchange of x and y has R = B·W·B⁻¹ with
 * RᵀR = diag(b², 1/b², 1), so it keeps the metric within b² − 1; y↔z within c²/b² − 1. Their
 * product permutes x, y, z cyclically, a threefold rotation, with RᵀR = diag(b², c²/b², 1/c²) (or
 * its reverse), within |1/c² − 1|. With b² = 1 + 6·10⁻⁶ and c² = 1 + 12·10⁻⁶ the two exchanges lie
 * below 10⁻⁵, their product above.
 */

import { describe, expect, it } from 'vitest';
import * as classes from './index.js';
import * as magnetic from './magnetic.js';
import * as plane from './plane.js';
import { indexOfMatrix, integerProduct, keepsMetricExactly } from './testUtils/exactMetric.js';

type Op = { readonly matrix: readonly (readonly number[])[]; readonly timeReversal?: boolean };

/** A call of an export with arguments of any type: the tests compare the result before and after the change of its shape. */
const call = (f: unknown, ...args: unknown[]): unknown => (f as (...a: unknown[]) => unknown)(...args);

/** The indices of the list that keep the metric exactly within the tolerance. */
const keptExactly = (list: readonly Op[], basis: number[][], tolerance: number): number[] =>
  list.flatMap((op, i) => (keepsMetricExactly(op.matrix, basis, tolerance) ? [i] : []));

/** A product of two kept operations that stands in the list and is dropped, or undefined. */
function droppedProduct(list: readonly Op[], kept: readonly number[]): [number, number, number] | undefined {
  const keptSet = new Set(kept);
  for (const a of kept)
    for (const b of kept) {
      const m = integerProduct(list[a].matrix, list[b].matrix);
      const t = Boolean(list[a].timeReversal) !== Boolean(list[b].timeReversal);
      const c = list.findIndex((op) => indexOfMatrix([op], m) === 0 && Boolean(op.timeReversal) === t);
      if (c >= 0 && !keptSet.has(c)) return [a, b, c];
    }
  return undefined;
}

/** The refusal names two kept operations whose product stands in the list and is dropped. */
function expectRefusedForAProduct(call: () => unknown, list: readonly Op[], kept: readonly number[]): void {
  let message = '';
  try {
    call();
  } catch (e) {
    expect(e).toBeInstanceOf(RangeError);
    message = (e as Error).message;
  }
  expect(message).toMatch(/not closed under products/);
  expect(message).toMatch(/tolerance/);
  const [a, b, c] = [...message.matchAll(/operations? (\d+)/g)].map((m) => Number(m[1]));
  expect(kept).toContain(a);
  expect(kept).toContain(b);
  expect(kept).not.toContain(c);
  expect(indexOfMatrix([list[c]], integerProduct(list[a].matrix, list[b].matrix))).toBe(0);
  expect(Boolean(list[c].timeReversal)).toBe(Boolean(list[a].timeReversal) !== Boolean(list[b].timeReversal));
}

const cubicCell = (t: number): number[][] => [
  [1, 0, 0],
  [0, Math.sqrt(1 + 0.6 * t), 0],
  [0, 0, Math.sqrt(1 + 1.2 * t)],
];

describe('residualOperationsOf refuses a kept set that is not closed under products (#316)', () => {
  it('m-3m in diag(1, √(1+6e-6), √(1+12e-6)): the exchanges x↔y and y↔z kept, their product, a threefold rotation, dropped (#316)', () => {
    const basis = cubicCell(1e-5);
    for (const [api, list] of [
      [classes, classes.operations('m-3m')],
      [magnetic, magnetic.operations("m-3m1'")],
    ] as unknown as [{ residualOperationsOf: unknown }, readonly Op[]][]) {
      const kept = keptExactly(list, basis, 1e-5);
      expect(droppedProduct(list, kept)).toBeDefined();
      expectRefusedForAProduct(() => call(api.residualOperationsOf, list, basis), list, kept);
    }
  });

  it('p4mm in a = (1, 0), b = (5e-6, 1 + 1e-6): the mirrors kept, their products, the fourfold rotations, dropped (#316)', () => {
    const basis = [
      [1, 5e-6],
      [0, 1 + 1e-6],
    ];
    const list = plane.operations('p4mm') as readonly Op[];
    const kept = keptExactly(list, basis, 1e-5);
    expect(droppedProduct(list, kept)).toBeDefined();
    expectRefusedForAProduct(() => call(plane.residualOperationsOf, list, basis), list, kept);
  });

  it('at tolerances from 1e-6 to 1e-14, below the internal constants: refused exactly where a product is dropped (#316)', () => {
    for (const t of [1e-6, 1e-8, 1e-10, 1e-12, 1e-14]) {
      const list = classes.operations('m-3m') as readonly Op[];
      const basis = cubicCell(t);
      const kept = keptExactly(list, basis, t);
      const residual = () => call(classes.residualOperationsOf, list, basis, { tolerance: t });
      if (droppedProduct(list, kept)) expectRefusedForAProduct(residual, list, kept);
      else expect(() => residual()).not.toThrow();
    }
  });

  it('the product carries time reversal: x↔y and y↔z kept, their product listed only with time reversal is no product of the two', () => {
    const basis = cubicCell(1e-5);
    const m = (matrix: number[][], timeReversal: boolean): Op => ({ matrix, timeReversal });
    const xy = [
      [0, 1, 0],
      [1, 0, 0],
      [0, 0, 1],
    ];
    const yz = [
      [1, 0, 0],
      [0, 0, 1],
      [0, 1, 0],
    ];
    const identity = [
      [1, 0, 0],
      [0, 1, 0],
      [0, 0, 1],
    ];
    const product = integerProduct(xy, yz);
    for (const productReversed of [true, false]) {
      const list = [m(identity, false), m(xy, false), m(yz, false), m(product, productReversed)];
      const kept = keptExactly(list, basis, 1e-5);
      const residual = () => call(magnetic.residualOperationsOf, list, basis);
      if (droppedProduct(list, kept)) expectRefusedForAProduct(residual, list, kept);
      else expect((residual() as { indices: number[] }).indices).toEqual(kept);
      // The product of x↔y and y↔z has no time reversal: listed with it, it is no product of the two.
      expect(droppedProduct(list, kept) !== undefined).toBe(!productReversed);
    }
  });

  it('operations with entries beyond ±1 (m-3m in the basis B·U, W′ = U⁻¹·W·U): refused for the same product', () => {
    const u = [
      [1, 2, 0],
      [0, 1, 0],
      [0, 0, 1],
    ];
    const uInverse = [
      [1, -2, 0],
      [0, 1, 0],
      [0, 0, 1],
    ];
    const basis = integerProduct(cubicCell(1e-5), u);
    const list = classes
      .operations('m-3m')
      .map((op) => ({ matrix: integerProduct(integerProduct(uInverse, op.matrix), u) }));
    expect(list.some((op) => op.matrix.flat().some((x) => Math.abs(x) > 1))).toBe(true);
    const kept = keptExactly(list, basis, 1e-5);
    expect(droppedProduct(list, kept)).toBeDefined();
    expectRefusedForAProduct(() => call(classes.residualOperationsOf, list, basis), list, kept);
  });

  it('a list given again is read again: changed in place between two calls, it is checked as the new list', () => {
    const list: Op[] = [
      { matrix: [[1, 0], [0, 1]] },
      { matrix: [[1, 0], [0, 1]] },
    ]; // prettier-ignore
    call(plane.residualOperationsOf, list, [
      [1, 0],
      [0, 1],
    ]);
    list.length = 0;
    list.push({
      matrix: [
        [1, 0, 0],
        [1, 0, 1],
        [0, 0, 1],
      ],
    });
    expect(() => call(classes.residualOperationsOf, list, cubicCell(0))).toThrow(/determinant 0/);
    const cubic = classes.operations('m-3m').map((op) => ({ matrix: op.matrix }));
    call(classes.residualOperationsOf, cubic, cubicCell(0));
    cubic[1] = {
      matrix: [
        [2, 0, 0],
        [0, 1, 0],
        [0, 0, 1],
      ] as never,
    };
    expect(() => call(classes.residualOperationsOf, cubic, cubicCell(0))).toThrow(/determinant 2/);
  });

  it('a list with every operation many times: the answer of the operations, all copies kept or dropped together', () => {
    const once = classes.operations('m-3m') as readonly Op[];
    const many = Array.from({ length: 50 }, () => once).flat();
    for (const t of [1e-5, 1e-3]) {
      const basis = cubicCell(t > 1e-4 ? 1e-7 : 1e-5).map((r, i) => r.map((x) => x * (i === 2 ? 1 + 3e-3 : 1)));
      const kept = keptExactly(many, basis, t);
      const result = call(classes.residualOperationsOf, many, basis, { tolerance: t }) as { indices: number[] };
      expect(result.indices).toEqual(kept);
    }
  });

  it('a kept set that is closed is given as before: every class and plane group in its reference cell and in a cell distorted once', () => {
    for (const key of classes.POINT_GROUP_KEYS) {
      const list = classes.operations(key) as readonly Op[];
      for (const basis of [
        classes.latticeBasis(key) as unknown as number[][],
        cubicCell(0).map((r, i) => r.map((x) => x * (i === 2 ? 1 + 3e-5 : 1))),
      ]) {
        const kept = keptExactly(list, basis, 1e-5);
        if (droppedProduct(list, kept)) continue;
        const result = call(classes.residualOperationsOf, list, basis);
        const ops = Array.isArray(result) ? result : (result as { operations: readonly Op[] }).operations;
        expect(ops.map((op) => list.indexOf(op as Op))).toEqual(kept);
      }
    }
    // A hexagonal cell keeps every operation of a hexagonal plane group, a square cell those of the others.
    const hexagonal = [
      [1, -0.5],
      [0, Math.sqrt(3) / 2],
    ];
    for (const key of plane.PLANE_GROUP_KEYS) {
      const list = plane.operations(key) as readonly Op[];
      const basis = /^p(3|6)/.test(key)
        ? hexagonal
        : [
            [1, 0],
            [0, 1],
          ];
      const result = call(plane.residualOperationsOf, list, basis);
      const ops = Array.isArray(result) ? result : (result as { operations: readonly Op[] }).operations;
      expect(ops.length).toBe(list.length);
    }
  });
});

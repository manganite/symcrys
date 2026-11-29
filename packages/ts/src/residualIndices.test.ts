/**
 * `residualOperationsOf` gives the indices of the kept operations besides the operations, in all
 * three entry points, so that a caller can filter data of their own in step: `{ operations,
 * indices }`, the indices ascending into the list given, `operations[k]` the caller's record at
 * `indices[k]`. A record needs only the fields the function reads (`matrix`; `timeReversal` in
 * `symcrys/magnetic`); its other fields are kept.
 *
 * Expected values are derived independently: which W keep the metric is decided exactly in rational
 * arithmetic on the doubles of the basis (`testUtils/exactMetric.ts`).
 */

import { describe, expect, it } from 'vitest';
import * as classes from './index.js';
import * as magnetic from './magnetic.js';
import * as plane from './plane.js';
import { keepsMetricExactly } from './testUtils/exactMetric.js';

type Op = { readonly matrix: readonly (readonly number[])[]; readonly timeReversal?: boolean };
type Result = { readonly operations: readonly Op[]; readonly indices: readonly number[] };

/** A call of an export with arguments of any type: the result changes its shape with the change. */
const call = (f: unknown, ...args: unknown[]): unknown => (f as (...a: unknown[]) => unknown)(...args);

const keptExactly = (list: readonly Op[], basis: number[][], tolerance = 1e-5): number[] =>
  list.flatMap((op, i) => (keepsMetricExactly(op.matrix, basis, tolerance) ? [i] : []));

/** The result is the kept records and their indices, ascending, together all of the list with the dropped. */
function expectIndices(result: unknown, list: readonly Op[], kept: readonly number[]): void {
  const { operations, indices } = result as Result;
  expect(indices).toEqual(kept);
  expect(operations.length).toBe(indices.length);
  operations.forEach((op, k) => expect(op).toBe(list[indices[k]]));
  const dropped = list.map((_, i) => i).filter((i) => !indices.includes(i));
  expect([...indices, ...dropped].sort((a, b) => a - b)).toEqual(list.map((_, i) => i));
}

const cells3: number[][][] = [
  [
    [1, 0, 0],
    [0, 1, 0],
    [0, 0, 1],
  ],
  [
    [1, 0, 0],
    [0, 1, 0],
    [0, 0, 1.1],
  ],
  [
    [1, 0.2, 0],
    [0, 1.1, 0],
    [0, 0, 1.3],
  ],
];

describe('residualOperationsOf gives the indices of the kept operations (#317)', () => {
  it.fails('symcrys: the kept records and their indices, for lists of several classes and cells (#317)', () => {
    for (const key of ['m-3m', '4/mmm', 'mmm', '2/m'] as const) {
      const list = classes.operations(key) as readonly Op[];
      for (const basis of cells3) {
        expectIndices(call(classes.residualOperationsOf, list, basis), list, keptExactly(list, basis));
      }
    }
  });

  it.fails('symcrys/magnetic: the same, time reversal kept with each record (#317)', () => {
    for (const key of ["m-3m1'", "4'/m'm'm"] as const) {
      const list = magnetic.operations(key) as readonly Op[];
      for (const basis of cells3) {
        expectIndices(call(magnetic.residualOperationsOf, list, basis), list, keptExactly(list, basis));
      }
    }
  });

  it.fails('symcrys/plane: the same (#317)', () => {
    for (const key of ['p4mm', 'p2mm', 'p6mm'] as const) {
      const list = plane.operations(key) as readonly Op[];
      for (const basis of [
        [
          [1, 0],
          [0, 1],
        ],
        [
          [1, 0],
          [0, 1.2],
        ],
      ]) {
        expectIndices(call(plane.residualOperationsOf, list, basis), list, keptExactly(list, basis));
      }
    }
  });

  it.fails(
    'a record with the fields read and fields of the caller: the records themselves, with their fields (#317)',
    () => {
      const basis = cells3[1];
      const own = classes.operations('4/mmm').map((op, i) => ({ matrix: op.matrix, sample: `s${i}` }));
      expectIndices(call(classes.residualOperationsOf, own, basis), own, keptExactly(own, basis));
      const ownMagnetic = magnetic
        .operations("4'/m'm'm")
        .map((op, i) => ({ matrix: op.matrix, timeReversal: op.timeReversal, sample: `s${i}` }));
      expectIndices(
        call(magnetic.residualOperationsOf, ownMagnetic, basis),
        ownMagnetic,
        keptExactly(ownMagnetic, basis),
      );
      const ownPlane = plane.operations('p4mm').map((op, i) => ({ matrix: op.matrix, sample: `s${i}` }));
      const rectangular = [
        [1, 0],
        [0, 1.2],
      ];
      expectIndices(
        call(plane.residualOperationsOf, ownPlane, rectangular),
        ownPlane,
        keptExactly(ownPlane, rectangular),
      );
    },
  );
});

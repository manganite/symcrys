/**
 * An operation record has the fields of its entry point and no other (#273): matrix and cartesian
 * (timeReversal in symcrys/magnetic, timeReversal: false in symcrys), matrix and translation in the
 * plane; changeOfCoordinates also takes the affine fields (matrix, translation). A key a function
 * does not know is a RangeError that names the key (GUIDE §5, "a wrong input is an error").
 * residualOperationsOf returns the caller's records and keeps their other fields as they are; in the
 * plane it refuses a timeReversal other than false.
 */

import { describe, expect, it } from 'vitest';
import * as classes from './index.js';
import * as magnetic from './magnetic.js';
import * as plane from './plane.js';

type Call = (operations: readonly object[]) => unknown;
const I3 = [
  [1, 0, 0],
  [0, 1, 0],
  [0, 0, 1],
];
const I2 = [
  [1, 0],
  [0, 1],
];

function pointGroupCalls(api: typeof classes | typeof magnetic, timeParity?: 'even'): Record<string, Call> {
  const spec = { rank: 1, kind: 'polar', intrinsic: 'none', ...(timeParity ? { timeParity } : {}) };
  const a = api as unknown as Record<string, (...args: unknown[]) => unknown>;
  return {
    describeOperationsOf: (o) => a.describeOperationsOf(o),
    pointGroupOf: (o) => a.pointGroupOf(o),
    siteSymmetryOf: (o) => a.siteSymmetryOf(o, [0, 0, 1]),
    orbitOf: (o) => a.orbitOf(o, [0, 0, 1]),
    allowedPropertiesOf: (o) => a.allowedPropertiesOf(o),
    allowsPropertyOf: (o) => a.allowsPropertyOf(o, 'pyroelectric'),
    isCentrosymmetricOf: (o) => a.isCentrosymmetricOf(o),
    isEnantiomorphicOf: (o) => a.isEnantiomorphicOf(o),
    tensorFormOf: (o) => a.tensorFormOf(o, spec),
    changeOfCoordinates: (o) => a.changeOfCoordinates({ linearPart: I3 }, { operations: o }),
  };
}

const planeCalls: Record<string, Call> = {
  describeOperationsOf: (o) => (plane.describeOperationsOf as (o: unknown) => unknown)(o),
  pointGroupOf: (o) => (plane.pointGroupOf as (o: unknown) => unknown)(o),
  planeGroupOf: (o) => (plane.planeGroupOf as (o: unknown) => unknown)(o),
  siteSymmetryOf: (o) => (plane.siteSymmetryOf as (o: unknown, s: unknown) => unknown)(o, { point: [0.1, 0.2] }),
  orbitOf: (o) => (plane.orbitOf as (o: unknown, s: unknown) => unknown)(o, { point: [0.1, 0.2] }),
  changeOfCoordinates: (o) =>
    (plane.changeOfCoordinates as (t: unknown, q: unknown) => unknown)({ linearPart: I2 }, { operations: o }),
};

const entryPoints: [string, Record<string, Call>, readonly object[]][] = [
  ['symcrys', pointGroupCalls(classes), classes.operations('4mm')],
  ['symcrys/magnetic', pointGroupCalls(magnetic, 'even'), magnetic.operations("4'mm'")],
  ['symcrys/plane', planeCalls, plane.operations('p4mm')],
];

describe('an operation record refuses a key it does not know (#273)', () => {
  for (const [name, calls, operations] of entryPoints) {
    it(`takes the records of ${name} as they are`, () => {
      for (const call of Object.values(calls)) expect(() => call(operations)).not.toThrow();
    });

    it(`refuses a key it does not know in ${name}`, () => {
      const extra = operations.map((op) => ({ ...op, bogus: 1 }));
      for (const [fn, call] of Object.entries(calls)) {
        expect(() => call(extra), fn).toThrow(RangeError);
        expect(() => call(extra), fn).toThrow(/bogus/);
      }
    });
  }

  it('keeps the other fields of a record in residualOperationsOf', () => {
    const residual: [string, (o: readonly object[]) => readonly object[], readonly object[]][] = [
      ['symcrys', (o) => (classes.residualOperationsOf as (o: unknown, b: unknown) => { operations: readonly object[] })(o, I3).operations, classes.operations('4mm')],
      ['symcrys/magnetic', (o) => (magnetic.residualOperationsOf as (o: unknown, b: unknown) => { operations: readonly object[] })(o, I3).operations, magnetic.operations("4'mm'")],
      ['symcrys/plane', (o) => (plane.residualOperationsOf as (o: unknown, b: unknown) => { operations: readonly object[] })(o, I2).operations, plane.operations('p4mm')],
    ]; // prettier-ignore
    for (const [name, call, operations] of residual) {
      const tagged = operations.map((op, index) => ({ ...op, index }));
      const kept = call(tagged);
      expect(kept.length, name).toBe(operations.length);
      kept.forEach((op, i) => expect((op as { index: number }).index, name).toBe(i));
    }
  });

  // A matrix in place of a record is not read as a record with the fields "0", "1", "2": the checks
  // of the shape name what a record needs, as before the fields were checked.
  const cartesianMessage = 'Operation 0 has no Cartesian matrix (field cartesian, a 3×3 array of numbers)';
  const bare: [string, Record<string, Call>, readonly (readonly number[])[][]][] = [
    ['symcrys', pointGroupCalls(classes), classes.operations('4mm').map((op) => op.cartesian.map((row) => [...row]))],
    ['symcrys/magnetic', pointGroupCalls(magnetic, 'even'), magnetic.operations("4'mm'").map((op) => op.cartesian.map((row) => [...row]))],
  ]; // prettier-ignore
  for (const [name, calls, matrices] of bare) {
    it(`names the missing field cartesian for bare matrices in ${name}`, () => {
      for (const [fn, call] of Object.entries(calls)) {
        const message =
          fn === 'changeOfCoordinates'
            ? `changeOfCoordinates: operation 0 is a record { matrix, translation }, not ${JSON.stringify(matrices[0])}`
            : cartesianMessage;
        expect(() => call(matrices), fn).toThrow(new RangeError(message));
      }
    });
  }

  it('names the missing field cartesian for bare matrices in siteSymmetryOf and orbitOf of symcrys/magnetic', () => {
    // These two read a record without timeReversal as one without time reversal, so a bare matrix
    // could pass for one if the fields were not named.
    const matrices = magnetic.operations("4'mm'").map((op) => op.cartesian);
    expect(() => magnetic.siteSymmetryOf(matrices as never, [0, 0, 1])).toThrow(new RangeError(cartesianMessage));
    expect(() => magnetic.orbitOf(matrices as never, [0, 0, 1])).toThrow(new RangeError(cartesianMessage));
  });

  it('names the shape of an operation of the plane for bare matrices W', () => {
    const matrices = plane.operations('p4mm').map((op) => op.matrix.map((row) => [...row]));
    const shape = 'Not an operation of the plane { matrix (2 × 2), translation (2) }: [[1,0],[0,1]]';
    for (const [fn, call] of Object.entries(planeCalls)) {
      const message =
        fn === 'changeOfCoordinates'
          ? 'changeOfCoordinates: operation 0 is a record { matrix, translation }, not [[1,0],[0,1]]'
          : shape;
      expect(() => call(matrices), fn).toThrow(new RangeError(message));
    }
  });

  it('takes timeReversal: false in symcrys', () => {
    const records = classes.operations('4mm').map((op) => ({ ...op, timeReversal: false }));
    for (const call of Object.values(pointGroupCalls(classes))) expect(() => call(records)).not.toThrow();
  });

  it('refuses timeReversal in the plane, which has no time reversal', () => {
    for (const timeReversal of [true, false]) {
      const records = plane.operations('p4mm').map((op) => ({ ...op, timeReversal }));
      for (const [fn, call] of Object.entries(planeCalls)) {
        expect(() => call(records), fn).toThrow(RangeError);
        expect(() => call(records), fn).toThrow(/timeReversal/);
      }
    }
  });
});

describe('residualOperationsOf of the plane and time reversal (#233)', () => {
  const I2 = [
    [1, 0],
    [0, 1],
  ];
  const call = (records: readonly object[]) =>
    (plane.residualOperationsOf as (o: unknown, b: unknown) => unknown)(records, I2);

  // The plane has no time reversal: an operation that carries it is refused, as in symcrys, where
  // timeReversal is false or absent. Also an operation that the basis drops is checked.
  it('refuses timeReversal other than false (#233)', () => {
    const operations = plane.operations('p4mm');
    for (const value of [true, 1, 'yes', null]) {
      const records = operations.map((op) => ({ ...op, timeReversal: value }));
      expect(() => call(records), String(value)).toThrow(RangeError);
      expect(() => call(records), String(value)).toThrow(/timeReversal|time reversal/);
    }
    const rectangular = [
      [1, 0],
      [0, 2],
    ];
    const keep = (records: readonly object[]) =>
      (plane.residualOperationsOf as (o: unknown, b: unknown) => { operations: readonly object[] })(
        records,
        rectangular,
      ).operations;
    const kept = keep(operations);
    const dropped = operations.findIndex((op) => !kept.includes(op));
    expect(dropped).toBeGreaterThanOrEqual(0);
    const records = operations.map((op, i) => (i === dropped ? { ...op, timeReversal: true } : op));
    expect(() => keep(records)).toThrow(RangeError);
  });

  it('keeps timeReversal: false or undefined and other fields', () => {
    for (const value of [false, undefined]) {
      const records = plane.operations('p4mm').map((op, index) => ({ ...op, timeReversal: value, index }));
      expect((call(records) as { operations: unknown }).operations, String(value)).toEqual(records);
    }
  });
});

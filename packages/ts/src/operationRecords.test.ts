/**
 * An operation record has the fields of its entry point and no other (#273): matrix and cartesian
 * (timeReversal in symcrys/magnetic, timeReversal: false in symcrys), matrix and translation in the
 * plane; changeOfCoordinates also takes the affine fields (matrix, translation). A key a function
 * does not know is a RangeError that names the key (GUIDE §5, "a wrong input is an error").
 * residualOperationsOf returns the caller's records and keeps their other fields as they are.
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

    it.fails(`refuses a key it does not know in ${name} (#273)`, () => {
      const extra = operations.map((op) => ({ ...op, bogus: 1 }));
      for (const [fn, call] of Object.entries(calls)) {
        expect(() => call(extra), fn).toThrow(RangeError);
        expect(() => call(extra), fn).toThrow(/bogus/);
      }
    });
  }

  it('keeps the other fields of a record in residualOperationsOf', () => {
    const residual: [string, (o: readonly object[]) => readonly object[], readonly object[]][] = [
      ['symcrys', (o) => (classes.residualOperationsOf as (o: unknown, b: unknown) => readonly object[])(o, I3), classes.operations('4mm')],
      ['symcrys/magnetic', (o) => (magnetic.residualOperationsOf as (o: unknown, b: unknown) => readonly object[])(o, I3), magnetic.operations("4'mm'")],
      ['symcrys/plane', (o) => (plane.residualOperationsOf as (o: unknown, b: unknown) => readonly object[])(o, I2), plane.operations('p4mm')],
    ]; // prettier-ignore
    for (const [name, call, operations] of residual) {
      const tagged = operations.map((op, index) => ({ ...op, index }));
      const kept = call(tagged);
      expect(kept.length, name).toBe(operations.length);
      kept.forEach((op, i) => expect((op as { index: number }).index, name).toBe(i));
    }
  });

  it('takes timeReversal: false in symcrys', () => {
    const records = classes.operations('4mm').map((op) => ({ ...op, timeReversal: false }));
    for (const call of Object.values(pointGroupCalls(classes))) expect(() => call(records)).not.toThrow();
  });

  it.fails('refuses timeReversal in the plane, which has no time reversal (#273)', () => {
    for (const timeReversal of [true, false]) {
      const records = plane.operations('p4mm').map((op) => ({ ...op, timeReversal }));
      for (const [fn, call] of Object.entries(planeCalls)) {
        expect(() => call(records), fn).toThrow(RangeError);
        expect(() => call(records), fn).toThrow(/timeReversal/);
      }
    }
  });
});

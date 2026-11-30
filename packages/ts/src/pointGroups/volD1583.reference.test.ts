/**
 * The magnetic point groups against ITC Vol. D (2013) Table 1.5.8.3 (p. 142), which lists all 122 by
 * their Hermann–Mauguin symbols (fixture class (a), printed): every printed symbol names one group
 * and the 122 symbols name the 122 groups; each group contains the inversions its row prints (−1,
 * 1′, −1′) and no others; and it allows exactly the terms of the thermodynamic potential its row
 * prints, read as the named tensor properties as § 1.5.8.2 (p. 142) describes them: E pyroelectric
 * and H ferromagnetic ("spontaneous electric polarization (E) or spontaneous magnetization (H)"),
 * EH magnetoelectric ("the linear magnetoelectric effect"), EHH piezoelectric and HEE
 * piezomagnetic ("Symmetry imposes on β_ijk the same restrictions as on the piezoelectric tensor and
 * on γ_ijk the same restrictions as on the piezomagnetic tensor").
 */

import { describe, expect, it } from 'vitest';
import * as magnetic from '../magnetic.js';
import { expectHeader, readReference, tableRows } from '../testUtils/references.js';

const rows = tableRows(readReference('itc/vol-d-table-1.5.8.3.md'));
const list = (cell: string): string[] =>
  cell
    .split(',')
    .map((s) => s.trim())
    .filter((s) => s !== '');

const TERMS: Readonly<Record<string, magnetic.TensorPropertyName>> = {
  E: 'pyroelectric',
  H: 'ferromagnetic',
  EH: 'magnetoelectric',
  EHH: 'piezoelectric',
  HEE: 'piezomagnetic',
};

/** The inversions a group contains: −1 without, 1′ and −1′ with time reversal. */
function inversions(key: magnetic.PointGroupKey): string[] {
  const found: string[] = [];
  for (const op of magnetic.operations(key)) {
    const m = op.matrix;
    const diagonal = m.every((row, i) => row.every((x, j) => (i === j ? Math.abs(x) === 1 : x === 0)));
    if (!diagonal || m[0][0] !== m[1][1] || m[1][1] !== m[2][2]) continue;
    const identity = m[0][0] === 1;
    if (identity && op.timeReversal) found.push("1'");
    if (!identity) found.push(op.timeReversal ? "-1'" : '-1');
  }
  return found.sort();
}

describe('ITC Vol. D Table 1.5.8.3: the 122 magnetic point groups by magnetoelectric type', () => {
  it('has the printed columns, 19 types and row counts that add up to the printed sums', () => {
    expectHeader(rows, ['Type', 'Inversions', 'Terms', 'Groups', 'Number']);
    const body = rows.slice(1);
    expect(body.map((r) => r[0])).toEqual(Array.from({ length: 19 }, (_, i) => String(i + 1)));
    const counts = body.map((r) => Number(r[4]));
    body.forEach((r, i) => expect(list(r[3]), `type ${r[0]}`).toHaveLength(counts[i]));
    const sum = (from: number, to: number) => counts.slice(from - 1, to).reduce((a, b) => a + b, 0);
    expect([sum(1, 4), sum(4, 7), sum(10, 11), sum(12, 13), sum(14, 15), sum(16, 19)]).toEqual([
      31, 31, 19, 11, 11, 16,
    ]);
    expect([sum(1, 7), sum(8, 19), sum(1, 19)]).toEqual([49, 73, 122]);
    // The counts the text of p. 142 states: 32 groups containing 1′ (types 1, 13, 17, 19), 58
    // allowing the linear effect EH, 21 of types 7, 14 and 15.
    const where = (test: (r: string[]) => boolean) => body.filter(test).reduce((a, r) => a + Number(r[4]), 0);
    expect(where((r) => list(r[1]).includes("1'"))).toBe(32);
    expect(where((r) => r[2].split(' ').includes('EH'))).toBe(58);
    expect(where((r) => ['7', '14', '15'].includes(r[0]))).toBe(21);
  });

  it('reads every printed symbol as one group, the 122 groups once each', () => {
    const keys = rows.slice(1).flatMap((r) =>
      list(r[3]).map((s) => {
        const key = magnetic.findPointGroup(s)?.key;
        expect(key, s).toBeDefined();
        return key;
      }),
    );
    expect(new Set(keys).size).toBe(122);
  });

  it('each group contains the printed inversions and no others', () => {
    for (const [type, printed, , groups] of rows.slice(1)) {
      for (const s of list(groups)) {
        const key = magnetic.findPointGroup(s)!.key;
        expect(inversions(key), `${s} (type ${type})`).toEqual(list(printed).sort());
      }
    }
  });

  it('each group allows exactly the printed terms, as tensor properties', () => {
    for (const [type, , terms, groups] of rows.slice(1)) {
      const printed = new Set(terms.split(' ').filter((t) => t !== ''));
      for (const s of list(groups)) {
        const key = magnetic.findPointGroup(s)!.key;
        for (const [term, property] of Object.entries(TERMS)) {
          expect(magnetic.allowsProperty(key, property), `${s} (type ${type}) ${term}`).toBe(printed.has(term));
        }
      }
    }
  });
});

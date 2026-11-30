/**
 * The magnetic point groups against ITC Vol. D (2013) Table 1.5.8.3 (p. 142), which lists all 122 by
 * their Hermann–Mauguin symbols, and Table 1.5.2.1 (p. 110), which compares the notations for the
 * class 422 (fixture class (a), printed): every printed symbol names one group and the 122 symbols
 * name the 122 groups; each group contains the inversions its row prints (−1, 1′, −1′) and no
 * others; and it allows exactly the terms of the thermodynamic potential its row prints, read as the
 * named tensor properties (§ 1.5.8.2, p. 142): E pyroelectric, H ferromagnetic, EH magnetoelectric,
 * EHH piezoelectric (β_ijk has "the same restrictions as … the piezoelectric tensor"), HEE
 * piezomagnetic (γ_ijk "the same restrictions as … the piezomagnetic tensor").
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

describe('ITC Vol. D Table 1.5.2.1: the notations of the class 422', () => {
  const rows1521 = tableRows(readReference('itc/vol-d-table-1.5.2.1.md'));

  it('names each group by its Hermann–Mauguin symbol, with the printed Schoenflies symbol', () => {
    expectHeader(rows1521, ['Schoenflies', 'Hermann–Mauguin', 'Shubnikov (prime)', 'Shubnikov (underline)']);
    for (const [schoenflies, hm] of rows1521.slice(1)) {
      const key = magnetic.findPointGroup(hm)?.key;
      expect(key, hm).toBe(hm);
      expect(magnetic.symbol(key!, { form: 'schoenflies' }), hm).toBe(schoenflies);
    }
  });

  it('writes the printed Shubnikov symbols of the class and its black-and-white groups', () => {
    // The grey group is printed `4:21̲`, without the centred dot of symcrys's rule (#347).
    for (const [, hm, , underline] of rows1521.slice(1).filter((r) => !r[1].endsWith("1'"))) {
      const printed = underline.replace(/_(.)/g, '$1̲');
      expect(magnetic.symbol(hm as magnetic.PointGroupKey, { form: 'shubnikov' }), hm).toBe(printed);
    }
  });
});

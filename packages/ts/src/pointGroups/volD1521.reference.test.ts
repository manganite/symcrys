/**
 * The notations of the class 422 against ITC Vol. D (2013) Table 1.5.2.1 (p. 110; fixture class (a),
 * printed): each Hermann–Mauguin symbol names its group, with the printed Schoenflies symbol, and the
 * Shubnikov symbols are written as printed, with the underline for time reversal; the column with
 * the prime writes the same symbol with a prime in place of each underline. The grey group differs
 * from print by the centred dot, and only by it: symcrys writes it as Shubnikov & Belov (1964) do
 * (docs/conventions.md, "Symbols").
 */

import { describe, expect, it } from 'vitest';
import * as magnetic from '../magnetic.js';
import { expectHeader, readReference, tableRows } from '../testUtils/references.js';

const rows = tableRows(readReference('itc/vol-d-table-1.5.2.1.md'));

/** The transcription's notation as print shows it: `_` before a character is its underline. */
const asPrinted = (t: string) => t.replace(/_(.)/g, '$1\u0332');

describe('ITC Vol. D Table 1.5.2.1: the notations of the class 422', () => {
  it('names each group by its Hermann–Mauguin symbol, with the printed Schoenflies symbol', () => {
    expectHeader(rows, ['Schoenflies', 'Hermann–Mauguin', 'Shubnikov (prime)', 'Shubnikov (underline)']);
    expect(rows.slice(1)).toHaveLength(4);
    for (const [schoenflies, hm] of rows.slice(1)) {
      const key = magnetic.findPointGroup(hm)?.key;
      expect(key, hm).toBe(hm);
      expect(magnetic.symbol(key!, { form: 'schoenflies' }), hm).toBe(schoenflies);
    }
  });

  it('writes the printed Shubnikov symbols, the grey group with the centred dot of the rule', () => {
    for (const [, hm, prime, underline] of rows.slice(1)) {
      // The two printed columns say the same: a prime where the other has an underline.
      expect(underline.replace(/_(.)/g, "$1'"), hm).toBe(prime);
      const written = magnetic.symbol(hm as magnetic.PointGroupKey, { form: 'shubnikov' });
      const expected = asPrinted(underline);
      if (hm.endsWith("1'")) {
        expect(written, hm).not.toBe(expected);
        expect(written.replace('\u00b7', ''), hm).toBe(expected);
      } else {
        expect(written, hm).toBe(expected);
      }
    }
  });
});

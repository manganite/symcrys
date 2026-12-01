/**
 * The plane-group symbols of International Tables (1952) against print (fixture class (a)): ITA
 * 2016 Table 2.1.3.2 and item (i) of § 2.1.3.4 (p. 152), re-parsed from
 * references/itc/vol-a-table-2.1.3.2.md. Each printed 1952 symbol of the table is read as the
 * plane group of the present edition, which writes the present symbol and has the printed number;
 * the two changes the text names are written as the present edition writes them.
 */

import { describe, expect, it } from 'vitest';
import * as plane from './plane.js';
import { readReference, section, tableRows } from './testUtils/references.js';

const FILE = readReference('itc/vol-a-table-2.1.3.2.md');

describe('ITA Table 2.1.3.2 (p. 152): the short symbols of IT (1952)', () => {
  const rows = tableRows(section(FILE, '## Table 2.1.3.2')).slice(1);

  it('lists seven plane groups', () => {
    expect(rows.map((r) => r[0])).toEqual(['6', '7', '8', '9', '11', '12', '17']);
  });

  for (const [no, old, present] of rows) {
    it(`${old} is No. ${no}, ${present}`, () => {
      const found = plane.findPlaneGroup(old);
      expect(found).toEqual({ key: present, setting: 1 });
      expect(plane.symbol(found!.key)).toBe(present);
      expect(plane.planeGroup(found!.key).number).toBe(Number(no));
    });
  }
});

describe('ITA § 2.1.3.4 (i) (p. 152): the further changes named in the text', () => {
  const rows = tableRows(section(FILE, '## Further changes')).slice(1);

  it('names two', () => {
    expect(rows.map((r) => r[2])).toEqual(['2mm', 'p2']);
  });

  it('the point group with two perpendicular mirror lines is 2mm', () => {
    expect(plane.isPointGroupKey(rows[0][2])).toBe(true);
    expect(plane.findPointGroup(rows[0][2])).toEqual({ key: '2mm', setting: 1 });
  });

  it('the full symbol of plane group No. 2 is p2, without the entries 1', () => {
    expect(plane.symbol('p2', { form: 'full' }).replace(/\s/g, '')).toBe(rows[1][2]);
    expect(plane.planeGroup('p2').number).toBe(2);
  });
});

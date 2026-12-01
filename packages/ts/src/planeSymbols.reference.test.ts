/**
 * The plane-group symbols of International Tables (1952) against print (fixture class (a)): ITA
 * 2016 § 2.1.3.4, "Changes in Hermann–Mauguin space-group symbols as compared with the 1952 and
 * 1935 editions", item (i), and Table 2.1.3.2 (p. 152), re-parsed from
 * references/itc/vol-a-table-2.1.3.2.md. Each printed 1952 short symbol of the table is read as
 * the plane group of the present edition, whose short symbol is the printed one and equals its
 * full symbol, with the printed number. The two further changes the text names are written as the
 * present edition writes them; their 1952 spellings, a point-group symbol and a full symbol, are
 * not among the 1952 short symbols that `findPlaneGroup` reads, and name no group.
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
    it(`${old} is No. ${no}, ${present}, its full symbol`, () => {
      const found = plane.findPlaneGroup(old);
      expect(found).toEqual({ key: present, setting: 1 });
      expect(plane.symbol(found!.key)).toBe(present);
      expect(plane.symbol(found!.key, { form: 'full' }).replace(/\s/g, '')).toBe(present);
      expect(plane.planeGroup(found!.key).number).toBe(Number(no));
    });
  }
});

describe('ITA § 2.1.3.4, item (i) (p. 152): the further changes named in the text', () => {
  const rows = tableRows(section(FILE, '## Further changes')).slice(1);
  const [pointGroup, fullSymbol] = rows;

  it('names a point group and the full symbol of a plane group', () => {
    expect(rows).toHaveLength(2);
    expect(pointGroup[0]).toMatch(/point group with two mutually perpendicular mirror lines/);
    expect(fullSymbol[0]).toMatch(/^plane group No\. \d+, full symbol$/);
  });

  it('the point group with two perpendicular mirror lines is the present symbol; the 1952 one names none', () => {
    expect(plane.isPointGroupKey(pointGroup[2])).toBe(true);
    expect(plane.findPointGroup(pointGroup[2])).toEqual({ key: pointGroup[2], setting: 1 });
    expect(plane.findPointGroup(pointGroup[1])).toBeUndefined();
  });

  it('the full symbol of the printed plane group is the present one; the 1952 one names none', () => {
    const no = Number(/No\. (\d+)/.exec(fullSymbol[0])![1]);
    const key = plane.PLANE_GROUP_KEYS.find((k) => plane.planeGroup(k).number === no)!;
    expect(plane.symbol(key, { form: 'full' }).replace(/\s/g, '')).toBe(fullSymbol[2]);
    expect(plane.findPlaneGroup(fullSymbol[1])).toBeUndefined();
  });
});

/**
 * The settings of the classes and black-and-white groups against print (fixture class (a)): the
 * inventory of the orientations ITC prints, references/itc/orientations.md ("Printed
 * occurrences"; ITC Vol. D 2013 and ITA 2016, pages in the file). Every printed orientation is a
 * further setting of its group, and every further setting with hexagonal or orthogonal axes is
 * printed somewhere (GUIDE.md, "ITC as the standard": an orientation is a setting if ITC prints the
 * symbol of the group in it). The settings with rhombohedral axes are those of ITA Table 3.2.3.2
 * (checked with the Wyckoff positions) and of the classes they belong to.
 *
 * An orientation is compared as a group, not as text: its full symbol is read along the Cartesian
 * directions the file names (ITC Vol. D § 1.5.7.1, p. 134: x, y, z; z, x, y; z, x, xy, the third
 * tetragonal one the [110] of ITA Table 2.1.3.1, p. 151) with the independent algebra of testUtils,
 * and must give the operations of exactly one setting, time reversal included; the full symbol
 * symcrys writes for that setting has the positions of the printed one.
 */

import { describe, expect, it } from 'vitest';
import * as magnetic from '../magnetic.js';
import { groupOfSymbol, hmTokens } from '../testUtils/hermannMauguin.js';
import { sameGroup, type RefOp } from '../testUtils/independentGroups.js';
import { readReference, section, tableRows } from '../testUtils/references.js';

const text = readReference('itc/orientations.md');
const rows = tableRows(section(text, '## Printed occurrences')).slice(1);

const [X, Y, Z] = [
  [1, 0, 0],
  [0, 1, 0],
  [0, 0, 1],
];
/** The directions of the positions of a full symbol, as the head note of orientations.md reads them. */
const ALONG: Readonly<Record<string, number[][]>> = {
  monoclinic: [X, Y, Z],
  orthorhombic: [X, Y, Z],
  tetragonal: [Z, X, [1, 1, 0]],
  trigonal: [Z, X, Y],
  hexagonal: [Z, X, Y],
};

/** The group a printed orientation names: its full symbol read along the directions of its system. */
function printedGroup(group: magnetic.PointGroupKey, full: string): RefOp[] {
  const along = ALONG[magnetic.pointGroup(group).crystalSystem];
  expect(along, `${group}: no directions for its system`).toBeDefined();
  return groupOfSymbol(full, along);
}

/** The further settings of a group whose operations are the printed orientation. */
function settingsOf(group: magnetic.PointGroupKey, full: string): magnetic.Setting[] {
  const printed = printedGroup(group, full);
  return magnetic.settings(group).filter((s) => sameGroup(printed, magnetic.operations(group, { setting: s.index })));
}

describe('ITC: the orientations printed outside the standard one', () => {
  it('has the printed occurrences, each of a group symcrys knows', () => {
    expect(rows.length).toBeGreaterThan(100);
    for (const [group] of rows) expect(magnetic.isPointGroupKey(group), group).toBe(true);
  });

  it('every printed orientation is the group of exactly one further setting of its group', () => {
    for (const [group, printed, full] of rows) {
      const found = settingsOf(group as magnetic.PointGroupKey, full);
      expect(
        found.map((s) => s.index),
        `${group}: ${printed} (${full})`,
      ).toHaveLength(1);
      expect(found[0].isDefault, `${group}: ${full} is the default`).toBe(false);
      expect(hmTokens(found[0].fullSymbol), `${group}: ${printed} (${full})`).toEqual(hmTokens(full));
    }
  });

  it('every further setting of a class or black-and-white group without rhombohedral axes is printed', () => {
    const printed = new Set<string>();
    for (const [group, , full] of rows) {
      for (const s of settingsOf(group as magnetic.PointGroupKey, full)) printed.add(`${group}|${s.index}`);
    }
    for (const key of magnetic.POINT_GROUP_KEYS) {
      if (magnetic.pointGroup(key).type === 'II') continue;
      for (const s of magnetic.settings(key)) {
        if (s.isDefault || s.axes === 'rhombohedral') continue;
        expect(printed.has(`${key}|${s.index}`), `${key} setting ${s.index}: ${s.fullSymbol}`).toBe(true);
      }
    }
  });
});

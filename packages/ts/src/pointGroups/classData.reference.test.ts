/**
 * The exact ITC class data (classData.ts) against print (fixture class (a)): ITA (6th ed.) Table
 * 3.2.3.2, pp. 745–769, re-parsed from references/itc/. For each of the 45 entries, the operations built from ITA's selected generators are the printed general
 * position, as integer matrices in the conventional basis and in the printed order; the symbols
 * computed from them (classSymbols.ts) and the crystal system and Schoenflies symbol are those of
 * the headline. The computed symbols of all 50 settings, the five that ITA does not list
 * included, are those of itcSettings.fixtures.json (fixture classes (a) and (b)).
 */

import { describe, expect, it } from 'vitest';
import { hmTokens } from '../testUtils/hermannMauguin.js';
import { ITC_SETTINGS } from '../testUtils/itcSettings.js';
import { expectHeader, readReference, tableRows, sameAxes } from '../testUtils/references.js';
import { CLASSES, settingLatticeOperations } from './classData.js';
import { classSettingSymbols } from './classSymbols.js';

const headlineRows = tableRows(readReference('itc/vol-a-table-3.2.3.2-headlines.md'));
expectHeader(headlineRows, ['System', 'Short', 'Full', 'Schoenflies', 'Axes', 'Page']);
const positionRows = tableRows(readReference('itc/vol-a-table-3.2.3.2-general-positions.md'));
expectHeader(positionRows, ['Short', 'Axes', 'Page', 'Multiplicity', 'General position']);

/** One printed coordinate, e.g. `-x+y`, as a row of W: the coefficients of x, y, z. */
function coefficients(expr: string): number[] {
  const row = [0, 0, 0];
  const terms = expr.match(/[+-]?[xyz]/g) ?? [];
  if (!expr || terms.join('').replace(/^\+/, '') !== expr) throw new Error(`Unreadable coordinate: ${expr}`);
  for (const t of terms) row['xyz'.indexOf(t.slice(-1))] += t.startsWith('-') ? -1 : 1;
  return row;
}

/** A printed triplet as the integer matrix W. */
const matrixOf = (triplet: string): number[][] => triplet.split(',').map(coefficients);

/** The setting of the class data that an entry names: its short symbol, and its unique axis if monoclinic. */
function settingOf(short: string, axes: string) {
  const axis = /^unique axis (b|c)$/.exec(axes)?.[1];
  return CLASSES.flatMap((c) =>
    c.settings
      .filter(
        (s) =>
          classSettingSymbols(c.key, s.index).short === short &&
          (axis === undefined || s.uniqueAxis === axis) &&
          sameAxes(axes, s),
      )
      .map((s) => ({ c, s })),
  );
}

describe('ITA Table 3.2.3.2 against the exact class data', () => {
  const entries = positionRows.slice(1);

  it('names every setting of the class data once, except 2mm, m2m and unique axis a, which ITA does not list', () => {
    const named = entries.flatMap((r) => settingOf(r[0], r[1]).map(({ c, s }) => `${c.key}#${s.index}`));
    const all = CLASSES.flatMap((c) => c.settings.filter((s) => !s.from).map((s) => `${c.key}#${s.index}`));
    expect(named.sort()).toEqual(all.sort());
  });

  it.each(entries.map((r) => [`${r[0]} ${r[1]}`.trim(), r] as const))(
    '%s: the printed general position, in printed order',
    (_, r) => {
      const [{ c, s }] = settingOf(r[0], r[1]);
      expect(settingLatticeOperations(c.key, s.index).map((w) => w.map((row) => [...row]))).toEqual(
        r[4].split(/\s+/).map(matrixOf),
      );
    },
  );

  it.each(headlineRows.slice(1).map((h) => [`${h[1]} ${h[4]}`.trim(), h] as const))(
    '%s: symbols, crystal system and Schoenflies symbol of the headline',
    (_, h) => {
      const matches = settingOf(h[1], h[4]);
      expect(matches).toHaveLength(1);
      const [{ c, s }] = matches;
      expect(c.crystalSystem).toBe(h[0].toLowerCase());
      expect(c.schoenflies).toBe(h[3]);
      // The table prints a full symbol only where it differs from the short one, and none for the monoclinic classes.
      const { short, full } = classSettingSymbols(c.key, s.index);
      if (h[2]) expect(full).toBe(h[2]);
      else if (c.crystalSystem !== 'monoclinic') expect(full.replace(/ /g, '')).toBe(short);
    },
  );
});

describe('the computed symbols of the 50 settings against itcSettings.fixtures.json', () => {
  it('has the classes of the class data', () => {
    expect(Object.keys(ITC_SETTINGS).sort()).toEqual(CLASSES.map((c) => c.key).sort());
  });

  // The fixture lists the settings of a class in the order of their index (docs/conventions.md, "Settings").
  const entries = CLASSES.flatMap((c) =>
    c.settings.map((s, i) => [`${c.key} #${s.index}`, c, s, ITC_SETTINGS[c.key][i]] as const),
  );

  it.each(CLASSES.map((c) => [c.key, c] as const))('%s: one fixture entry per setting', (key, c) => {
    expect(ITC_SETTINGS[key]).toHaveLength(c.settings.length);
  });

  it.each(entries)('%s: the setting of the fixture entry, its short and its full symbol', (_, c, s, f) => {
    expect(s.uniqueAxis).toBe(f.uniqueAxis);
    expect(s.axes === 'rhombohedral').toBe(f.rhombohedral === true);
    expect(s.isDefault).toBe(f.standard);
    const { short, full } = classSettingSymbols(c.key, s.index);
    expect(short).toBe(f.short);
    // Positions separated by single spaces, however the source writes them (`321`, `3 2 1`).
    expect(full).toBe(hmTokens(f.full).join(' '));
  });
});

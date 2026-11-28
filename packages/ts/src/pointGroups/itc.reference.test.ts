/**
 * ITC convention against its print sources (fixture class (b), calibrated against (a)).
 *
 * The expected ITC operations of every setting are derived independently of the library: the ITC
 * symbols of the setting (itcSettings.fixtures.json, each printed one checked against the headlines
 * of ITA Table 3.2.3.2, references/itc/vol-a-table-3.2.3.2-headlines.md) are read position by
 * position along the symmetry directions of ITA Table 2.1.3.1
 * (references/itc/vol-a-table-2.1.3.1.md), converted to Cartesian with the frame of symcrys
 * (x ∥ a, z ∥ c, y = z × x; typed here, not imported), and closed with the
 * independent algebra of testUtils. The library's symbols must equal the fixture's.
 */

import { describe, expect, it } from 'vitest';
import { hmTokens, groupOfSymbol } from '../testUtils/hermannMauguin.js';
import { mul, sameGroup, type M } from '../testUtils/independentGroups.js';
import {
  ITC_SETTINGS,
  ITC_SETTING_SOURCES,
  ITC_STANDARD_SOURCES,
  type ItcSettingFixture,
} from '../testUtils/itcSettings.js';
import { expectHeader, readReference, tableRows } from '../testUtils/references.js';
import { symbol as itaSymbol } from '../crystalClasses.js';
import { POINT_GROUP_KEYS, findPointGroup, operations, settings, type PointGroupKey } from './pointGroups.js';

// --- Lattice bases (docs/conventions.md, "Cartesian frame"; typed independently of src/lattice.ts) ----

const ORTHONORMAL: M = [
  [1, 0, 0],
  [0, 1, 0],
  [0, 0, 1],
];
/** Columns a, b, c: a = x, b at 120° from a in the xy plane, c = z. */
const HEXAGONAL: M = [
  [1, -1 / 2, 0],
  [0, Math.sqrt(3) / 2, 0],
  [0, 0, 1],
];

// --- ITA Table 2.1.3.1 ------------------------------------------------------------------------------

const directionRows = tableRows(readReference('itc/vol-a-table-2.1.3.1.md'));
expectHeader(directionRows, ['Lattice', 'Primary', 'Secondary', 'Tertiary']);

/** First direction [uvw] in a cell, or undefined for an empty cell or "None". */
function firstDirection(cell: string): number[] | undefined {
  const m = /\[([-\d]+)\]/.exec(cell);
  if (!m) return undefined;
  return [...m[1].matchAll(/-?\d/g)].map((d) => Number(d[0]));
}

function latticeRow(name: string): string[] {
  const row = directionRows.find((r) => r[0] === name);
  if (!row) throw new Error(`Lattice ${name} not in Table 2.1.3.1`);
  return row;
}

/** Representative directions of the symbol positions, in lattice coordinates. */
function positions(lattice: string): number[][] {
  return latticeRow(lattice)
    .slice(1)
    .map(firstDirection)
    .filter((d): d is number[] => d !== undefined);
}

function monoclinicAxis(axis: 'a' | 'b' | 'c'): number[] {
  // Table 2.1.3.1 lists the monoclinic unique axes b and c; unique axis a is [100], by the same rule.
  if (axis === 'a') return [1, 0, 0];
  const m = new RegExp(`(\\[[-\\d]+\\]) \\(unique axis ${axis}\\)`).exec(latticeRow('Monoclinic (a)')[1]);
  if (!m) throw new Error(`No unique axis ${axis} in Table 2.1.3.1`);
  return firstDirection(m[1])!;
}

const toCartesian = (basis: M, d: number[]): number[] =>
  mul(
    basis,
    d.map((v) => [v]),
  ).map((r) => r[0]);

/**
 * Cartesian directions of the symbol positions for a crystal system (ITA Table 2.1.3.1); a
 * monoclinic short symbol has the unique axis as its only position, a monoclinic full symbol the
 * three axes a, b, c (ITA 6th ed. § 2.1.3.15, p. 171).
 */
function directions(system: string, hm: string, uniqueAxis?: 'a' | 'b' | 'c'): number[][] {
  if (system === 'triclinic') return [[0, 0, 1]]; // only 1 or -1, which need no direction
  if (system === 'monoclinic' && hmTokens(hm).length === 1) return [monoclinicAxis(uniqueAxis!)];
  if (system === 'monoclinic' || system === 'orthorhombic') return positions('Orthorhombic');
  if (system === 'tetragonal') return positions('Tetragonal');
  if (system === 'trigonal' || system === 'hexagonal')
    return positions('Hexagonal').map((d) => toCartesian(HEXAGONAL, d));
  return positions('Cubic').map((d) => toCartesian(ORTHONORMAL, d));
}

// --- Print rows behind the fixture --------------------------------------------------------------

const rows2111 = tableRows(readReference('itc/vol-a-table-2.1.1.1.md'));
if (rows2111[0][3] !== 'Crystallographic point groups') throw new Error('Table 2.1.1.1 header changed');

/** Class symbols of ITA Table 2.1.1.1, without the box markers. */
const TABLE_2111 = rows2111
  .slice(1)
  .flatMap((r) => r[3].split(','))
  .map((s) => s.replace(/\((L|H)\)/, '').trim())
  .filter((s) => s !== '');

/**
 * The crystal system of a key, from ITA Table 2.1.1.1 (D3h is printed there as -62m; the key is
 * -6m2, docs/conventions.md, "Keys").
 */
function crystalSystemOf(key: PointGroupKey): string {
  let system = '';
  for (const r of rows2111.slice(1)) {
    if (r[2]) system = r[2].toLowerCase();
    const symbols = r[3].split(',').map((s) => s.replace(/\((L|H)\)/, '').trim());
    if (symbols.includes(key) || (key === '-6m2' && symbols.includes('-62m'))) return system;
  }
  throw new Error(`No crystal system for ${key} in Table 2.1.1.1`);
}

/** Headlines of ITA Table 3.2.3.2 (hexagonal and rhombohedral axes for the trigonal groups). */
interface Headline {
  short: string;
  full: string;
  schoenflies: string;
  axis?: 'b' | 'c';
  rhombohedral?: true;
}
const HEADLINES: Headline[] = (() => {
  const rows = tableRows(readReference('itc/vol-a-table-3.2.3.2-headlines.md'));
  expectHeader(rows, ['System', 'Short', 'Full', 'Schoenflies', 'Axes', 'Page']);
  return rows.slice(1).map((r) => {
    const axis = /^unique axis (b|c)$/.exec(r[4])?.[1] as 'b' | 'c' | undefined;
    // The table prints a full symbol if it differs from the short one (§ 3.2.1.2.1, p. 721); the
    // monoclinic full symbols it does not print, and the fixture takes those from elsewhere.
    const h: Headline = { short: r[1], full: r[2] || r[1], schoenflies: r[3] };
    if (r[4] === 'rhombohedral axes') return { ...h, rhombohedral: true as const };
    return axis ? { ...h, axis } : h;
  });
})();

/** The headline of a fixture setting; the axis counts for the monoclinic settings only. */
function headlineOf(f: ItcSettingFixture): Headline | undefined {
  const monoclinic = ['2', 'm', '2/m'].includes(f.short);
  return HEADLINES.find(
    (h) =>
      h.short === f.short &&
      h.axis === (monoclinic ? f.uniqueAxis : undefined) &&
      Boolean(h.rhombohedral) === Boolean(f.rhombohedral),
  );
}

/** Class column of Table 3.2.2.2 (rhombohedral rows left out), as a cross-check of the settings. */
const TABLE_3222: string[] = (() => {
  const rows = tableRows(readReference('itc/vol-a-table-3.2.2.2.md'));
  expectHeader(rows, ['System', 'Class', 'Polar (symmetry) axes', 'Nonpolar directions']);
  let system = '';
  const out: string[] = [];
  for (const r of rows.slice(1)) {
    if (r[0]) system = r[0];
    if (!system.startsWith('Trigonal (rhombohedral axes)')) out.push(r[1]);
  }
  return out;
})();

const FIXTURE: [PointGroupKey, ItcSettingFixture][] = Object.entries(ITC_SETTINGS).flatMap(([k, list]) =>
  list.map((f): [PointGroupKey, ItcSettingFixture] => [k as PointGroupKey, f]),
);

describe('ITC settings fixture against print', () => {
  it('has exactly the 32 keys', () => {
    expect(Object.keys(ITC_SETTINGS).sort()).toEqual([...POINT_GROUP_KEYS].sort());
  });

  it('has only the fields of a setting, cites only the sources and reasons it describes, a reason only on a default', () => {
    const FIELDS = [
      'short',
      'full',
      'uniqueAxis',
      'rhombohedral',
      'standard',
      'shortSource',
      'fullSource',
      'standardSource',
    ];
    for (const [key, f] of FIXTURE) {
      for (const field of Object.keys(f)) expect(FIELDS, `${key} ${f.short}`).toContain(field);
      for (const s of [f.shortSource, f.fullSource])
        expect(Object.keys(ITC_SETTING_SOURCES), `${key} ${f.short}`).toContain(s);
      if (f.standardSource !== undefined) {
        expect(Object.keys(ITC_STANDARD_SOURCES), `${key} ${f.short}`).toContain(f.standardSource);
        expect(f.standard, `${key} ${f.short}`).toBe(true);
      }
    }
  });

  it('every symbol sourced to Table 3.2.3.2 is printed there, short and full', () => {
    for (const [, f] of FIXTURE) {
      const h = headlineOf(f);
      if (f.shortSource === 'vol-a-table-3.2.3.2') expect(h, `${f.short} in Table 3.2.3.2`).toBeDefined();
      if (f.fullSource === 'vol-a-table-3.2.3.2') {
        expect(h, `${f.short} in Table 3.2.3.2`).toBeDefined();
        expect(hmTokens(f.full), `full symbol of ${f.short}`).toEqual(hmTokens(h?.full ?? ''));
      }
    }
  });

  it('every entry of Table 3.2.3.2 is a setting in the fixture', () => {
    for (const h of HEADLINES) {
      expect(
        FIXTURE.some(([, f]) => headlineOf(f) === h),
        `${h.short} ${h.axis ?? ''}`,
      ).toBe(true);
    }
  });

  it('every class of Table 3.2.2.2 is a setting in the fixture', () => {
    for (const c of TABLE_3222) expect(FIXTURE.some(([, f]) => f.short === c)).toBe(true);
  });

  it('Schoenflies symbols as printed in Table 3.2.3.2', () => {
    for (const [key, f] of FIXTURE) {
      const h = headlineOf(f);
      // The crystallographic API writes ITA's Schoenflies symbols.
      if (h) expect(itaSymbol(key, { form: 'schoenflies' }), key).toBe(h.schoenflies);
    }
  });

  it('Table 2.1.1.1 lists the 32 keys, except that it prints D3h as -62m (key -6m2)', () => {
    expect(TABLE_2111).toHaveLength(32);
    expect(TABLE_2111.map((s) => (s === '-62m' ? '-6m2' : s)).sort()).toEqual([...POINT_GROUP_KEYS].sort());
  });
});

describe('ITC symbols and operations of every setting', () => {
  for (const key of POINT_GROUP_KEYS) {
    describe(key, () => {
      const expected = ITC_SETTINGS[key];
      const actual = settings(key);
      const system = crystalSystemOf(key);

      it('settings match the fixture one to one, with the standard setting as default', () => {
        expect(actual).toHaveLength(expected.length);
        for (const e of expected) {
          const match = actual.filter(
            (s) =>
              s.symbol === e.short &&
              s.uniqueAxis === e.uniqueAxis &&
              (s.axes === 'rhombohedral') === Boolean(e.rhombohedral),
          );
          expect(match).toHaveLength(1);
          expect(match[0].isDefault).toBe(e.standard);
        }
      });

      for (const e of expected) {
        const label = `${e.short}${e.uniqueAxis ? ` (axis ${e.uniqueAxis})` : ''}${e.rhombohedral ? ' (rhombohedral axes)' : ''}`;
        const setting = () =>
          actual.find(
            (x) =>
              x.symbol === e.short &&
              x.uniqueAxis === e.uniqueAxis &&
              (x.axes === 'rhombohedral') === Boolean(e.rhombohedral),
          )!;

        it(`${label}: full symbol as in the fixture (${e.fullSource})`, () => {
          expect(hmTokens(setting().fullSymbol)).toEqual(hmTokens(e.full));
        });

        it(`${label}: operations = group of the short symbol along the ITA symmetry directions`, () => {
          const ops = operations(key, { setting: setting().index });
          expect(sameGroup(groupOfSymbol(e.short, directions(system, e.short, e.uniqueAxis)), ops)).toBe(true);
        });

        it(`${label}: operations = group of the full symbol along the ITA symmetry directions`, () => {
          const ops = operations(key, { setting: setting().index });
          expect(sameGroup(groupOfSymbol(e.full, directions(system, e.full, e.uniqueAxis)), ops)).toBe(true);
        });

        it(`${label}: findPointGroup finds this setting by its full symbol`, () => {
          // Spaces are ignored; a symbol that is the key (`3 2`, `3` with rhombohedral axes) gives the
          // standard setting, and the axes choose the other (#96).
          const isKey = setting().fullSymbol.replace(/\s+/g, '') === key;
          const def = settings(key).find((s) => s.isDefault)!.index;
          expect(findPointGroup(setting().fullSymbol)).toEqual({ key, setting: isKey ? def : setting().index });
          const axes = e.rhombohedral ? 'rhombohedral' : system === 'trigonal' ? 'hexagonal' : undefined;
          if (axes) expect(findPointGroup(setting().fullSymbol, { axes })).toEqual({ key, setting: setting().index });
        });
      }
    });
  }
});

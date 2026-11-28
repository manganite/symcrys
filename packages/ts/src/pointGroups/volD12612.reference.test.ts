/**
 * The symbols of ITC Vol. D (2013) Table 1.2.6.12 (p. 66), read by `findPointGroup`: every printed
 * symbol names the group of Table 1.5.2.3 (pp. 111–112) whose positions carry the same elements up
 * to the orientation, and the 122 symbols name the 122 groups. Fixture classes (GUIDE.md,
 * "Correctness and tests"): the symbols of both tables are (a), printed; the group a symbol of
 * Table 1.2.6.12 names is (b), derived from them by the orientation. The table writes several groups
 * otherwise than Table 1.5.2.3 and the keys (`21'/m`, `1'`, `m'-3`, other orientations such as
 * `2mm`, `m'mm`); its erratum `2'2'` is read corrected (references/itc/vol-d-table-1.2.6.12.md).
 * And every symbol symcrys writes, in every form and setting, reads back as its group or is
 * refused, never as another group.
 */

import { describe, expect, it } from 'vitest';
import * as classes from '../index.js';
import * as magnetic from '../magnetic.js';
import { expectHeader, readReference, tableRows } from '../testUtils/references.js';

const rows = tableRows(readReference('itc/vol-d-table-1.2.6.12.md'));
const ERRATA: Readonly<Record<string, string>> = { "2'2'": "2'2'2" };

// Table 1.5.2.3: the 32 classes (Schoenflies G) and the 58 black-and-white groups (G(H)), each with
// its short symbol, which is its key (docs/conventions.md, "Keys").
const groupRows = tableRows(readReference('itc/vol-d-table-1.5.2.3.md'))
  .slice(1)
  .map(([system, schoenflies, , short]) => ({ system, schoenflies, short }));

/** The positions of a short symbol: `4'/mm'm` → `4'/m`, `m'`, `m`. */
function positions(symbol: string): string[] {
  const found = symbol.match(/-?[1-6]'?(?:\/m'?)?|m'?/g) ?? [];
  expect(found.join(''), symbol).toBe(symbol);
  return found;
}

const sorted = (list: readonly string[]): string[] => [...list].sort();

/**
 * Whether two short symbols name the same group up to the orientation: in the orthorhombic
 * system the three positions in any order; in the tetragonal, trigonal and hexagonal systems the
 * principal axis first and the other two in any order (`-62m` and `-6m2`, `4'/mm'm` and
 * `4'/mmm'`); otherwise position by position. In the cubic system the print of Table 1.2.6.12
 * leaves out the prime of the 3 with overbar after a primed first mirror (`m'-3` for `m'-3'`, head
 * note of the transcription), so the prime of the 3 with overbar is not compared in any cubic
 * symbol: it is primed exactly when the first mirror is, which is compared.
 */
function sameUpToOrientation(a: string, b: string, system: string): boolean {
  const cubic = (s: string) => (system === 'Cubic' ? s.replace("-3'", '-3') : s);
  const [pa, pb] = [positions(cubic(a)), positions(cubic(b))];
  if (pa.length !== pb.length) return false;
  if (system === 'Orthorhombic') return sorted(pa).join() === sorted(pb).join();
  if (['Tetragonal', 'Trigonal', 'Hexagonal'].includes(system)) {
    return pa[0] === pb[0] && sorted(pa.slice(1)).join() === sorted(pb.slice(1)).join();
  }
  return pa.join() === pb.join();
}

/** The one row of Table 1.5.2.3 among `candidates` that a printed symbol names. */
function groupOf(symbol: string, candidates: typeof groupRows): (typeof groupRows)[number] {
  const found = candidates.filter((g) => sameUpToOrientation(symbol, g.short, g.system));
  expect(
    found.map((g) => g.short),
    symbol,
  ).toHaveLength(1);
  return found[0];
}

describe('ITC Vol. D Table 1.2.6.12, read by findPointGroup', () => {
  it('has the printed columns and one row per crystal class', () => {
    expectHeader(rows, ['Type I', 'Type II', 'Type III']);
    expect(rows.slice(1)).toHaveLength(32);
  });

  it('reads every printed symbol as the group of Table 1.5.2.3 it names, the 122 groups once each', () => {
    const classes1523 = groupRows.filter((g) => !g.schoenflies.includes('('));
    expect(classes1523).toHaveLength(32);
    const seen = new Set<string>();
    let count = 0;
    for (const [typeI, typeII, typeIII] of rows.slice(1)) {
      const crystalClass = groupOf(typeI, classes1523);
      // The black-and-white groups of the class G are G(H), H the subgroup without time reversal.
      const blackWhite = groupRows.filter((g) => g.schoenflies.startsWith(`${crystalClass.schoenflies}(`));
      const printed: [string, string][] = [
        [typeI, crystalClass.short],
        // The grey group of a class has the key of the class followed by 1' (docs/conventions.md, "Keys").
        [typeII, `${crystalClass.short}1'`],
        ...typeIII
          .split(',')
          .map((s) => s.trim())
          .filter((s) => s !== '')
          .map((s): [string, string] => [s, groupOf(ERRATA[s] ?? s, blackWhite).short]),
      ];
      for (const [symbol, key] of printed) {
        expect(magnetic.findPointGroup(ERRATA[symbol] ?? symbol)?.key, `${symbol} (row ${typeI})`).toBe(key);
        seen.add(key);
        count++;
      }
      expect(classes.findPointGroup(typeI)?.key, typeI).toBe(crystalClass.short);
    }
    expect([count, seen.size]).toEqual([122, 122]);
  });

  it('does not read the erratum as printed', () => {
    expect(magnetic.findPointGroup("2'2'")).toBeUndefined();
  });

  it('reads the spellings as settings too, and the crystallographic API finds none of them', () => {
    expect(magnetic.operations("2/m1'", { setting: "21'/m" })).toBe(magnetic.operations("2/m1'"));
    expect(magnetic.operations("m'-3'm", { setting: "m'-3m" })).toBe(magnetic.operations("m'-3'm"));
    for (const s of ["21'/m", "1'", "m'-3", "m'-3m'"]) expect(classes.findPointGroup(s), s).toBeUndefined();
  });
});

describe('every symbol symcrys writes reads back as its group or is refused', () => {
  it('in every form and setting of both entry points', () => {
    for (const [api, keys] of [
      [classes, classes.POINT_GROUP_KEYS],
      [magnetic, magnetic.POINT_GROUP_KEYS],
    ] as const) {
      for (const key of keys as readonly string[]) {
        for (const s of api.settings(key as never)) {
          for (const form of ['short', 'full', 'schoenflies', 'shubnikov'] as const) {
            const written = api.symbol(key as never, { setting: s.index, form });
            let read: string | undefined;
            try {
              read = api.findPointGroup(written)?.key;
            } catch (e) {
              expect(e, `${key} ${form} ${written}`).toBeInstanceOf(RangeError);
              continue;
            }
            expect(read, `${key} setting ${s.index} ${form} ${written}`).toBe(key);
          }
        }
      }
    }
  });

  it('refuses the Shubnikov symbols of -1 and -3, which read otherwise in Hermann–Mauguin', () => {
    for (const api of [classes, magnetic]) {
      expect(() => api.findPointGroup(api.symbol('-3', { form: 'shubnikov' }))).toThrow(/-3 in Shubnikov.*-6/);
      expect(() => api.findPointGroup(api.symbol('-1', { form: 'shubnikov' }))).toThrow(/-1 in Shubnikov/);
      // -4 is the same group in both notations; -6 written with a hyphen is Hermann–Mauguin.
      expect(api.findPointGroup(api.symbol('-4', { form: 'shubnikov' }))?.key).toBe('-4');
      expect(api.findPointGroup('-6')?.key).toBe('-6');
      // The overbar in its other spellings after the digit (U+0304, the macron) counts as Shubnikov's too.
      expect(() => api.findPointGroup('6\u0304')).toThrow(/-3 in Shubnikov/);
      expect(() => api.findPointGroup('6\u00AF')).toThrow(/-3 in Shubnikov/);
      // The cubic Shubnikov symbols, which name no group in Hermann–Mauguin.
      for (const key of ['23', 'm-3', '432', '-43m', 'm-3m'] as const) {
        expect(() => api.findPointGroup(api.symbol(key, { form: 'shubnikov' })), key).toThrow(
          new RegExp(`${key.replace('-', '\\-')} in Shubnikov`),
        );
      }
      // The options do not decide first: the error is the one of the notation.
      expect(() => api.findPointGroup('6\u0305', { axes: 'rhombohedral' })).toThrow(/Shubnikov/);
    }
  });
});

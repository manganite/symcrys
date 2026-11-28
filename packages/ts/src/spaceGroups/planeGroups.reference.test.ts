/**
 * The 17 plane groups against print (fixture class (a)): ITA (6th ed., 2016) Chapter 2.2,
 * pp. 176–192, re-parsed from references/itc/vol-a-2016-plane-groups.md.
 *
 * The data file must equal the transcription (the asymmetric unit as the printed block read into
 * its inequalities), and the Wyckoff positions computed from the group (planeWyckoff.ts) the printed
 * ones, also as the API gives them (`wyckoffPositions`), with the operations that fix the first
 * doublet of each position (`siteSymmetryOperations`) found in the printed general position by an
 * evaluation of the printed coordinates of its own. Independent of the data file, each printed page
 * is checked for consistency: its selected generators, with the integer translations and the
 * centring, generate exactly its general position; each Wyckoff position has as many points as its
 * multiplicity says, and they form one orbit of the group, with a stabilizer of the order that the
 * multiplicity implies.
 */

import * as plane from '../plane.js';
import { describe, expect, it } from 'vitest';
import { parseAsymmetricUnit } from '../testUtils/printedAsymmetricUnit.js';
import { readReference } from '../testUtils/references.js';
import {
  applyToPoint,
  closure,
  compose,
  formatOperation,
  equalModLattice,
  parseOperation,
  reduceModLattice,
  translationOperation,
  type ExactOperation,
} from './affine.js';
import { PLANE_GROUP_DATA } from './planeGroupData.js';
import {
  PLANE_GROUP_KEYS,
  planeGroupFullSymbol,
  planeGroupGenerators,
  planeGroupOperations,
  planeGroupSystem,
} from './planeGroups.js';
import { planeGroupPatterson, planePointGroupOf } from './planePointGroups.js';
import { planeWyckoffRows } from './planeWyckoff.js';
import { isInteger, mod1, parseRational, rational, subtract, type Rational } from './rational.js';

interface PrintedGroup {
  number: number;
  symbol: string;
  page: number;
  fields: Record<string, string>;
  rows: string[][];
}

function printedGroups(): PrintedGroup[] {
  const md = readReference('itc/vol-a-2016-plane-groups.md');
  return md
    .split('\n## ')
    .slice(1)
    .map((section) => {
      const head = /^(\d+) — (\S+), p\. (\d+)$/.exec(section.split('\n')[0]);
      if (!head) throw new Error(`Bad heading: ${section.split('\n')[0]}`);
      const fields: Record<string, string> = {};
      for (const m of section.matchAll(/^([A-Z][\w ()/,+]*?): (.*?) *$/gm)) fields[m[1]] = m[2];
      const rows = section
        .split('\n')
        .filter((l) => /^\| \d/.test(l))
        .map((l) =>
          l
            .split('|')
            .slice(1, -1)
            .map((c) => c.trim()),
        );
      return { number: Number(head[1]), symbol: head[2], page: Number(head[3]), fields, rows };
    });
}

const PRINT = printedGroups();

/**
 * The order of the plane point group named by an oriented site-symmetry symbol (`1`, `2..`, `.m.`,
 * `2mm.`, `3m.`, `6mm` …): n, the rotation at its first position (1 if a dot), and 2n if it
 * contains a mirror, since a plane point group with mirrors has as many mirrors as rotations.
 */
function siteSymbolOrder(symbol: string): number {
  const n = /^[1-6]/.test(symbol) ? Number(symbol[0]) : 1;
  return symbol.includes('m') ? 2 * n : n;
}
/** A point with general rational coordinates, to evaluate the printed coordinate expressions. */
const PARAMETERS: Rational[] = [rational(3, 7), rational(2, 11)];

const t = (s: string) => translationOperation(s.split(',').map(parseRational));
const centrings = (g: PrintedGroup) => [t('0,0'), ...(g.fields.Centring ? [t('1/2,1/2')] : [])];
const pointsEqualModLattice = (p: Rational[], q: Rational[]) => p.every((v, i) => isInteger(subtract(v, q[i])));

describe('plane groups: transcription', () => {
  it('has the 17 groups, plane group n on p. 175 + n', () => {
    expect(PRINT.map((g) => g.number)).toEqual(Array.from({ length: 17 }, (_, i) => i + 1));
    for (const g of PRINT) expect(g.page).toBe(175 + g.number);
  });

  it("gives symbol(key) and symbol(key, { form: 'full' }) of symcrys/plane as printed", () => {
    for (const g of PRINT) {
      expect(plane.symbol(g.symbol as plane.PlaneGroupKey)).toBe(g.symbol);
      // The full symbol with its positions separated by spaces.
      expect(plane.symbol(g.symbol as plane.PlaneGroupKey, { form: 'full' })).toBe(
        [...g.fields['Full symbol']].join(' '),
      );
    }
  });

  it('findPlaneGroup finds every group by its printed short and full symbol, with or without spaces (#97)', () => {
    for (const g of PRINT) {
      const full = g.fields['Full symbol'];
      for (const text of [g.symbol, full, [...full].join(' '), ` ${[...g.symbol].join('  ')} `]) {
        expect(plane.findPlaneGroup(text), text).toEqual({ key: g.symbol, setting: 1 });
      }
      expect(plane.isPlaneGroupKey(g.symbol)).toBe(true);
      // A plane group's symbol names no plane point group.
      expect(plane.findPointGroup(g.symbol)).toBeUndefined();
    }
  });

  it('equals the data file: number, symbol, asymmetric unit, centring, the selected generators', () => {
    const fromPrint = PRINT.map((g) => {
      const general = g.rows[0][3].split('; ');
      const gens = g.fields['Generators selected'];
      return {
        number: g.number,
        symbol: g.symbol,
        asymmetricUnit: parseAsymmetricUnit(g.fields['Asymmetric unit']),
        centring: g.fields.Centring ? ['1/2,1/2'] : [],
        generators: gens === 'none' ? [] : [...gens.matchAll(/\((\d+)\)/g)].map((m) => general[Number(m[1]) - 1]),
      };
    });
    expect(PLANE_GROUP_DATA).toEqual(fromPrint);
    expect(PLANE_GROUP_KEYS).toEqual(PRINT.map((g) => g.symbol));
  });

  it("gives the general position, built from the generators by ITA's rule, in ITA's numbering", () => {
    for (const g of PRINT) {
      const ops = planeGroupOperations(g.symbol);
      const own = ops.slice(0, ops.length / (g.fields.Centring ? 2 : 1));
      expect(own.map(formatOperation).join('; '), g.symbol).toBe(g.rows[0][3]);
    }
  });

  it('gives the full symbol, point group, crystal system and Patterson symmetry of the headline, computed', () => {
    for (const g of PRINT) {
      expect(
        [
          planeGroupFullSymbol(g.symbol),
          planePointGroupOf(g.symbol).key,
          planeGroupSystem(g.symbol),
          planeGroupPatterson(g.symbol),
        ],
        g.symbol,
      ).toEqual([
        g.fields['Full symbol'],
        g.fields['Point group'],
        g.fields.System.toLowerCase(),
        g.fields['Patterson symmetry'],
      ]);
    }
  });

  it('gives the Wyckoff positions computed from the group as printed: letters, multiplicities, oriented symbols, coordinates', () => {
    for (const g of PRINT) {
      expect(planeWyckoffRows(g.symbol), g.symbol).toEqual(
        g.rows.map((r) => [Number(r[0]), r[1], r[2], r[3].split('; ')]),
      );
    }
  });

  it('gives the origin the site symmetry its printed position states', () => {
    // The printed origin, and its site symmetry written out by hand in the notation of the group's
    // Wyckoff positions: the rotation and the mirrors at their positions, a dot for 1 or a glide line.
    const ORIGIN: Readonly<Record<string, readonly [printed: string, siteSymmetry: string]>> = {
      p1: ['arbitrary', '1'],
      p2: ['at 2', '2'],
      pm: ['on m', '.m.'],
      pg: ['on g', '1'],
      cm: ['on m', '.m.'],
      p2mm: ['at 2 m m', '2mm'],
      p2mg: ['at 2 1 g', '2..'],
      p2gg: ['at 2', '2..'],
      c2mm: ['at 2 m m', '2mm'],
      p4: ['at 4', '4..'],
      p4mm: ['at 4 m m', '4mm'],
      p4gm: ['at 4 1 g', '4..'],
      p3: ['at 3', '3..'],
      p3m1: ['at 3 m 1', '3m.'],
      p31m: ['at 3 1 m', '3.m'],
      p6: ['at 6', '6..'],
      p6mm: ['at 6 m m', '6mm'],
    };
    for (const g of PRINT) {
      const [printed, siteSymmetry] = ORIGIN[g.symbol];
      expect(g.fields.Origin, g.symbol).toBe(printed);
      expect(plane.planeGroup(g.symbol as plane.PlaneGroupKey).originSiteSymmetry, g.symbol).toBe(siteSymmetry);
    }
  });
});

/**
 * A printed coordinate, `-x+1/2` or `2x` or `x-y`, as a number for given x and y: read here from the
 * text, independently of the library's parser.
 */
function printedCoordinate(text: string, x: number, y: number): number {
  let value = 0;
  for (const [, sign, factor, variable] of text.matchAll(/([+-]?)(\d+(?:\/\d+)?)?([xy]?)/g)) {
    if (factor === undefined && variable === '') continue;
    const [num, den] = (factor ?? '1').split('/').map(Number);
    const magnitude = (den === undefined ? num : num / den) * (variable === 'x' ? x : variable === 'y' ? y : 1);
    value += sign === '-' ? -magnitude : magnitude;
  }
  return value;
}

/** A printed doublet `x,-y+1/2` at x, y. */
const printedPoint = (doublet: string, x: number, y: number): [number, number] => {
  const [u, v] = doublet.split(',');
  return [printedCoordinate(u, x, y), printedCoordinate(v, x, y)];
};

const isWhole = (v: number): boolean => Math.abs(v - Math.round(v)) < 1e-9;

describe('plane groups: the Wyckoff positions of the API against print', () => {
  it('wyckoffPositions gives the printed letters, multiplicities, oriented symbols and coordinates', () => {
    for (const g of PRINT) {
      const positions = plane.wyckoffPositions(g.symbol as plane.PlaneGroupKey);
      expect(
        positions.map((w) => [w.multiplicity, w.letter, w.siteSymmetry, w.coordinates]),
        g.symbol,
      ).toEqual(g.rows.map((r) => [Number(r[0]), r[1], r[2], r[3].split('; ')]));
    }
  });

  it('siteSymmetryOperations are the operations of the printed general position that fix the first doublet', () => {
    // The operations of a group as `operations` lists them: the printed general position in its
    // order, then for a centred group the same with (1/2, 1/2) added (docs/conventions.md, "Plane
    // groups"), checked here against the print first. An operation fixes the first doublet if it
    // maps it onto itself modulo the integer translations for every value of its parameters: here at
    // two generic values of x and y.
    const SAMPLES: [number, number][] = [
      [0.1234567, 0.3141593],
      [0.2718282, 0.0577216],
    ];
    for (const g of PRINT) {
      const general = g.rows[0][3].split('; ');
      const shifts: [number, number][] = g.fields.Centring
        ? [
            [0, 0],
            [0.5, 0.5],
          ]
        : [[0, 0]];
      const ops = shifts.flatMap(([sx, sy]) => general.map((op) => ({ op, sx, sy })));
      // operations(key) lists them so: W from the images of (1,0) and (0,1), w from that of (0,0).
      const listed = plane.operations(g.symbol as plane.PlaneGroupKey);
      expect(listed, g.symbol).toHaveLength(ops.length);
      ops.forEach(({ op, sx, sy }, i) => {
        const [w0, w1] = printedPoint(op, 0, 0);
        const [a0, a1] = printedPoint(op, 1, 0);
        const [b0, b1] = printedPoint(op, 0, 1);
        const matrix = [
          [a0 - w0, b0 - w0],
          [a1 - w1, b1 - w1],
        ];
        const translation = [w0 + sx, w1 + sy].map((v) => v - Math.floor(v));
        expect([listed[i].matrix, listed[i].translation], `${g.symbol} operation ${i}`).toEqual([matrix, translation]);
      });
      const positions = plane.wyckoffPositions(g.symbol as plane.PlaneGroupKey);
      g.rows.forEach((r, i) => {
        const first = r[3].split('; ')[0];
        const fixing = ops
          .map(({ op, sx, sy }, index) => ({ index, op, sx, sy }))
          .filter(({ op, sx, sy }) =>
            SAMPLES.every(([x, y]) => {
              const [px, py] = printedPoint(first, x, y);
              const [qx, qy] = printedPoint(op, px, py);
              return isWhole(qx + sx - px) && isWhole(qy + sy - py);
            }),
          )
          .map(({ index }) => index);
        expect(positions[i].siteSymmetryOperations, `${g.symbol} ${r[1]}`).toEqual(fixing);
        // The order of the site-symmetry group times the multiplicity is the number of operations
        // per conventional cell.
        expect(fixing.length * Number(r[0]), `${g.symbol} ${r[1]}`).toBe(ops.length);
      });
    }
  });
});

describe('plane groups: each printed page is consistent', () => {
  for (const g of PRINT) {
    const general = g.rows[0][3].split('; ').map(parseOperation);
    const group: ExactOperation[] = centrings(g).flatMap((c) => general.map((op) => reduceModLattice(compose(c, op))));

    it(`${g.symbol}: as many symmetry operations as coordinate triplets in the general position`, () => {
      const ops = g.fields['Symmetry operations'] ?? g.fields['Symmetry operations for (0,0)+ set'];
      expect(ops.split('; ')).toHaveLength(general.length);
      if (g.fields.Centring) {
        expect(g.fields['Symmetry operations for (1/2,1/2)+ set'].split('; ')).toHaveLength(general.length);
      }
    });

    it(`${g.symbol}: the selected generators give the general position`, () => {
      const gens = g.fields['Generators selected'];
      const named = gens === 'none' ? [] : [...gens.matchAll(/\((\d+)\)/g)].map((m) => general[Number(m[1]) - 1]);
      const centring = gens.includes('t(1/2,1/2)') ? [t('1/2,1/2')] : [];
      expect(centring.length > 0).toBe(Boolean(g.fields.Centring));
      const generated = closure([...centring, ...named], { dimension: 2 });
      expect(generated).toHaveLength(group.length);
      for (const op of generated) expect(group.some((o) => equalModLattice(o, op))).toBe(true);
      // The library builds the same set in ITA's order.
      const lib = planeGroupOperations(g.symbol);
      expect(lib).toHaveLength(group.length);
      lib.forEach((op, i) => expect(equalModLattice(op, group[i])).toBe(true));
      expect(planeGroupGenerators(g.symbol)).toHaveLength(named.length + centring.length);
    });

    for (const [multiplicity, letter, site, coordinates] of g.rows) {
      it(`${g.symbol} ${multiplicity}${letter}: the printed points form one orbit of that size`, () => {
        const points = centrings(g).flatMap((c) =>
          coordinates
            .split('; ')
            .map((expr) => applyToPoint(c, applyToPoint(parseOperation(expr), PARAMETERS)).map(mod1)),
        );
        expect(points).toHaveLength(Number(multiplicity));
        // Distinct modulo the lattice.
        points.forEach((p, i) => expect(points.findIndex((q) => pointsEqualModLattice(p, q))).toBe(i));
        // The orbit of the first point under the group is exactly the printed points.
        const orbit: Rational[][] = [];
        for (const op of group) {
          const q = applyToPoint(op, points[0]).map(mod1);
          if (!orbit.some((r) => pointsEqualModLattice(r, q))) orbit.push(q);
        }
        expect(orbit).toHaveLength(points.length);
        for (const q of orbit) expect(points.some((p) => pointsEqualModLattice(p, q))).toBe(true);
        // Stabilizer order = |G| / multiplicity.
        const stabilizer = group.filter((op) => pointsEqualModLattice(applyToPoint(op, points[0]), points[0]));
        expect(stabilizer.length * Number(multiplicity)).toBe(group.length);
        // The printed site-symmetry symbol names a group of that order.
        expect(siteSymbolOrder(site)).toBe(stabilizer.length);
      });
    }
  }
});

describe('ITA 2016 Table 2.1.3.2, p. 152: the short symbols of International Tables (1952)', () => {
  it('finds the plane groups by them', () => {
    // The symbols that differ from those of ITA since 1983, as the table prints them side by side.
    const old: Record<string, string> = {
      pmm: 'p2mm',
      pmg: 'p2mg',
      pgg: 'p2gg',
      cmm: 'c2mm',
      p4m: 'p4mm',
      p4g: 'p4gm',
      p6m: 'p6mm',
    };
    for (const [symbol, key] of Object.entries(old)) expect(plane.findPlaneGroup(symbol)?.key, symbol).toBe(key);
    expect(plane.findPlaneGroup('p 4 g')?.key).toBe('p4gm');
  });
});

/**
 * ITC symbols of every setting of the 32 crystal classes, with their sources. Expected values for
 * itc.reference.test.ts and classData.reference.test.ts; independent of the library data (GUIDE.md,
 * "Correctness and tests"). The settings of a class are listed in the order of their index
 * (docs/conventions.md, "Settings").
 *
 * Sources of a symbol (`shortSource`, `fullSource`), by fixture class (GUIDE.md, "Correctness and
 * tests"):
 * - (a) `vol-a-table-3.2.3.2`: printed in the headline of the entry in ITA (6th ed.) Table 3.2.3.2,
 *   pp. 745–769; itc.reference.test.ts re-parses references/itc/vol-a-table-3.2.3.2-headlines.md
 *   and fails if a cited symbol is missing. Where the table prints no full symbol, the full symbol
 *   is the short one ("if different", § 3.2.1.2.1, p. 721), except for the monoclinic groups,
 *   whose full symbols the table does not print (they come from Vol. D or are derived).
 * - (a) `vol-d-table-1.5.2.3`: ITC Vol. D Table 1.5.2.3 (full Hermann–Mauguin symbols), transcribed
 *   in `references/itc/vol-d-table-1.5.2.3.md`, which `magnetic.reference.test.ts` re-parses.
 * - (b) `derived`: follows from the rule for Hermann–Mauguin symbols: positions follow the
 *   symmetry directions of Table 2.1.3.1 (ITA 6th ed. § 2.1.3.4, p. 151); a direction without
 *   symmetry is written '1' (ITA 5th ed. § 2.2.4.1 (iv), p. 18: P3m1, P31m); the monoclinic full
 *   symbols name the unique axis by its position (ITA 6th ed. § 2.1.3.15, p. 171: P 1 21/c 1 for
 *   unique axis b, P 1 1 21/b for unique axis c).
 *
 * `standard` marks the setting symcrys takes as ITC default where a class has several, from
 * `standardSource`; no test re-parses it. ITA describes both orientations of these classes without
 * naming one standard (§ 3.2.1.2.1 (a)–(d), p. 721):
 * - monoclinic unique axis b: ITA (6th ed.) § 2.1.3.15, p. 171 (IUCr 1951: the b-axis setting is
 *   accepted as standard for morphological and structural studies);
 * - 321 and 3m1 (twofold axes or mirror normals along a = x): ITC Vol. D § 1.1.4.10.4.4 (group 32:
 *   twofold axis parallel to Ox₁; group 3m: mirror perpendicular to Ox₁), p. 25;
 * - -3m1: a consistency choice, not a print statement: the Laue class of 321 and 3m1, in the same
 *   frame. ITC Vol. D Table 1.5.2.3 prints its full symbol -3 2/m 1 for D3d;
 * - -6m2: ITC Vol. D Table 1.5.2.3, pp. 111–112, whose symbol is the key (docs/conventions.md, "Keys"); ITA
 *   lists it first (§ 3.2.1.2.1 (b), p. 721; Table 3.2.3.2, p. 762), its class tables print -62m.
 */

export type Source = 'vol-a-table-3.2.3.2' | 'vol-d-table-1.5.2.3' | 'derived';

export interface ItcSettingFixture {
  readonly short: string;
  /** Full symbol, written as in the source (positions may run together, as in `321`). */
  readonly full: string;
  readonly uniqueAxis?: 'a' | 'b' | 'c';
  /** The setting with rhombohedral axes (ITA Table 3.2.3.2, pp. 753–759). */
  readonly rhombohedral?: true;
  readonly standard: boolean;
  readonly shortSource: Source;
  readonly fullSource: Source;
  readonly standardSource?: string;
}

const A3232 = 'vol-a-table-3.2.3.2';
const D1523 = 'vol-d-table-1.5.2.3';
const DERIVED = 'derived';

/** A setting printed with its short (and, if different, full) symbol in ITA Table 3.2.3.2. */
const printed = (short: string, full: string = short, standard = true, standardSource?: string): ItcSettingFixture =>
  standardSource
    ? { short, full, standard, shortSource: A3232, fullSource: A3232, standardSource }
    : { short, full, standard, shortSource: A3232, fullSource: A3232 };

/** The entry of a trigonal class with rhombohedral axes, as Table 3.2.3.2 prints it. */
const rhombohedral = (short: string, full: string = short): ItcSettingFixture => ({
  ...printed(short, full, false),
  rhombohedral: true,
});

const B_UNIQUE = 'ITA (6th ed.) § 2.1.3.15, p. 171';
const VOL_D_1_1_4 = 'ITC Vol. D § 1.1.4.10.4.4, p. 25';
const D3H_DEFAULT = 'ITC Vol. D Table 1.5.2.3, pp. 111–112';
const LAUE_OF_321 = 'consistency: Laue class of 321 and 3m1, same frame';

/**
 * Unique axis b, c and a. The full symbol of unique axis a (`2 1 1`) is derived by the rule above;
 * ITC Vol. D prints it (Table 1.2.3.1, p. 49; § 1.5.7.1, p. 134; references/itc/orientations.md).
 */
function monoclinic(short: string, fullB: string, fullC: string, fullA: string): ItcSettingFixture[] {
  return [
    {
      short,
      full: fullB,
      uniqueAxis: 'b',
      standard: true,
      shortSource: A3232,
      fullSource: D1523,
      standardSource: B_UNIQUE,
    },
    { short, full: fullC, uniqueAxis: 'c', standard: false, shortSource: A3232, fullSource: DERIVED },
    // ITA Table 3.2.3.2 prints unique axes b and c only.
    { short, full: fullA, uniqueAxis: 'a', standard: false, shortSource: DERIVED, fullSource: DERIVED },
  ];
}

export const ITC_SETTINGS: Record<string, ItcSettingFixture[]> = {
  '1': [printed('1')],
  '-1': [printed('-1')],
  '2': monoclinic('2', '121', '112', '211'),
  m: monoclinic('m', '1m1', '11m', 'm11'),
  '2/m': monoclinic('2/m', '1 2/m 1', '1 1 2/m', '2/m 1 1'),
  '222': [printed('222')],
  mm2: [
    printed('mm2'),
    { short: '2mm', full: '2mm', standard: false, shortSource: DERIVED, fullSource: DERIVED },
    { short: 'm2m', full: 'm2m', standard: false, shortSource: DERIVED, fullSource: DERIVED },
  ],
  mmm: [printed('mmm', '2/m 2/m 2/m')],
  '4': [printed('4')],
  '-4': [printed('-4')],
  '4/m': [printed('4/m')],
  '422': [printed('422')],
  '4mm': [printed('4mm')],
  '-42m': [printed('-42m'), printed('-4m2', '-4m2', false)],
  '4/mmm': [printed('4/mmm', '4/m 2/m 2/m')],
  '3': [printed('3'), rhombohedral('3')],
  '-3': [printed('-3'), rhombohedral('-3')],
  '32': [printed('321', '321', true, VOL_D_1_1_4), printed('312', '312', false), rhombohedral('32')],
  '3m': [printed('3m1', '3m1', true, VOL_D_1_1_4), printed('31m', '31m', false), rhombohedral('3m')],
  '-3m': [
    printed('-3m1', '-3 2/m 1', true, LAUE_OF_321),
    printed('-31m', '-3 1 2/m', false),
    rhombohedral('-3m', '-3 2/m'),
  ],
  '6': [printed('6')],
  '-6': [printed('-6')],
  '6/m': [printed('6/m')],
  '622': [printed('622')],
  '6mm': [printed('6mm')],
  '-6m2': [printed('-6m2', '-6m2', true, D3H_DEFAULT), printed('-62m', '-62m', false)],
  '6/mmm': [printed('6/mmm', '6/m 2/m 2/m')],
  '23': [printed('23')],
  'm-3': [printed('m-3', '2/m -3')],
  '432': [printed('432')],
  '-43m': [printed('-43m')],
  'm-3m': [printed('m-3m', '4/m -3 2/m')],
};

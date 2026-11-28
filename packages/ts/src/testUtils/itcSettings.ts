/**
 * The ITC symbols of every setting of the 32 crystal classes, read from
 * pointGroups/itcSettings.fixtures.json, whose `note`, `sources` and `standardSources` say where
 * each symbol comes from (fixture classes (a) and (b)).
 */

import fixture from '../pointGroups/itcSettings.fixtures.json' with { type: 'json' };

/** Where a symbol comes from: a printed table, or derived by the rule for Hermann–Mauguin symbols. */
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
  /** A key of `standardSources`: why this setting is the default of its class. */
  readonly standardSource?: string;
}

/** The settings of each class, in the order of their index (docs/conventions.md, "Settings"). */
export const ITC_SETTINGS = fixture.settings as Readonly<Record<string, readonly ItcSettingFixture[]>>;

/** The sources a symbol may cite, and the reasons a setting may be the default. */
export const ITC_SETTING_SOURCES = fixture.sources as Readonly<Record<Source, string>>;
export const ITC_STANDARD_SOURCES = fixture.standardSources as Readonly<Record<string, string>>;

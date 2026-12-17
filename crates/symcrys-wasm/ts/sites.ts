// The site symmetry and the orbit of a site, and the point group identified (`crates/MAPPING.md`,
// "Site symmetry, orbits and Wyckoff positions", "Groups of a caller and their identification"):
// `SiteSymmetry`, `OrbitEntry` and `Identified`, results that hold the data the crate gave. A
// site symmetry passes its fields back to the native module for its point group, which the crate
// identifies; a result is compared field by field, each field as its own type compares
// (decision 22).

import * as native from '../pkg/symcrys_wasm.js';
import type { EntryParts, IdentifiedParts, SiteParts } from '../pkg/symcrys_wasm.js';
import { instance, jsonObject, numbers, rows } from './arguments.js';
import { CoordinateChange } from './change.js';
import { call, within } from './errors.js';
import { Hkl, Uvw } from './indices.js';
import type { CrystalClass, Family, LinePointGroup, PlanePointGroup, PointGroupKey } from './keys.js';
import { familyOf, familyOfType, keyOf } from './keys.js';
import type { AffineOp, PointOp } from './operations.js';
import { SymOp, operationsOf, partsOf } from './operations.js';
import type { Rational } from './rational.js';
import { Setting, settingOf } from './setting.js';
import { GIVEN, describe, given } from './values.js';

/**
 * A point given by its coordinates: exact where every coordinate is a `Rational`, in floating
 * point where every coordinate is a number.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/trait.Point.html | Point} of the crate.
 * @example
 * ```ts
 * import { Rational } from 'symcrys';
 * import type { Point } from 'symcrys';
 *
 * const points: Point[] = [[new Rational(1, 2), Rational.ZERO], [0.5, 0]];
 * points.length; // => 2
 * ```
 */
export type Point = readonly Rational[] | readonly number[];

/**
 * A direction a point group acts on: a lattice direction `[uvw]` or a face (hkl); in the plane a
 * lattice direction `[uv]` or an edge (hk).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/trait.Direction.html | Direction} of the
 * crate.
 * @example
 * ```ts
 * import { Hkl, Uvw } from 'symcrys';
 * import type { Direction } from 'symcrys';
 *
 * const directions: Direction[] = [new Uvw(0, 0, 1), new Hkl(1, 0, 0)];
 * directions.map(String); // => ['[001]', '(100)']
 * ```
 */
export type Direction = Uvw | Hkl;

/**
 * A site that a group acts on: a lattice direction, a face or a point.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/trait.Site.html | Site} of the crate.
 * @example
 * ```ts
 * import { Hkl } from 'symcrys';
 * import type { Site } from 'symcrys';
 *
 * const site: Site = new Hkl(1, 1, 1);
 * String(site); // => '(111)'
 * ```
 */
export type Site = Uvw | Hkl | Point;

/** Any operation: of any kind of time reversal and translation part. */
type AnyOp = PointOp<boolean | undefined> | AffineOp<boolean | undefined>;

/** The dimension of the groups of each family of keys. */
const DIMENSIONS: Readonly<Record<Family, number>> = Object.freeze({
  CrystalClass: 3,
  PlanePointGroup: 2,
  LinePointGroup: 1,
});

/** The name of the class of a site that is a direction, written in the JSON forms. */
type DirectionType = 'Uvw' | 'Hkl';

/** The direction of the indices the crate gave, of the class named. */
function directionOf(type: DirectionType, indices: readonly number[]): Direction {
  return type === 'Hkl' ? given(Hkl, indices) : given(Uvw, indices);
}

/** The name of the class of a direction. */
function directionType(site: unknown, name: string, operation: string): DirectionType {
  if (site instanceof Uvw) return 'Uvw';
  if (site instanceof Hkl) return 'Hkl';
  throw new TypeError(`${operation}: ${name} must be a Uvw or a Hkl, not ${describe(site)}`);
}

/** The direction of the JSON form, of the class its type names. */
function directionFromJSON(type: unknown, json: unknown, operation: string): Direction {
  if (type === 'Uvw') return Uvw.fromJSON(json);
  if (type === 'Hkl') return Hkl.fromJSON(json);
  throw new TypeError(`${operation}: the type of the site is 'Uvw' or 'Hkl', not ${describe(type)}`);
}

/** The array `name` of `operation` of non-negative integers: a `TypeError` for any other. */
function indicesOf(value: unknown, name: string, operation: string): readonly number[] {
  if (!Array.isArray(value) || !value.every((i) => Number.isSafeInteger(i) && i >= 0)) {
    throw new TypeError(`${operation}: ${name} must be an array of indices, not ${describe(value)}`);
  }
  return numbers(value as number[]);
}

/** Whether two arrays of numbers, or of arrays of them, hold the same numbers. */
function sameNumbers(a: readonly unknown[], b: readonly unknown[]): boolean {
  return (
    a.length === b.length &&
    a.every((x, i) => {
      const y = b[i];
      return Array.isArray(x) && Array.isArray(y) ? sameNumbers(x, y) : x === y;
    })
  );
}

/** The site symmetry of a lattice direction or a face of the parts the crate gave. */
export function siteSymmetryOf(type: DirectionType, value: unknown): SiteSymmetry<Direction, PointOp> {
  // Taken as `unknown`, so that the declarations name no type of the native module.
  const parts = value as SiteParts;
  return given(
    SiteSymmetry,
    directionOf(type, parts.site),
    numbers(parts.operations),
    operationsOf(parts.group),
    rows(parts.translations),
    parts.multiplicity,
    parts.isGeneral,
  ) as SiteSymmetry<Direction, PointOp>;
}

/**
 * The site symmetry of a site under a group: the site set onto its symmetry element, the
 * 0-based indices of the operations that fix it, the site-symmetry group, the lattice
 * translation of each operation, the multiplicity and whether the site lies in the general
 * position. `X` is the type of the site, `O` that of the operations of the group asked. A result
 * that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.SiteSymmetry.html | SiteSymmetry} of
 * the crate.
 * @example
 * ```ts
 * import { CrystalClass, Hkl } from 'symcrys';
 *
 * // The face (001) of 4mm: the pedion, fixed by all eight operations.
 * const site = CrystalClass.of('4mm').defaultSetting().siteSymmetry(new Hkl(0, 0, 1));
 * [site.multiplicity, site.operations.length, site.isGeneral]; // => [1, 8, false]
 * ```
 */
export class SiteSymmetry<X extends Site, O> {
  /**
   * The site, of a lattice direction or a face as given.
   *
   * @example
   * ```ts
   * import { CrystalClass, Uvw } from 'symcrys';
   *
   * CrystalClass.of('mmm').defaultSetting().siteSymmetry(new Uvw(1, 0, 0)).site.toString(); // => '[100]'
   * ```
   */
  readonly site: X;

  /**
   * The 0-based indices of the operations that fix the site, ascending, in the operations of the
   * setting.
   *
   * @example
   * ```ts
   * import { CrystalClass, Uvw } from 'symcrys';
   *
   * CrystalClass.of('mmm').defaultSetting().siteSymmetry(new Uvw(0, 0, 1)).operations; // => [0, 1, 6, 7]
   * ```
   */
  readonly operations: readonly number[];

  /**
   * The site-symmetry group, in the order of {@link SiteSymmetry.operations}: of a direction the
   * operations themselves.
   *
   * @example
   * ```ts
   * import { CrystalClass, Uvw } from 'symcrys';
   *
   * CrystalClass.of('mmm').defaultSetting().siteSymmetry(new Uvw(0, 0, 1)).group.map(String); // => ['x,y,z', '-x,-y,z', 'x,-y,z', '-x,y,z']
   * ```
   */
  readonly group: readonly O[];

  /**
   * The lattice translation of each operation, in the same order: zero for a direction, which a
   * point group answers.
   *
   * @example
   * ```ts
   * import { PlanePointGroup, Uvw } from 'symcrys';
   *
   * PlanePointGroup.of('m').defaultSetting().siteSymmetry(new Uvw(0, 1)).translations; // => [[0, 0], [0, 0]]
   * ```
   */
  readonly translations: readonly (readonly number[])[];

  /**
   * The number of sites equivalent to it: the order of the group divided by the order of the
   * site symmetry.
   *
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * CrystalClass.of('m-3m').defaultSetting().siteSymmetry(new Hkl(1, 1, 1)).multiplicity; // => 8
   * ```
   */
  readonly multiplicity: number;

  /**
   * Whether the site lies in the general position: every operation of its site symmetry is the
   * identity.
   *
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * CrystalClass.of('m-3m').defaultSetting().siteSymmetry(new Hkl(1, 2, 3)).isGeneral; // => true
   * ```
   */
  readonly isGeneral: boolean;

  private constructor(
    token: typeof GIVEN,
    site: X,
    operations: readonly number[],
    group: readonly O[],
    translations: readonly (readonly number[])[],
    multiplicity: number,
    isGeneral: boolean,
  ) {
    if (token !== GIVEN) {
      throw new TypeError('SiteSymmetry: a site symmetry is given by siteSymmetry(x) of a group');
    }
    this.site = site;
    this.operations = operations;
    this.group = Object.freeze([...group]);
    this.translations = translations;
    this.multiplicity = multiplicity;
    this.isGeneral = isGeneral;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link SiteSymmetry.toJSON} writes: the fields, the site as the
   * JSON form of its class, which `siteType` names, the operations of the group as the JSON
   * forms of `SymOp`.
   *
   * @throws TypeError where `json` is no object of the fields of their types; the errors of
   * {@link Uvw.fromJSON}, {@link Hkl.fromJSON} and {@link SymOp.fromJSON}.
   * @example
   * ```ts
   * import { CrystalClass, Hkl, SiteSymmetry } from 'symcrys';
   *
   * const site = CrystalClass.of('-42m').defaultSetting().siteSymmetry(new Hkl(1, 1, 0));
   * SiteSymmetry.fromJSON(JSON.parse(JSON.stringify(site))).equals(site); // => true
   * ```
   */
  static fromJSON(json: unknown): SiteSymmetry<Site, AnyOp> {
    const operation = 'SiteSymmetry.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(
        json,
        'SiteSymmetry',
        '{ site, siteType, operations, group, translations, multiplicity, isGeneral }',
        operation,
      );
      const site = directionFromJSON(fields['siteType'], fields['site'], operation);
      const n = site.indices.length;
      if (site.indices.every((x) => x === 0)) {
        throw new RangeError(`${operation}: the site is the zero vector, which is no direction`);
      }
      const group = fields['group'];
      if (!Array.isArray(group)) {
        throw new TypeError(`${operation}: group must be an array, not ${describe(group)}`);
      }
      const operations = group.map((op: unknown) => SymOp.fromJSON(op));
      // The site-symmetry group of a direction holds point operations, all with or all without
      // time reversal, of the dimension of the site.
      const magnetic = operations[0]?.timeReversal() !== undefined;
      for (const op of operations) {
        if (op.translationPart() !== undefined || (op.timeReversal() !== undefined) !== magnetic) {
          throw new TypeError(
            `${operation}: the group of a direction holds point operations, all without or all ` +
              'with time reversal',
          );
        }
        if (op.linearPart().length !== n) {
          throw new RangeError(
            `${operation}: an operation of the group is of dimension ${op.linearPart().length}, ` +
              `the site of dimension ${n}`,
          );
        }
      }
      const translations = fields['translations'];
      if (
        !Array.isArray(translations) ||
        !translations.every((t) => Array.isArray(t) && t.every((x: unknown) => Number.isSafeInteger(x)))
      ) {
        throw new TypeError(
          `${operation}: translations must be an array of arrays of integers, not ` +
            describe(translations),
        );
      }
      if (translations.some((t: unknown[]) => t.length !== n)) {
        throw new RangeError(`${operation}: a translation is not of the dimension ${n} of the site`);
      }
      const indices = indicesOf(fields['operations'], 'operations', operation);
      if (indices.length !== operations.length || translations.length !== operations.length) {
        throw new RangeError(
          `${operation}: operations, group and translations hold one entry per operation of the ` +
            `site symmetry: ${indices.length}, ${operations.length} and ${translations.length}`,
        );
      }
      const multiplicity = fields['multiplicity'];
      if (!Number.isSafeInteger(multiplicity) || (multiplicity as number) < 1) {
        throw new TypeError(
          `${operation}: multiplicity must be a positive integer, not ${describe(multiplicity)}`,
        );
      }
      const isGeneral = fields['isGeneral'];
      if (typeof isGeneral !== 'boolean') {
        throw new TypeError(`${operation}: isGeneral must be a boolean, not ${describe(isGeneral)}`);
      }
      return given(
        SiteSymmetry,
        site,
        indices,
        operations,
        rows(translations as number[][]),
        multiplicity,
        isGeneral,
      ) as SiteSymmetry<Site, AnyOp>;
    });
  }

  /**
   * The point group of the site-symmetry group: its linear parts, identified as a point group of
   * the catalogue of the dimension of the site, with the change of basis (P, 0) that carries its
   * default setting onto them, and the correspondence, in the order of
   * {@link SiteSymmetry.group}.
   *
   * @throws a {@link SymcrysError} of the kind `NotAGroup` or `OrderExceeded` for a site
   * symmetry, read from a JSON form, whose linear parts are no group.
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * // The face (110) of -42m keeps the mirror normal to [1-10]: its point group is m.
   * const identified = CrystalClass.of('-42m').defaultSetting().siteSymmetry(new Hkl(1, 1, 0)).pointGroup();
   * identified.key().toString(); // => 'm'
   * ```
   */
  pointGroup(
    this: SiteSymmetry<Site, PointOp | AffineOp>,
  ): Identified<CrystalClass> | Identified<PlanePointGroup> | Identified<LinePointGroup>;
  pointGroup(
    this: SiteSymmetry<Site, AnyOp>,
  ): Identified<CrystalClass> | Identified<PlanePointGroup> | Identified<LinePointGroup>;
  pointGroup(
    this: SiteSymmetry<Site, AnyOp>,
  ): Identified<CrystalClass> | Identified<PlanePointGroup> | Identified<LinePointGroup> {
    const type = directionType(this.site, 'the site', 'SiteSymmetry.pointGroup');
    const fields = {
      site: (this.site as Direction).indices,
      operations: this.operations,
      group: this.group.map((op) => partsOf(op)),
      translations: this.translations,
      multiplicity: this.multiplicity,
      isGeneral: this.isGeneral,
    };
    return identifiedOf(
      call(() => native.site_symmetry_point_group(type === 'Hkl' ? 'hkl' : 'uvw', fields)),
    ) as Identified<CrystalClass> | Identified<PlanePointGroup> | Identified<LinePointGroup>;
  }

  /**
   * The JSON form: the fields, the site as the JSON form of its class, which `siteType` names,
   * which {@link SiteSymmetry.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LinePointGroup, Uvw } from 'symcrys';
   *
   * JSON.stringify(LinePointGroup.of('1').defaultSetting().siteSymmetry(new Uvw(1))); // => '{"site":{"indices":[1]},"siteType":"Uvw","operations":[0],"group":[{"linear":[[1]]}],"translations":[[0]],"multiplicity":1,"isGeneral":true}'
   * ```
   */
  toJSON(): {
    site: X;
    siteType: DirectionType;
    operations: readonly number[];
    group: readonly O[];
    translations: readonly (readonly number[])[];
    multiplicity: number;
    isGeneral: boolean;
  } {
    return {
      site: this.site,
      siteType: directionType(this.site, 'the site', 'SiteSymmetry.toJSON'),
      operations: this.operations,
      group: this.group,
      translations: this.translations,
      multiplicity: this.multiplicity,
      isGeneral: this.isGeneral,
    };
  }

  /**
   * Whether the two are the same site symmetry, field by field; a site of another class never
   * is.
   *
   * @throws TypeError where `other` is no `SiteSymmetry`.
   * @example
   * ```ts
   * import { CrystalClass, Hkl, Uvw } from 'symcrys';
   *
   * const s = CrystalClass.of('6mm').defaultSetting();
   * s.siteSymmetry(new Hkl(0, 0, 1)).equals(s.siteSymmetry(new Hkl(0, 0, 1))); // => true
   * s.siteSymmetry(new Hkl(0, 0, 1)).equals(s.siteSymmetry(new Uvw(0, 0, 1))); // => false
   * ```
   */
  equals(other: SiteSymmetry<Site, unknown>): boolean {
    const o = instance(other, SiteSymmetry, 'other', 'SiteSymmetry.equals') as SiteSymmetry<Site, unknown>;
    const sameSite =
      (this.site instanceof Uvw && o.site instanceof Uvw && this.site.equals(o.site)) ||
      (this.site instanceof Hkl && o.site instanceof Hkl && this.site.equals(o.site));
    return (
      sameSite &&
      sameNumbers(this.operations, o.operations) &&
      this.group.length === o.group.length &&
      this.group.every((op, i) => (op as SymOp).equals(o.group[i] as SymOp)) &&
      sameNumbers(this.translations, o.translations) &&
      this.multiplicity === o.multiplicity &&
      this.isGeneral === o.isGeneral
    );
  }
}

/** The orbit of a lattice direction or a face of the parts the crate gave. */
export function orbitOf(type: DirectionType, parts: unknown): OrbitEntry<Direction>[] {
  return (parts as readonly EntryParts[]).map(
    (p) => given(OrbitEntry, directionOf(type, p.image), numbers(p.operations)) as OrbitEntry<Direction>,
  );
}

/**
 * An entry of the orbit of a site: the image, and the 0-based indices of the operations that
 * map the given site onto it, ascending. `X` is the type of the site. A result that holds the
 * data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.OrbitEntry.html | OrbitEntry} of the
 * crate.
 * @example
 * ```ts
 * import { CrystalClass, Hkl } from 'symcrys';
 *
 * // The tetragonal prism {100} of 4/mmm.
 * CrystalClass.of('4/mmm').defaultSetting().orbit(new Hkl(1, 0, 0)).map((e) => String(e.image)); // => ['(100)', '(-100)', '(010)', '(0-10)']
 * ```
 */
export class OrbitEntry<X> {
  /**
   * The image, of a lattice direction or a face exactly as the operations give it.
   *
   * @example
   * ```ts
   * import { PlanePointGroup, Uvw } from 'symcrys';
   *
   * PlanePointGroup.of('3').defaultSetting().orbit(new Uvw(1, 0))[1]?.image.toString(); // => '[01]'
   * ```
   */
  readonly image: X;

  /**
   * The 0-based indices of the operations that map the given site onto the image, ascending.
   *
   * @example
   * ```ts
   * import { CrystalClass, Uvw } from 'symcrys';
   *
   * CrystalClass.of('mmm').defaultSetting().orbit(new Uvw(0, 0, 1)).map((e) => e.operations); // => [[0, 1, 6, 7], [2, 3, 4, 5]]
   * ```
   */
  readonly operations: readonly number[];

  private constructor(token: typeof GIVEN, image: X, operations: readonly number[]) {
    if (token !== GIVEN) {
      throw new TypeError('OrbitEntry: the entries of an orbit are given by orbit(x) of a group');
    }
    this.image = image;
    this.operations = operations;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link OrbitEntry.toJSON} writes: the image as the JSON form of its
   * class, which `imageType` names, and the operations.
   *
   * @throws TypeError where `json` is no object of the fields of their types.
   * @example
   * ```ts
   * import { OrbitEntry } from 'symcrys';
   *
   * const entry = OrbitEntry.fromJSON({ image: { indices: [1, 1] }, imageType: 'Uvw', operations: [0] });
   * String(entry.image); // => '[11]'
   * ```
   */
  static fromJSON(json: unknown): OrbitEntry<Site> {
    const operation = 'OrbitEntry.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(json, 'OrbitEntry', '{ image, imageType, operations }', operation);
      const image = directionFromJSON(fields['imageType'], fields['image'], operation);
      if (image.indices.every((x) => x === 0)) {
        throw new RangeError(`${operation}: the image is the zero vector, which is no direction`);
      }
      const operations = indicesOf(fields['operations'], 'operations', operation);
      if (operations.length === 0) {
        throw new RangeError(`${operation}: the operations of an entry are at least one`);
      }
      return given(OrbitEntry, image, operations) as OrbitEntry<Site>;
    });
  }

  /**
   * The JSON form: the image as the JSON form of its class, which `imageType` names, and the
   * operations, which {@link OrbitEntry.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LinePointGroup, Hkl } from 'symcrys';
   *
   * JSON.stringify(LinePointGroup.of('m').defaultSetting().orbit(new Hkl(1))[1]); // => '{"image":{"indices":[-1]},"imageType":"Hkl","operations":[1]}'
   * ```
   */
  toJSON(): { image: X; imageType: DirectionType; operations: readonly number[] } {
    return {
      image: this.image,
      imageType: directionType(this.image, 'the image', 'OrbitEntry.toJSON'),
      operations: this.operations,
    };
  }

  /**
   * Whether the two are the same entry, field by field; an image of another class never is.
   *
   * @throws TypeError where `other` is no `OrbitEntry`.
   * @example
   * ```ts
   * import { CrystalClass, Uvw } from 'symcrys';
   *
   * const [a, b] = CrystalClass.of('2').defaultSetting().orbit(new Uvw(1, 0, 0));
   * a?.equals(a); // => true
   * a?.equals(b!); // => false
   * ```
   */
  equals(other: OrbitEntry<unknown>): boolean {
    const o = instance(other, OrbitEntry, 'other', 'OrbitEntry.equals') as OrbitEntry<unknown>;
    const sameImage =
      (this.image instanceof Uvw && o.image instanceof Uvw && this.image.equals(o.image)) ||
      (this.image instanceof Hkl && o.image instanceof Hkl && this.image.equals(o.image));
    return sameImage && sameNumbers(this.operations, o.operations);
  }
}

/** The point group identified of the parts the crate gave. */
export function identifiedOf(value: unknown): Identified<PointGroupKey> {
  const parts = value as IdentifiedParts;
  const key = keyOf(parts.family as Family, parts.key) as PointGroupKey;
  return given(
    Identified,
    key,
    parts.setting === undefined ? undefined : settingOf(key, parts.setting),
    given(CoordinateChange, parts.change),
    numbers(parts.correspondence),
  ) as Identified<PointGroupKey>;
}

/**
 * A point group identified as a point group of the catalogue: its key, the setting whose
 * operations the operations identified are, the change of basis (P, 0) that carries the default
 * setting onto them, and the correspondence of the operations. `K` is the type of the key. A
 * result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.Identified.html | Identified} of the
 * crate.
 * @example
 * ```ts
 * import { CrystalClass, Hkl } from 'symcrys';
 *
 * const surface = CrystalClass.of('m-3m').defaultSetting().siteSymmetry(new Hkl(0, 0, 1)).pointGroup();
 * surface.key().toString(); // => '4mm'
 * surface.setting()?.isDefault(); // => true
 * ```
 */
export class Identified<K extends PointGroupKey> {
  readonly #key: K;
  readonly #setting: Setting<K> | undefined;
  readonly #change: CoordinateChange;
  readonly #correspondence: readonly number[];

  private constructor(
    token: typeof GIVEN,
    key: K,
    setting: Setting<K> | undefined,
    change: CoordinateChange,
    correspondence: readonly number[],
  ) {
    if (token !== GIVEN) {
      throw new TypeError('Identified: a group is identified by the crate, as pointGroup() of a site symmetry');
    }
    this.#key = key;
    this.#setting = setting;
    this.#change = change;
    this.#correspondence = correspondence;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link Identified.toJSON} writes, `{ key, setting?, change,
   * correspondence }`, in the family `type`: the key and the setting as their JSON forms, the
   * change as that of a `CoordinateChange`.
   *
   * @throws TypeError where `type` is no class of keys or `json` no object of the fields of their
   * types; the errors of the `fromJSON` of the key, {@link Setting.fromJSON} and
   * {@link CoordinateChange.fromJSON}.
   * @example
   * ```ts
   * import { CrystalClass, Hkl, Identified } from 'symcrys';
   *
   * const identified = CrystalClass.of('mmm').defaultSetting().siteSymmetry(new Hkl(1, 1, 0)).pointGroup();
   * Identified.fromJSON(CrystalClass, JSON.parse(JSON.stringify(identified))).equals(identified); // => true
   * ```
   */
  static fromJSON<K extends PointGroupKey>(type: { readonly prototype: K }, json: unknown): Identified<K> {
    const operation = 'Identified.fromJSON';
    return within(operation, () => {
      const family = familyOfType(type, 'the class of keys', operation);
      const fields = jsonObject(
        json,
        'Identified',
        '{ key, setting?, change, correspondence }',
        operation,
      );
      for (const name of ['key', 'setting']) {
        const value = fields[name];
        if (typeof value !== 'string' && (name === 'key' || value !== undefined)) {
          throw new TypeError(`${operation}: ${name} must be a string, not ${describe(value)}`);
        }
      }
      const key = keyOf(family, call(() => native.key_from_json(family, fields['key']))) as K;
      const setting =
        fields['setting'] === undefined ? undefined : Setting.fromJSON(type, fields['setting']);
      if (setting !== undefined && setting.key() !== key) {
        throw new RangeError(
          `${operation}: the setting ${String(setting)} is one of ${String(setting.key())}, ` +
            `not of the key ${String(key)}`,
        );
      }
      const change = CoordinateChange.fromJSON(fields['change']);
      const dimension = DIMENSIONS[family];
      if (change.linearPart().length !== dimension) {
        throw new RangeError(
          `${operation}: the change is of dimension ${change.linearPart().length}, the groups of ` +
            `the family of dimension ${dimension}`,
        );
      }
      const correspondence = indicesOf(fields['correspondence'], 'correspondence', operation);
      const order = key.order();
      if (correspondence.length !== order || correspondence.some((i) => i >= order)) {
        throw new RangeError(
          `${operation}: the correspondence holds, for each of the ${order} operations of ` +
            `${String(key)}, the index of an operation of its default setting, from 0 to ${order - 1}`,
        );
      }
      return given(Identified, key, setting, change, correspondence) as Identified<K>;
    });
  }

  /**
   * The point group of the catalogue.
   *
   * @example
   * ```ts
   * import { PlanePointGroup, Uvw } from 'symcrys';
   *
   * // The direction [10] of the plane, in the mirror line of 2mm, keeps the reflection of the line.
   * PlanePointGroup.of('2mm').defaultSetting().siteSymmetry(new Uvw(1, 0)).pointGroup().key().toString(); // => 'm'
   * ```
   */
  key(): K {
    return this.#key;
  }

  /**
   * The setting whose operations the operations identified are; `undefined` for operations that
   * are those of the group in another basis of the lattice.
   *
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * CrystalClass.of('m-3m').defaultSetting().siteSymmetry(new Hkl(1, 1, 1)).pointGroup().setting()?.toString(); // => '3 m, rhombohedral axes'
   * ```
   */
  setting(): Setting<K> | undefined {
    return this.#setting;
  }

  /**
   * The change of basis (P, 0) that carries the default setting onto the operations identified;
   * the identity where they are those of the default setting.
   *
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * CrystalClass.of('m-3m').defaultSetting().siteSymmetry(new Hkl(0, 0, 1)).pointGroup().change().linearPart().map((r) => r.map(String)); // => [['1', '0', '0'], ['0', '1', '0'], ['0', '0', '1']]
   * ```
   */
  change(): CoordinateChange {
    return this.#change;
  }

  /**
   * For each operation identified, in its order, the 0-based index of the operation of the
   * default setting that the change carries onto it.
   *
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * CrystalClass.of('4/mmm').defaultSetting().siteSymmetry(new Hkl(0, 0, 1)).pointGroup().correspondence().length; // => 8
   * ```
   */
  correspondence(): readonly number[] {
    return this.#correspondence;
  }

  /**
   * The JSON form: the key and the setting as their JSON forms, the change as that of a
   * `CoordinateChange`, and the correspondence, which {@link Identified.fromJSON} reads in the
   * family of the key.
   *
   * @example
   * ```ts
   * import { LinePointGroup, Hkl } from 'symcrys';
   *
   * JSON.stringify(LinePointGroup.of('m').defaultSetting().siteSymmetry(new Hkl(1)).pointGroup()); // => '{"key":"1","setting":"1","change":{"linear":[[{"numerator":1,"denominator":1}]],"shift":[{"numerator":0,"denominator":1}]},"correspondence":[0]}'
   * ```
   */
  toJSON(): { key: K; setting?: Setting<K>; change: CoordinateChange; correspondence: readonly number[] } {
    return {
      key: this.#key,
      ...(this.#setting === undefined ? {} : { setting: this.#setting }),
      change: this.#change,
      correspondence: this.#correspondence,
    };
  }

  /**
   * Whether the two are the same identification, field by field; groups of different families
   * never are.
   *
   * @throws TypeError where `other` is no `Identified`.
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * const s = CrystalClass.of('m-3m').defaultSetting();
   * s.siteSymmetry(new Hkl(1, 0, 0)).pointGroup().equals(s.siteSymmetry(new Hkl(0, 0, 1)).pointGroup()); // => false
   * ```
   */
  equals(other: Identified<PointGroupKey>): boolean {
    const o = instance(other, Identified, 'other', 'Identified.equals') as Identified<PointGroupKey>;
    const sameSetting =
      this.#setting === undefined
        ? o.#setting === undefined
        : o.#setting !== undefined && this.#setting.equals(o.#setting);
    return (
      familyOf(o.#key) === familyOf(this.#key) &&
      o.#key === this.#key &&
      sameSetting &&
      this.#change.equals(o.#change) &&
      sameNumbers(this.#correspondence, o.#correspondence)
    );
  }
}

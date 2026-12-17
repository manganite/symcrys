// The class `Setting` (`crates/MAPPING.md`, "Keys and settings", rule G, decisions 3, 6 and 11):
// a setting of a group of the catalogue, an immutable value of its key and its 1-based index,
// which it passes to the native module with each question; the native module asks the crate for
// the setting of the key and the index, and every answer is the crate's. A method that the crate
// gives some families only is typed on its receiver, and refused for another family with a
// `TypeError`.

import * as native from '../pkg/symcrys_wasm.js';
import type { CellRestrictions, UniqueAxis } from './cells.js';
import { call } from './errors.js';
import type { CatalogueKey, Family, LinePointGroup, PlanePointGroup, PointGroupKey } from './keys.js';
import { CrystalClass, familyOf, familyOfType, keyOf } from './keys.js';
import { operationsOf } from './operations.js';
import type { PointOp } from './operations.js';
import { rows } from './arguments.js';
import { descriptionsOf, positionsOf } from './descriptions.js';
import type { OperationDescription, SymmetryPosition } from './descriptions.js';
import { formsOf } from './forms.js';
import type { CrystalForm } from './forms.js';
import { Hkl, Uvw } from './indices.js';
import { orbitOf, siteSymmetryOf } from './sites.js';
import type { OrbitEntry, SiteSymmetry } from './sites.js';
import { GIVEN, describe, frozen, given } from './values.js';
import type {
  CrystalFormType,
  LatticeAxes,
  LineCrystalFormType,
  PlaneCrystalFormType,
} from './vocabulary.js';

/** The setting of a key and a 1-based index that the crate gave. */
export function settingOf<K extends CatalogueKey>(key: K, index: number): Setting<K> {
  return given(Setting, key, index) as Setting<K>;
}

/** The setting of the key and the index the crate gave, of the family the caller named. */
function settingOfParts<K extends CatalogueKey>(
  family: Family,
  parts: { key: string; index: number },
): Setting<K> {
  return settingOf(keyOf(family, parts.key) as K, parts.index);
}

/**
 * A setting of a group of the catalogue: the group placed in a coordinate system, one of those
 * ITC prints, numbered from 1, setting 1 being ITC's default. An immutable value of its key and
 * its index, compared with {@link Setting.equals}; written as its full symbol, with a qualifier
 * where that alone names another setting (`3 2, rhombohedral axes`).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.Setting.html | Setting} of the
 * crate.
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * const setting = CrystalClass.of('-42m').setting(2);
 * setting.symbol(); // => '-4m2'
 * setting.index(); // => 2
 * String(setting); // => '-4 m 2'
 * ```
 */
export class Setting<K extends CatalogueKey> {
  readonly #key: K;
  readonly #index: number;

  private constructor(token: typeof GIVEN, key: K, index: number) {
    if (token !== GIVEN) {
      throw new TypeError(
        'Setting: a setting is made by its key (settings(), setting(index), settingWith(query)) ' +
          'or by Setting.parse(K, text)',
      );
    }
    this.#key = key;
    this.#index = index;
    Object.freeze(this);
  }

  /**
   * The setting of the family `type` that a text names, as the crate reads it: its full or
   * short symbol, with or without spaces, or the key for the default, and for a crystal class
   * after a comma `hexagonal axes`, `rhombohedral axes` or `unique axis` and its letter. It reads
   * what {@link Setting.toString} writes back as the same setting.
   *
   * @throws TypeError where `type` is no class of keys or `text` no string; a
   * {@link SymcrysError} of the kind `Parse` for a text of no setting, `Ambiguous` for a symbol of
   * several settings without the default.
   * @example
   * ```ts
   * import { CrystalClass, Setting } from 'symcrys';
   *
   * const setting = Setting.parse(CrystalClass, '3 2, rhombohedral axes');
   * setting.index(); // => 3
   * setting.key() === CrystalClass.of('32'); // => true
   * ```
   */
  static parse<K extends CatalogueKey>(type: { readonly prototype: K }, text: string): Setting<K> {
    const family = familyOfType(type, 'the class of keys', 'Setting.parse');
    return settingOfParts(family, call(() => native.setting_parse(family, text)));
  }

  /**
   * Reads the JSON form that {@link Setting.toJSON} writes, the text of the setting, in the
   * family `type`, as {@link Setting.parse} reads it.
   *
   * @throws TypeError where `type` is no class of keys or `json` no string; the errors of
   * {@link Setting.parse}.
   * @example
   * ```ts
   * import { PlanePointGroup, Setting } from 'symcrys';
   *
   * Setting.fromJSON(PlanePointGroup, JSON.parse('"3 1 m"')).symbol(); // => '31m'
   * ```
   */
  static fromJSON<K extends CatalogueKey>(type: { readonly prototype: K }, json: unknown): Setting<K> {
    const family = familyOfType(type, 'the class of keys', 'Setting.fromJSON');
    return settingOfParts(family, call(() => native.setting_from_json(family, json)));
  }

  /**
   * The group, the key of the setting.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('mm2').setting(2).key() === CrystalClass.of('mm2'); // => true
   * ```
   */
  key(): K {
    return this.#key;
  }

  /**
   * The 1-based index of the setting among those of its group.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('mm2').settingWith({ symbol: 'm2m' }).index(); // => 3
   * ```
   */
  index(): number {
    return this.#index;
  }

  /**
   * Whether it is the default setting, setting 1.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4mm').defaultSetting().isDefault(); // => true
   * ```
   */
  isDefault(): boolean {
    return call(() => native.setting_is_default(this.#family(), this.#symbol(), this.#index));
  }

  /**
   * The short Hermann–Mauguin symbol of the setting, which names its orientation (`-4m2`,
   * `31m`, `1 1 2`).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').defaultSetting().symbol(); // => '-3m1'
   * ```
   */
  symbol(): string {
    return call(() => native.setting_symbol(this.#family(), this.#symbol(), this.#index));
  }

  /**
   * The full Hermann–Mauguin symbol of the setting, its positions separated by single spaces
   * (ITA 2016 § 2.1.3.4, pp. 151–152).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').defaultSetting().fullSymbol(); // => '-3 2/m 1'
   * ```
   */
  fullSymbol(): string {
    return call(() => native.setting_full_symbol(this.#family(), this.#symbol(), this.#index));
  }

  /**
   * The operations of the setting, in the basis of its conventional coordinate system: of a
   * point group its matrices W, in ITA's order of the general position (ITA 2016 Tables 3.2.3.1
   * and 3.2.3.2) for a setting ITA prints.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('4mm').defaultSetting().operations().map(String); // => ['x,y', '-x,-y', '-y,x', 'y,-x', '-x,y', 'x,-y', 'y,x', '-y,-x']
   * ```
   */
  operations(this: Setting<PointGroupKey>): PointOp[] {
    return operationsOf(
      call(() => native.setting_operations(this.#family(), this.#symbol(), this.#index)),
    ) as PointOp[];
  }

  /**
   * The generators of the setting, in their order: of a crystal class ITA's selected generators
   * of the symmorphic space group of the setting, as matrices W.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4/mmm').defaultSetting().generators().map(String); // => ['-x,-y,z', '-y,x,z', '-x,y,-z', '-x,-y,-z']
   * ```
   */
  generators(this: Setting<PointGroupKey>): PointOp[] {
    return operationsOf(
      call(() => native.setting_generators(this.#family(), this.#symbol(), this.#index)),
    ) as PointOp[];
  }

  /**
   * The lattice basis B of the setting in the Cartesian frame of the crate, its columns the
   * basis vectors: the identity, but for hexagonal axes the hexagonal basis of edges 1, whose
   * first two columns are (1, 0) and (−1/2, √3/2) in the plane of x and y, and for rhombohedral
   * axes the obverse basis of that hexagonal cell (ITA 2016 Table 1.5.1.1, p. 78).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4mm').defaultSetting().latticeBasis(); // => [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
   * ```
   */
  latticeBasis(this: Setting<PointGroupKey>): readonly (readonly number[])[] {
    return rows(
      call(() => native.setting_lattice_basis(this.#family(), this.#symbol(), this.#index)),
    );
  }

  /**
   * The restrictions on the parameters of the conventional cell of the setting (ITA 2016 Table
   * 2.1.1.1, p. 143).
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('2').defaultSetting().cellRestrictions(); // => { parameters: ['A', 'B', 'Gamma'], equal: [], fixedAngles: [], nonAcute: ['Gamma'] }
   * ```
   */
  cellRestrictions(this: Setting<PointGroupKey>): CellRestrictions {
    return frozen(
      call(() =>
        native.setting_cell_restrictions(this.#family(), this.#symbol(), this.#index),
      ) as CellRestrictions,
    );
  }

  /**
   * The axes of a setting of a trigonal or hexagonal class: hexagonal where c is the threefold
   * or sixfold axis, rhombohedral otherwise; `undefined` for the other classes.
   *
   * @throws TypeError for a setting of a group of another family.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('3').setting(2).axes(); // => 'Rhombohedral'
   * CrystalClass.of('mmm').defaultSetting().axes(); // => undefined
   * ```
   */
  axes(this: Setting<CrystalClass>): LatticeAxes | undefined {
    this.#only('CrystalClass', 'Setting.axes');
    return call(() => native.setting_axes(this.#symbol(), this.#index)) as LatticeAxes | undefined;
  }

  /**
   * The unique axis of a setting of a monoclinic class: the basis vector along the twofold axis
   * or normal to the mirror plane; `undefined` for the other classes.
   *
   * @throws TypeError for a setting of a group of another family.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('2').defaultSetting().uniqueAxis(); // => 'B'
   * ```
   */
  uniqueAxis(this: Setting<CrystalClass>): UniqueAxis | undefined {
    this.#only('CrystalClass', 'Setting.uniqueAxis');
    return call(() => native.setting_unique_axis(this.#symbol(), this.#index)) as
      | UniqueAxis
      | undefined;
  }

  /**
   * The descriptions of the operations, in their order: of a point group the data of their Seitz
   * symbols (ITA 2016 § 1.4.2.2, pp. 51–53), the axis the symmetry direction of the setting along
   * it.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').defaultSetting().describeOperations().map(String); // => ['1', '3+_001', '3-_001', '2_110', '2_100', '2_010', '-1', '-3+_001', '-3-_001', 'm_110', 'm_100', 'm_010']
   * ```
   */
  describeOperations(this: Setting<PointGroupKey>): OperationDescription[] {
    return descriptionsOf(
      call(() => native.setting_describe_operations(this.#family(), this.#symbol(), this.#index)),
    );
  }

  /**
   * Every position of the symmetry directions of the setting (ITA 2016 Table 2.1.3.1, p. 151),
   * with the entry of the full symbol at it and the elements along each of its directions. A
   * triclinic class and an oblique plane point group have none.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').defaultSetting().symmetryDirections().map((p) => p.symbol); // => ['m', '1']
   * ```
   */
  symmetryDirections(this: Setting<PointGroupKey>): SymmetryPosition[] {
    return positionsOf(
      call(() => native.setting_symmetry_directions(this.#family(), this.#symbol(), this.#index)),
    );
  }

  /**
   * The site symmetry of a lattice direction or a face under the point group: the operations
   * that fix it, and its multiplicity, the number of equivalent directions or faces (ITA 2016
   * Table 3.2.3.2, pp. 745–769).
   *
   * @throws TypeError where `x` is no `Uvw` or `Hkl`; a `RangeError` for one of another
   * dimension; a {@link SymcrysError} of the kind `ZeroVector` for the zero vector.
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * // The cube, the rhomb-dodecahedron and the octahedron of m-3m.
   * const s = CrystalClass.of('m-3m').defaultSetting();
   * [new Hkl(1, 0, 0), new Hkl(1, 1, 0), new Hkl(1, 1, 1)].map((h) => s.siteSymmetry(h).multiplicity); // => [6, 12, 8]
   * ```
   */
  siteSymmetry(this: Setting<PointGroupKey>, x: Uvw): SiteSymmetry<Uvw, PointOp>;
  siteSymmetry(this: Setting<PointGroupKey>, x: Hkl): SiteSymmetry<Hkl, PointOp>;
  siteSymmetry(this: Setting<PointGroupKey>, x: Uvw | Hkl): SiteSymmetry<Uvw | Hkl, PointOp> {
    const [kind, type] = siteKind(x, 'Setting.siteSymmetry');
    return siteSymmetryOf(
      type,
      call(() =>
        native.setting_site_symmetry(this.#family(), this.#symbol(), this.#index, kind, x.indices),
      ),
    );
  }

  /**
   * The orbit of a lattice direction or a face under the point group: one entry per image, in
   * the order of the operations, the given one first, each with the operations that map it onto
   * the entry; its length is the multiplicity of the site symmetry.
   *
   * @throws TypeError where `x` is no `Uvw` or `Hkl`; a `RangeError` for one of another
   * dimension; a {@link SymcrysError} of the kind `ZeroVector` for the zero vector.
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * // The rhombohedron {101} of -3m in hexagonal axes.
   * CrystalClass.of('-3m').defaultSetting().orbit(new Hkl(1, 0, 1)).map((e) => String(e.image)); // => ['(101)', '(-111)', '(0-11)', '(01-1)', '(1-1-1)', '(-10-1)']
   * ```
   */
  orbit(this: Setting<PointGroupKey>, x: Uvw): OrbitEntry<Uvw>[];
  orbit(this: Setting<PointGroupKey>, x: Hkl): OrbitEntry<Hkl>[];
  orbit(this: Setting<PointGroupKey>, x: Uvw | Hkl): OrbitEntry<Uvw | Hkl>[] {
    const [kind, type] = siteKind(x, 'Setting.orbit');
    return orbitOf(
      type,
      call(() => native.setting_orbit(this.#family(), this.#symbol(), this.#index, kind, x.indices)),
    );
  }

  /**
   * The crystal forms of the setting, in the order of ITA 2016 Table 3.2.3.2 (pp. 745–769), each
   * position by its letter from the general one, its basic forms before its limiting forms; in
   * the plane the edge forms (Table 3.2.3.1, pp. 742–744), on the line the pedion and the
   * pinacoid.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-42m').defaultSetting().crystalForms().map((f) => f.formType()); // => ['TetragonalScalenohedron', 'DitetragonalPrism', 'TetragonalDipyramid', 'TetragonalDisphenoid', 'TetragonalPrism', 'TetragonalPrism', 'Pinacoid']
   * ```
   */
  crystalForms(this: Setting<CrystalClass>): CrystalForm<CrystalFormType>[];
  crystalForms(this: Setting<PlanePointGroup>): CrystalForm<PlaneCrystalFormType>[];
  crystalForms(this: Setting<LinePointGroup>): CrystalForm<LineCrystalFormType>[];
  crystalForms(
    this: Setting<PointGroupKey>,
  ): CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType>[];
  crystalForms(
    this: Setting<PointGroupKey>,
  ): CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType>[] {
    return formsOf(
      call(() => native.setting_crystal_forms(this.#family(), this.#symbol(), this.#index)),
    );
  }

  /**
   * The text form: the full symbol, followed after a comma by a qualifier exactly where the full
   * symbol alone names another setting, which {@link Setting.parse} reads back as the same
   * setting.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('32').setting(3).toString(); // => '3 2, rhombohedral axes'
   * ```
   */
  toString(): string {
    return call(() => native.setting_to_string(this.#family(), this.#symbol(), this.#index));
  }

  /**
   * The JSON form, the text of the setting, which {@link Setting.fromJSON} reads in the family
   * of its key.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * JSON.stringify(CrystalClass.of('m').setting(2)); // => '"1 1 m"'
   * ```
   */
  toJSON(): string {
    return this.toString();
  }

  /**
   * Whether the two are the same setting: the same key, compared by `===`, and the same index.
   * Settings of groups of different families never are.
   *
   * @throws TypeError where `other` is no `Setting`.
   * @example
   * ```ts
   * import { CrystalClass, Setting } from 'symcrys';
   *
   * Setting.parse(CrystalClass, '-4 m 2').equals(CrystalClass.of('-42m').setting(2)); // => true
   * ```
   */
  equals(other: Setting<CatalogueKey>): boolean {
    if (!(other instanceof Setting)) {
      throw new TypeError(`Setting.equals: other must be a Setting, not ${describe(other)}`);
    }
    return other.#key === this.#key && other.#index === this.#index;
  }

  /** The family of the key. */
  #family(): Family {
    return familyOf(this.#key);
  }

  /** The symbol of the key. */
  #symbol(): string {
    return this.#key.toString();
  }

  /** Refuses a call of `operation` that the crate gives the settings of `family` only. */
  #only(family: Family, operation: string): void {
    const own = this.#family();
    if (own !== family) {
      throw new TypeError(
        `${operation}: is asked of the settings of a ${family}; this is a setting of a ${own}`,
      );
    }
  }
}

/** The kind of a site that a caller passes to `operation`, as the native module and the JSON
 * forms name it: a `TypeError` for a value that is no `Uvw` or `Hkl`. */
function siteKind(x: unknown, operation: string): ['uvw', 'Uvw'] | ['hkl', 'Hkl'] {
  if (x instanceof Uvw) return ['uvw', 'Uvw'];
  if (x instanceof Hkl) return ['hkl', 'Hkl'];
  throw new TypeError(`${operation}: x must be a Uvw or a Hkl, not ${describe(x)}`);
}

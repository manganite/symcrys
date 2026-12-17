// The class `Setting` (`crates/MAPPING.md`, "Keys and settings", rule G, decisions 3, 6 and 11):
// a setting of a group of the catalogue, an immutable value of its key and its 1-based index,
// which it passes to the native module with each question, the key by its ordinal; the native module asks the crate for
// the setting of the key and the index, and every answer is the crate's. A method that the crate
// gives some families only is typed on its receiver, and refused for another family with a
// `TypeError` before the native module is called (decision 23).

import * as native from '../pkg/symcrys_wasm.js';
import type { CellAngle, CellParameter, CellRestrictions, UniqueAxis } from './cells.js';
import { call } from './errors.js';
import { Flat } from './flat.js';
import type {
  AffineGroupKey,
  CatalogueKey,
  Family,
  FriezeGroup,
  LineGroup,
  LinePointGroup,
  PlaneGroup,
  PlanePointGroup,
  PointGroupKey,
} from './keys.js';
import {
  AFFINE_FAMILIES,
  CrystalClass,
  GROUPS_OF,
  POINT_FAMILIES,
  TENSOR_FAMILIES,
  familyOf,
  familyOfType,
  keyOf,
  pointFamilyOf,
  positionOf,
} from './keys.js';
import { operationsOf } from './operations.js';
import type { AffineOp, PointOp } from './operations.js';
import { exact, exactness, options as optionsOf } from './arguments.js';
import { affineDescriptionsOf, descriptionsOf, positionsOf } from './descriptions.js';
import type {
  AffineOperationDescription,
  OperationDescription,
  SymmetryPosition,
} from './descriptions.js';
import { elementsOf, unitOf } from './elements.js';
import type { AsymmetricUnit, SymmetryElement } from './elements.js';
import { formsOf } from './forms.js';
import type { CrystalForm } from './forms.js';
import { Hkl, Uvw } from './indices.js';
import { Lattice } from './lattice.js';
import { distancesOf, wyckoffPositionOf, wyckoffPositionsOf } from './positions.js';
import type { WyckoffDistance, WyckoffPosition } from './positions.js';
import type { Rational } from './rational.js';
import { orbitOf, siteSymmetryOf } from './sites.js';
import { cartesianGroupOf, cartesianOperationsOf } from './cartesian.js';
import type { CartesianGroup, CartesianOp } from './cartesian.js';
import { pointGroupMapOf } from './groups.js';
import type { PointGroupMap } from './groups.js';
import type { OrbitEntry, Point, Site, SiteSymmetry } from './sites.js';
import { specArgument, tensorFormOf } from './tensors.js';
import type { TensorForm, TensorSpec } from './tensors.js';
import { GIVEN, describe, given } from './values.js';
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

/** The setting of a result of the crate, the ordinal of its key and its index, of the family
 * named. */
function settingOfData<K extends CatalogueKey>(family: Family, data: Float64Array): Setting<K> {
  return Flat.read(data, (r) => {
    const key = keyOf(family, r.number()) as K;
    return settingOf(key, r.number());
  });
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
  /** The family of the key, by which the native module chooses its type. */
  readonly #keyFamily: Family;
  /** The ordinal of the key, by which the native module reads it. */
  readonly #keyOrdinal: number;

  private constructor(token: typeof GIVEN, key: K, index: number) {
    if (token !== GIVEN) {
      throw new TypeError(
        'Setting: a setting is made by its key (settings(), setting(index), settingWith(query)) ' +
          'or by Setting.parse(K, text)',
      );
    }
    this.#key = key;
    this.#index = index;
    this.#keyFamily = familyOf(key);
    this.#keyOrdinal = positionOf(key);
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
    return settingOfData(family, call(() => native.setting_parse(family, text)));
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
    return settingOfData(family, call(() => native.setting_from_json(family, json)));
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
    return call(() => native.setting_is_default(this.#family(), this.#ordinal(), this.#index));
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
    return call(() => native.setting_symbol(this.#family(), this.#ordinal(), this.#index));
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
    return call(() => native.setting_full_symbol(this.#family(), this.#ordinal(), this.#index));
  }

  /**
   * The operations of the setting, in the basis of its conventional coordinate system: of a
   * point group its matrices W, in ITA's order of the general position (ITA 2016 Tables 3.2.3.1
   * and 3.2.3.2) for a setting ITA prints; of a group with translations the operations (W, w) of
   * its general position, those of the (0,…,0)+ set and of each centring, in the printed order,
   * the translation parts in [0, 1).
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('4mm').defaultSetting().operations().map(String); // => ['x,y', '-x,-y', '-y,x', 'y,-x', '-x,y', 'x,-y', 'y,x', '-y,-x']
   * ```
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // p2mg (ITA 2016, p. 182).
   * PlaneGroup.of('p2mg').defaultSetting().operations().map(String); // => ['x,y', '-x,-y', '-x+1/2,y', 'x+1/2,-y']
   * ```
   */
  operations(this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>): PointOp[];
  operations(this: Setting<AffineGroupKey>): AffineOp[];
  operations(this: Setting<CatalogueKey>): (PointOp | AffineOp)[] {
    return operationsOf(
      call(() => native.setting_operations(this.#family(), this.#ordinal(), this.#index)),
    ) as (PointOp | AffineOp)[];
  }

  /**
   * The generators of the setting, in their order: of a crystal class ITA's selected generators
   * of the symmorphic space group of the setting, as matrices W; of a group with translations
   * the generators ITA selects, without the identity and the lattice translations, a centring
   * translation kept.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4/mmm').defaultSetting().generators().map(String); // => ['-x,-y,z', '-y,x,z', '-x,y,-z', '-x,-y,-z']
   * ```
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // c2mm: t(1/2,1/2); (2); (3) (ITA 2016, p. 184).
   * PlaneGroup.of('c2mm').defaultSetting().generators().map(String); // => ['x+1/2,y+1/2', '-x,-y', '-x,y']
   * ```
   */
  generators(this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>): PointOp[];
  generators(this: Setting<AffineGroupKey>): AffineOp[];
  generators(this: Setting<CatalogueKey>): (PointOp | AffineOp)[] {
    return operationsOf(
      call(() => native.setting_generators(this.#family(), this.#ordinal(), this.#index)),
    ) as (PointOp | AffineOp)[];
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
    this.#of(POINT_FAMILIES, 'Setting.latticeBasis');
    return Flat.read(
      call(() => native.setting_lattice_basis(this.#family(), this.#ordinal(), this.#index)),
      (r) => r.rows(),
    );
  }

  /**
   * The operations as Cartesian matrices R = B·W·B⁻¹ in the Cartesian frame of the crate, in the
   * order of {@link Setting.operations}: x ∥ a, y ∥ b, z ∥ c, but for hexagonal axes b at 120°
   * from a in the plane of x and y, and rhombohedral axes the obverse ones of that hexagonal cell.
   * Computed exactly and correctly rounded.
   *
   * @throws TypeError for a setting of a group with translations.
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * // The threefold rotation of the plane, by +120°.
   * const three = PlanePointGroup.of('3').defaultSetting().cartesianOperations()[1];
   * three?.matrix(); // => [[-0.5, -Math.sqrt(3) / 2], [Math.sqrt(3) / 2, -0.5]]
   * ```
   */
  cartesianOperations(this: Setting<PointGroupKey>): CartesianOp[] {
    this.#of(POINT_FAMILIES, 'Setting.cartesianOperations');
    return cartesianOperationsOf(
      call(() => native.setting_cartesian_operations(this.#family(), this.#ordinal(), this.#index)),
    ) as CartesianOp[];
  }

  /**
   * The Cartesian operations of the setting ({@link Setting.cartesianOperations}) as a Cartesian
   * group, in their order, so that its indices are those of the setting: it answers the
   * questions of a Cartesian direction within a tolerance. A handle to static data of the crate.
   *
   * @throws TypeError for a setting of a group with translations.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * // 10⁻⁶ from the twofold axis along z of mmm.
   * const site = CrystalClass.of('mmm').defaultSetting().cartesianGroup().siteSymmetry([1e-6, 0, 1]);
   * [site.operations.length, site.multiplicity]; // => [4, 2]
   * ```
   */
  cartesianGroup(this: Setting<PointGroupKey>): CartesianGroup {
    this.#of(POINT_FAMILIES, 'Setting.cartesianGroup');
    return cartesianGroupOf(
      call(() => native.setting_cartesian_group(this.#family(), this.#ordinal(), this.#index)),
    );
  }

  /**
   * The point group of a group with translations and the map of its operations onto it,
   * (W, w) ↦ W, whose operations are those of the setting of its point group
   * ({@link Setting.pointGroup}): the questions of lattice directions and faces of the group are
   * asked of it. A handle to static data of the crate.
   *
   * @throws TypeError for a setting of a point group.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // c2mm: four linear parts, each the part of two operations modulo ℤ².
   * const map = PlaneGroup.of('c2mm').defaultSetting().pointGroupMap();
   * [map.operations().length, map.coset(2)]; // => [4, [2, 6]]
   * ```
   */
  pointGroupMap(this: Setting<AffineGroupKey>): PointGroupMap {
    this.#of(AFFINE_FAMILIES, 'Setting.pointGroupMap');
    return pointGroupMapOf(
      call(() => native.setting_point_group_map(this.#family(), this.#ordinal(), this.#index)),
      () => this.operations(),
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
    this.#of(POINT_FAMILIES, 'Setting.cellRestrictions');
    return Flat.read(
      call(() => native.setting_cell_restrictions(this.#family(), this.#ordinal(), this.#index)),
      (r) => {
        const parameters = r.frozenList((t) => t.text() as CellParameter);
        const equal = r.frozenList((t) => t.frozenList((u) => u.text() as CellParameter));
        const fixedAngles = r.frozenList((t) => {
          const angle = t.text() as CellAngle;
          return Object.freeze([angle, t.number()] as const);
        });
        const nonAcute = r.frozenList((t) => t.text() as CellAngle);
        return Object.freeze({ parameters, equal, fixedAngles, nonAcute });
      },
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
    return call(() => native.setting_axes(this.#ordinal(), this.#index)) as LatticeAxes | undefined;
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
    return call(() => native.setting_unique_axis(this.#ordinal(), this.#index)) as
      | UniqueAxis
      | undefined;
  }

  /**
   * The descriptions of the operations, in their order: of a point group the data of their Seitz
   * symbols (ITA 2016 § 1.4.2.2, pp. 51–53), the axis the symmetry direction of the setting along
   * it; of a group with translations as ITA describes them under "Symmetry operations" (for the
   * plane groups ITA 2016 Chapter 2.2, pp. 176–192, for the frieze groups ITC Vol. E Part 2,
   * pp. 32–38, for the line groups Litvin 2007, Table 3-1D).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').defaultSetting().describeOperations().map(String); // => ['1', '3+_001', '3-_001', '2_110', '2_100', '2_010', '-1', '-3+_001', '-3-_001', 'm_110', 'm_100', 'm_010']
   * ```
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * // p2mg: (1) 1, (2) 2 0,0, (3) m 1/4,y, (4) g x,0 (ITC Vol. E, p. 38).
   * FriezeGroup.of('p2mg').defaultSetting().describeOperations().map((d) => `${d.kind} ${d.location ?? ''}`); // => ['Identity ', 'Rotation 0,0', 'Reflection 1/4,y', 'GlideReflection x,0']
   * ```
   */
  describeOperations(this: Setting<PointGroupKey>): OperationDescription[];
  describeOperations(this: Setting<AffineGroupKey>): AffineOperationDescription[];
  describeOperations(
    this: Setting<CatalogueKey>,
  ): OperationDescription[] | AffineOperationDescription[] {
    if (this.#isAffine()) {
      return affineDescriptionsOf(
        call(() =>
          native.setting_describe_affine_operations(this.#family(), this.#ordinal(), this.#index),
        ),
      );
    }
    return descriptionsOf(
      call(() => native.setting_describe_operations(this.#family(), this.#ordinal(), this.#index)),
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
    this.#of(POINT_FAMILIES, 'Setting.symmetryDirections');
    return positionsOf(
      call(() => native.setting_symmetry_directions(this.#family(), this.#ordinal(), this.#index)),
    );
  }

  /**
   * The site symmetry of a site: of a lattice direction or a face under a point group, decided
   * exactly (ITA 2016 Table 3.2.3.2, pp. 745–769); of a point under a point group or a group with
   * translations, the operations that map it onto itself, W·x = x, or W·x + w = x modulo the
   * lattice (for a frieze group modulo a only), each with its lattice translation. An exact point
   * is decided exactly; a point in floating point within the tolerance, set onto the most special
   * position within it.
   *
   * @throws TypeError where `x` is no `Uvw`, `Hkl` or array of coordinates, a direction is asked
   * of a group with translations, a point mixes `Rational`s and numbers or a tolerance is given
   * with another kind than a point in floating point; a `RangeError` for a site of another
   * dimension; a {@link SymcrysError} of the kind `ZeroVector` for the zero vector,
   * `InvalidTolerance` for a tolerance that cannot hold, `NotFinite` for a coordinate that is not
   * finite.
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * // The cube, the rhomb-dodecahedron and the octahedron of m-3m.
   * const s = CrystalClass.of('m-3m').defaultSetting();
   * [new Hkl(1, 0, 0), new Hkl(1, 1, 0), new Hkl(1, 1, 1)].map((h) => s.siteSymmetry(h).multiplicity); // => [6, 12, 8]
   * ```
   * @example
   * ```ts
   * import { FriezeGroup, Rational } from 'symcrys';
   *
   * // p11m: on the mirror line y = 0, but not at y = 1/2, as a frieze has no translation along b.
   * const s = FriezeGroup.of('p11m').defaultSetting();
   * const half = new Rational(1, 2);
   * s.siteSymmetry([half, Rational.ZERO]).operations; // => [0, 1]
   * s.siteSymmetry([Rational.ZERO, half]).isGeneral; // => true
   * s.siteSymmetry([0.3, 1e-9]).site; // => [0.3, 0]
   * s.siteSymmetry([0.3, 1e-9], { tolerance: 1e-12 }).isGeneral; // => true
   * ```
   */
  siteSymmetry(this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>, x: Uvw): SiteSymmetry<Uvw, PointOp>;
  siteSymmetry(this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>, x: Hkl): SiteSymmetry<Hkl, PointOp>;
  siteSymmetry(
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>,
    x: readonly Rational[],
  ): SiteSymmetry<readonly Rational[], PointOp>;
  siteSymmetry(
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>,
    x: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): SiteSymmetry<readonly number[], PointOp>;
  siteSymmetry(
    this: Setting<AffineGroupKey>,
    x: readonly Rational[],
  ): SiteSymmetry<readonly Rational[], AffineOp>;
  siteSymmetry(
    this: Setting<AffineGroupKey>,
    x: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): SiteSymmetry<readonly number[], AffineOp>;
  siteSymmetry(
    this: Setting<CatalogueKey>,
    x: Site,
    options?: { readonly tolerance?: number | undefined },
  ): SiteSymmetry<Site, PointOp | AffineOp> {
    const operation = 'Setting.siteSymmetry';
    if (x instanceof Uvw || x instanceof Hkl) {
      this.#of(POINT_FAMILIES, operation);
      this.#noOptions(options, operation);
      const [kind, type] = x instanceof Uvw ? (['uvw', 'Uvw'] as const) : (['hkl', 'Hkl'] as const);
      return siteSymmetryOf(
        type,
        call(() =>
          native.setting_site_symmetry(this.#family(), this.#ordinal(), this.#index, kind, x.indices),
        ),
      ) as SiteSymmetry<Site, PointOp | AffineOp>;
    }
    const [kind, point] = pointOf(x, operation);
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    return siteSymmetryOf(
      kind,
      call(() =>
        native.setting_site_symmetry_point(
          this.#family(),
          this.#ordinal(),
          this.#index,
          kind,
          point,
          tolerance,
        ),
      ),
    ) as SiteSymmetry<Site, PointOp | AffineOp>;
  }

  /**
   * The orbit of a site: one entry per image, in the order of the operations, the given site
   * first, each with the operations that map it onto the entry; its length is the multiplicity
   * of the site symmetry. Of a lattice direction or a face under a point group its distinct
   * images; of a point its images W·x, or W·x + w modulo the lattice; a point in floating point
   * is set onto its Wyckoff position within the tolerance first.
   *
   * @throws The errors of {@link Setting.siteSymmetry}, and a {@link SymcrysError} of the kind
   * `Overflow` where an image does not fit, `OutOfRange` where a coordinate of an image lies
   * beyond the range of numbers.
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * // The rhombohedron {101} of -3m in hexagonal axes.
   * CrystalClass.of('-3m').defaultSetting().orbit(new Hkl(1, 0, 1)).map((e) => String(e.image)); // => ['(101)', '(-111)', '(0-11)', '(01-1)', '(1-1-1)', '(-10-1)']
   * ```
   * @example
   * ```ts
   * import { PlaneGroup, Rational } from 'symcrys';
   *
   * // The position c of p2mg, 1/4,y; 3/4,-y (ITA 2016, p. 182), at y = 1/3.
   * const orbit = PlaneGroup.of('p2mg').defaultSetting().orbit([new Rational(1, 4), new Rational(1, 3)]);
   * orbit.map((e) => e.image.map(String).join(',')); // => ['1/4,1/3', '3/4,2/3']
   * ```
   */
  orbit(this: Setting<PointGroupKey>, x: Uvw): OrbitEntry<Uvw>[];
  orbit(this: Setting<PointGroupKey>, x: Hkl): OrbitEntry<Hkl>[];
  orbit(x: readonly Rational[]): OrbitEntry<readonly Rational[]>[];
  orbit(x: readonly number[], options?: { readonly tolerance?: number | undefined }): OrbitEntry<readonly number[]>[];
  orbit(
    this: Setting<CatalogueKey>,
    x: Site,
    options?: { readonly tolerance?: number | undefined },
  ): OrbitEntry<Site>[] {
    const operation = 'Setting.orbit';
    if (x instanceof Uvw || x instanceof Hkl) {
      this.#of(POINT_FAMILIES, operation);
      this.#noOptions(options, operation);
      const [kind, type] = x instanceof Uvw ? (['uvw', 'Uvw'] as const) : (['hkl', 'Hkl'] as const);
      return orbitOf(
        type,
        call(() => native.setting_orbit(this.#family(), this.#ordinal(), this.#index, kind, x.indices)),
      );
    }
    const [kind, point] = pointOf(x, operation);
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    return orbitOf(
      kind,
      call(() =>
        native.setting_orbit_point(this.#family(), this.#ordinal(), this.#index, kind, point, tolerance),
      ),
    );
  }

  /**
   * The Wyckoff position of a point: of an exact point the one whose orbit holds the fixed set of
   * its site symmetry, decided exactly; of a point in floating point the one it lies on within
   * the tolerance, as {@link Setting.siteSymmetry} decides it.
   *
   * @throws The errors of {@link Setting.siteSymmetry} for a point.
   * @example
   * ```ts
   * import { CrystalClass, LineGroup, Rational } from 'symcrys';
   *
   * // pm: the mirror point 1/2, the position b (Litvin 2007, Table 3-1D).
   * LineGroup.of('pm').defaultSetting().wyckoffPosition([new Rational(1, 2)]).letter(); // => 'b'
   * // m-3m: the point 1,1,0 on the line x,x,0, the position c of site symmetry m.m2.
   * const c = CrystalClass.of('m-3m').defaultSetting().wyckoffPosition([1, 1, 1e-6]);
   * [c.letter(), c.siteSymmetrySymbol()]; // => ['c', 'm.m2']
   * ```
   */
  wyckoffPosition(x: readonly Rational[]): WyckoffPosition;
  wyckoffPosition(x: readonly number[], options?: { readonly tolerance?: number | undefined }): WyckoffPosition;
  wyckoffPosition(x: Point, options?: { readonly tolerance?: number | undefined }): WyckoffPosition {
    const operation = 'Setting.wyckoffPosition';
    const [kind, point] = pointOf(x, operation);
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    return wyckoffPositionOf(
      call(() =>
        native.setting_wyckoff_position(
          this.#family(),
          this.#ordinal(),
          this.#index,
          kind,
          point,
          tolerance,
        ),
      ),
    );
  }

  /**
   * The Wyckoff positions, the general position first, then by descending letter: of a crystal
   * class as ITA 2016 Table 3.2.3.2 (pp. 745–769) prints them, of a plane point group as Table
   * 3.2.3.1 (pp. 742–744), of a plane group as ITA 2016 Chapter 2.2 (pp. 176–192) under
   * "Positions", of a frieze group as ITC Vol. E Part 2 (pp. 32–38), of a line group the mirror
   * points and the general position.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // p2mm (ITA 2016, p. 181).
   * PlaneGroup.of('p2mm').defaultSetting().wyckoffPositions().map((p) => `${p.multiplicity()}${p.letter()} ${p.siteSymmetrySymbol()}`); // => ['4i 1', '2h .m.', '2g .m.', '2f ..m', '2e ..m', '1d 2mm', '1c 2mm', '1b 2mm', '1a 2mm']
   * ```
   */
  wyckoffPositions(): WyckoffPosition[] {
    return wyckoffPositionsOf(
      call(() => native.setting_wyckoff_positions(this.#family(), this.#ordinal(), this.#index)),
    );
  }

  /**
   * The distance of a point to every Wyckoff position, in the order of
   * {@link Setting.wyckoffPositions}, each with the nearest point of the position: per
   * coordinate modulo the lattice, the largest amount by which a coordinate moves onto the
   * position; with a basis, the Cartesian vectors of the cell as the columns of a `Lattice`, for
   * a point in floating point Euclidean in its metric, which the operations of the group keep
   * within the tolerance. Decided exactly: an exact point gives exact distances.
   *
   * @throws The errors of {@link Setting.siteSymmetry} for a point; a `TypeError` for a basis that
   * is no `Lattice` or options with an exact point; a `RangeError` for a basis of another
   * dimension; a {@link SymcrysError} of the kind `MetricNotKept` for a basis whose metric an
   * operation does not keep within the tolerance, `Overflow` where an exact distance or point
   * does not fit, `OutOfRange` for one beyond the range of numbers.
   * @example
   * ```ts
   * import { FriezeGroup, Lattice, Rational } from 'symcrys';
   *
   * // p2mg: the point 1/10,7/3 lies 3/20 from the mirror line 1/4,y and 7/3 from the twofold
   * // points on y = 0, as a frieze has no translation along b.
   * const s = FriezeGroup.of('p2mg').defaultSetting();
   * s.wyckoffDistances([new Rational(1, 10), new Rational(7, 3)]).map((d) => String(d.distance)); // => ['0', '3/20', '7/3']
   * // p2mm with a = 2 and b = 3: 0.2,0.5 lies 0.4 from the mirror line 0,y (d).
   * const basis = new Lattice([[2, 0], [0, 3]]);
   * FriezeGroup.of('p2mm').defaultSetting().wyckoffDistances([0.2, 0.5], { basis }).find((d) => d.position.letter() === 'd')?.distance; // => 0.4
   * ```
   */
  wyckoffDistances(
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup | AffineGroupKey>,
    point: readonly Rational[],
  ): WyckoffDistance<readonly Rational[]>[];
  wyckoffDistances(
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup | AffineGroupKey>,
    point: readonly number[],
    options?: { readonly basis?: Lattice | undefined; readonly tolerance?: number | undefined },
  ): WyckoffDistance<readonly number[]>[];
  wyckoffDistances(
    this: Setting<CatalogueKey>,
    x: Point,
    options?: { readonly basis?: Lattice | undefined; readonly tolerance?: number | undefined },
  ): WyckoffDistance<readonly Rational[] | readonly number[]>[] {
    const operation = 'Setting.wyckoffDistances';
    const [kind, point] = pointOf(x, operation);
    const { basis, tolerance } = optionsOf(options, operation, ['basis', 'tolerance']);
    if (basis !== undefined && !(basis instanceof Lattice)) {
      throw new TypeError(`${operation}: the basis must be an instance of Lattice, not ${describe(basis)}`);
    }
    return distancesOf(
      kind === 'exact',
      call(() =>
        native.setting_wyckoff_distances(
          this.#family(),
          this.#ordinal(),
          this.#index,
          kind,
          point,
          basis?.basis(),
          tolerance,
        ),
      ),
    );
  }

  /**
   * The symmetry elements (ITA 2016 § 1.2.3, Table 1.2.3.1, pp. 20–21), sorted by the dimension
   * of the element, then by descending n, by the directions, by the constant and by the kind: of a
   * group with translations each element once modulo the translations of the lattice and the
   * centring (for the plane groups as ITA draws them, Chapter 2.2, pp. 176–192), the translate
   * whose constant is least in [0, 1); of a point group its elements, each through the origin.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // p4: the fourfold points 0,0 and 1/2,1/2, the twofold points 1/2,0 and 0,1/2 (ITA 2016,
   * // p. 185).
   * PlaneGroup.of('p4').defaultSetting().symmetryElements().map((e) => `${e.n} ${e.location}`); // => ['4 0,0', '4 1/2,1/2', '2 1/2,0', '2 0,1/2']
   * ```
   */
  symmetryElements(): SymmetryElement[] {
    return elementsOf(
      call(() => native.setting_symmetry_elements(this.#family(), this.#ordinal(), this.#index)),
    );
  }

  /**
   * Every translate of the symmetry elements by the translations of the lattice and the
   * centring that meets the box with the corners `lower` and `upper`, boundary included: the
   * points inside it and the lines that cross or touch it, not clipped.
   *
   * @throws TypeError for a setting of a point group or corners that are no arrays of
   * `Rational`s; a `RangeError` for a corner of another dimension; a {@link SymcrysError} of the
   * kind `InvalidInput` where a coordinate of `lower` exceeds that of `upper`, `ElementsExceeded`
   * where the box meets more than `tolerances.SYMMETRY_ELEMENTS` elements, `Overflow` where a
   * coordinate of an element does not fit.
   * @example
   * ```ts
   * import { PlaneGroup, Rational } from 'symcrys';
   *
   * // p4 in the unit cell: the fourfold points at the corners and the centre, the twofold ones on
   * // the edges.
   * const [zero, one] = [Rational.ZERO, Rational.ONE];
   * const cell = PlaneGroup.of('p4').defaultSetting().symmetryElementsIn([zero, zero], [one, one]);
   * [cell.filter((e) => e.n === 4).length, cell.filter((e) => e.n === 2).length]; // => [5, 4]
   * ```
   */
  symmetryElementsIn(
    this: Setting<AffineGroupKey>,
    lower: readonly Rational[],
    upper: readonly Rational[],
  ): SymmetryElement[] {
    const operation = 'Setting.symmetryElementsIn';
    this.#of(AFFINE_FAMILIES, operation);
    return elementsOf(
      call(() =>
        native.setting_symmetry_elements_in(
          this.#family(),
          this.#ordinal(),
          this.#index,
          exact(lower, 'lower', operation),
          exact(upper, 'upper', operation),
        ),
      ),
    );
  }

  /**
   * The asymmetric unit of a group with translations as its family prints it (ITA 2016 Chapter
   * 2.2, pp. 176–192; ITC Vol. E Part 2, pp. 32–38; Litvin 2007, Table 3-1D).
   *
   * @throws TypeError for a setting of a point group, whose asymmetric unit would be an
   * unbounded cone, which no print gives.
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * // p2mm: 0 ≤ x ≤ 1/2; 0 ≤ y (ITC Vol. E, p. 37).
   * FriezeGroup.of('p2mm').defaultSetting().asymmetricUnit().inequalities().map((e) => [...e.coefficients, e.bound]); // => [[-1, 0, 0], [2, 0, 1], [0, -1, 0]]
   * ```
   */
  asymmetricUnit(this: Setting<AffineGroupKey>): AsymmetricUnit {
    this.#of(AFFINE_FAMILIES, 'Setting.asymmetricUnit');
    return unitOf(
      call(() => native.setting_asymmetric_unit(this.#family(), this.#ordinal(), this.#index)),
    );
  }

  /**
   * The point group of a group with translations and its setting: the setting of the point group
   * whose operations are the linear parts of the operations, in their order (`31m` for `p31m`;
   * for the frieze groups the group ITC Vol. E names in the headline, Table 1.2.1.3, p. 6: `p1m1`
   * has the setting `m` of ITA, with the reflection −x, y, `p11m` and `p11g` the setting `11m`,
   * with the reflection x, −y).
   *
   * @throws TypeError for a setting of a point group.
   * @example
   * ```ts
   * import { FriezeGroup, LineGroup, PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p31m').defaultSetting().pointGroup().symbol(); // => '31m'
   * FriezeGroup.of('p11g').defaultSetting().pointGroup().symbol(); // => '11m'
   * LineGroup.of('pm').defaultSetting().pointGroup().key().toString(); // => 'm'
   * ```
   */
  pointGroup(this: Setting<PlaneGroup | FriezeGroup>): Setting<PlanePointGroup>;
  pointGroup(this: Setting<LineGroup>): Setting<LinePointGroup>;
  pointGroup(this: Setting<AffineGroupKey>): Setting<PlanePointGroup | LinePointGroup> {
    this.#of(AFFINE_FAMILIES, 'Setting.pointGroup');
    return settingOfData(
      pointFamilyOf(this.#family()),
      call(() => native.setting_point_group(this.#family(), this.#ordinal(), this.#index)),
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
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>,
  ): CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType>[];
  crystalForms(
    this: Setting<PointGroupKey>,
  ): CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType>[] {
    this.#of(POINT_FAMILIES, 'Setting.crystalForms');
    return formsOf(
      call(() => native.setting_crystal_forms(this.#family(), this.#ordinal(), this.#index)),
    );
  }

  /**
   * The form of a tensor under the group in this setting, in the Cartesian frame of
   * {@link Setting.cartesianOperations}; computed once by the crate. A crystal class takes a
   * {@link TensorSpec}, time-even.
   *
   * @throws TypeError for a setting of a family without tensor forms, or a specification of
   * another kind than the family takes.
   * @example
   * ```ts
   * import { CrystalClass, TensorSpec } from 'symcrys';
   *
   * // The photoelastic p_ijkl of m-3 has 4 independent components, p11, p12, p13 and p44 (ITC
   * // Vol. D § 1.1.4.10.6.7, p. 29).
   * const p = new TensorSpec('Four', 'Polar', 'SymmetricPairs');
   * CrystalClass.of('m-3').defaultSetting().tensorForm(p).parameters().length; // => 4
   * ```
   */
  tensorForm(this: Setting<CrystalClass>, spec: TensorSpec): TensorForm;
  tensorForm(this: Setting<CrystalClass>, spec: TensorSpec): TensorForm {
    const operation = 'Setting.tensorForm';
    this.#of(TENSOR_FAMILIES, operation);
    const [rank, kind, intrinsic, parity] = specArgument(spec, 'the specification', operation);
    if (parity !== undefined) {
      throw new TypeError(
        `${operation}: the settings of the family ${this.#family()} take a TensorSpec, not ${describe(spec)}`,
      );
    }
    return tensorFormOf(
      call(() =>
        native.setting_tensor_form(this.#family(), this.#ordinal(), this.#index, rank, kind, intrinsic, parity),
      ),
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
    return call(() => native.setting_to_string(this.#family(), this.#ordinal(), this.#index));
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
      throw new TypeError(`Setting.equals: other must be an instance of Setting, not ${describe(other)}`);
    }
    return other.#key === this.#key && other.#index === this.#index;
  }

  /** The family of the key. */
  #family(): Family {
    return this.#keyFamily;
  }

  /** The ordinal of the key, by which the native module reads it. */
  #ordinal(): number {
    return this.#keyOrdinal;
  }

  /** Whether the key is one of a group with translations. */
  #isAffine(): boolean {
    return AFFINE_FAMILIES.includes(this.#family());
  }

  /** Refuses a call of `operation` that the crate gives the settings of the `families` only. */
  #of(families: readonly Family[], operation: string): void {
    const own = this.#family();
    if (!families.includes(own)) {
      throw new TypeError(
        `${operation}: is asked of the settings of ${GROUPS_OF.get(families) ?? 'other groups'}; ` +
          `this is a setting of the family ${own}`,
      );
    }
  }

  /** Refuses a tolerance of `operation` with a lattice direction or a face, which the crate
   * decides exactly: as with an exact point, only an option given that does not apply. */
  #noOptions(options: { readonly tolerance?: number | undefined } | undefined, operation: string): void {
    if (optionsOf(options, operation, ['tolerance']).tolerance !== undefined) {
      throw new TypeError(
        `${operation}: a lattice direction or a face is decided exactly: pass a tolerance with a ` +
          'point in floating point only',
      );
    }
  }

  /** Refuses a call of `operation` that the crate gives the settings of `family` only. */
  #only(family: Family, operation: string): void {
    const own = this.#family();
    if (own !== family) {
      throw new TypeError(
        `${operation}: is asked of the settings of the family ${family}; this is a setting of the family ${own}`,
      );
    }
  }
}

/** The kind of a point that a caller passes to `operation`, exact where its coordinates are
 * `Rational`s, in floating point where they are numbers (decision 8), and the point as the native
 * module reads it: a `TypeError` for a value that is no array, or a mix. */
function pointOf(x: unknown, operation: string): ['exact' | 'float', unknown] {
  if (!Array.isArray(x)) {
    throw new TypeError(
      `${operation}: the point must be an array of numbers or Rationals, not ${describe(x)}`,
    );
  }
  const kind = exactness(x, 'the point', operation);
  return [kind, kind === 'exact' ? exact(x, 'the point', operation) : x];
}

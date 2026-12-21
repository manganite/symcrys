// The class `Setting` (`crates/MAPPING.md`, "Keys and settings", rule G, decisions 3, 6 and 11):
// a setting of a group of the catalogue, an immutable value of its key and its number,
// which it passes to the native module with each question, the key by its ordinal; the native module asks the crate for
// the setting of the key and the number, and every answer is the crate's. A method that the crate
// gives some families only is typed on its receiver, and refused for another family with a
// `TypeError` before the native module is called (decision 23).

import * as native from '../pkg/symcrys_wasm.js';
import type {
  AxialSystem,
  CellAngle,
  CellParameter,
  CellRestrictions,
  UniqueAxis,
} from './cells.js';
import { call, within } from './errors.js';
import { Flat, Input } from './flat.js';
import type {
  AffineGroupKey,
  BlackWhitePointGroup,
  CatalogueKey,
  Family,
  FriezeGroup,
  LineGroup,
  LinePointGroup,
  MagneticPointGroup,
  PlaneGroup,
  PlanePointGroup,
  PointGroupKey,
} from './keys.js';
import {
  AFFINE_FAMILIES,
  CrystalClass,
  GROUPS_OF,
  MAGNETIC_FAMILIES,
  PLAIN_FAMILIES,
  PLAIN_POINT_FAMILIES,
  POINT_FAMILIES,
  SETTING_FAMILIES,
  SPACE_FAMILIES,
  familyOf,
  familyOfType,
  keyOf,
  positionOf,
} from './keys.js';
import { operationsOf } from './operations.js';
import type { AffineOp, PointOp, SymOp } from './operations.js';
import { jsonIntegers as jsonIntegerList, options as optionsOf } from './arguments.js';
import { affineDescriptionsOf, descriptionsOf, positionsOf } from './descriptions.js';
import type {
  AffineOperationDescription,
  OperationDescription,
  SymbolPosition,
} from './descriptions.js';
import { elementsOf, unitOf } from './elements.js';
import type { AsymmetricUnit, SymmetryElement } from './elements.js';
import { formsOf } from './forms.js';
import type { CrystalForm } from './forms.js';
import { Hkl, Uvw } from './indices.js';
import { LatticeBasis } from './lattice.js';
import { readChange } from './change.js';
import type { CoordinateChange } from './change.js';
import {
  distancesOf,
  magneticWyckoffPositionOf,
  magneticWyckoffPositionsOf,
  wyckoffPositionOf,
  wyckoffPositionsOf,
} from './positions.js';
import type { MagneticWyckoffPosition, WyckoffDistance, WyckoffPosition } from './positions.js';
import type { Rational } from './rational.js';
import { Identified, identifiedOf, orbitOf, siteSymmetryOf } from './sites.js';
import { cartesianGroupOf, cartesianOperationsOf } from './cartesian.js';
import type { CartesianGroup, CartesianOp } from './cartesian.js';
import { pointGroupMapOf } from './groups.js';
import type { PointGroupMap } from './groups.js';
import type { OrbitEntry, Point, Site, SiteSymmetry } from './sites.js';
import { specArgument, tensorFormOf } from './tensors.js';
import type { MagneticTensorSpec, TensorForm, TensorSpec } from './tensors.js';
import { GIVEN, given, instance, jsonObject, sameNumbers } from './values.js';
import { pointInput, vectorInput } from './vectors.js';
import type {
  CrystalFormType,
  LineCrystalFormType,
  PlaneCrystalFormType,
} from './vocabulary.js';

/** The setting of a key and a number that the crate gave. */
export function settingOf<K extends Exclude<CatalogueKey, BlackWhitePointGroup>>(key: K, number: number): Setting<K> {
  return given(Setting, key, number) as Setting<K>;
}

/** The setting that the crate wrote next: the family of its key, the ordinal of the key and the
 * number. */
function readSetting<K extends Exclude<CatalogueKey, BlackWhitePointGroup>>(r: Flat): Setting<K> {
  const key = keyOf(r.text(), r.number()) as K;
  return settingOf(key, r.number());
}

/** The setting of a result of the crate. */
function settingOfData<K extends Exclude<CatalogueKey, BlackWhitePointGroup>>(data: Float64Array): Setting<K> {
  return Flat.read(data, (r) => readSetting<K>(r));
}

/**
 * A setting of a group of the catalogue: the group placed in a coordinate system, one of those
 * ITC prints, numbered from 1, setting 1 being ITC's standard setting. An immutable value of its
 * key and its number, compared with {@link Setting.equals}; written as its full symbol, with a
 * qualifier where that alone names another setting (`3 2, rhombohedral axes`).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.Setting.html | Setting} of the
 * crate.
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * const setting = CrystalClass.of('-42m').setting(2);
 * setting.symbol(); // => '-4m2'
 * setting.number(); // => 2
 * String(setting); // => '-4 m 2'
 * ```
 */
export class Setting<K extends Exclude<CatalogueKey, BlackWhitePointGroup>> {
  readonly #key: K;
  readonly #number: number;
  /** The family of the key, by which the native module chooses its type. */
  readonly #keyFamily: Family;
  /** The ordinal of the key, by which the native module reads it. */
  readonly #keyOrdinal: number;

  private constructor(token: typeof GIVEN, key: K, number: number) {
    if (token !== GIVEN) {
      throw new TypeError(
        'Setting: a setting is made by its key (settings(), setting(number), settingWith(query)) ' +
          'or by Setting.parse(K, text)',
      );
    }
    this.#key = key;
    this.#number = number;
    this.#keyFamily = familyOf(key);
    this.#keyOrdinal = positionOf(key);
    Object.freeze(this);
  }

  /**
   * The setting of the family `type` that a text names, as the crate reads it: its full or
   * short symbol, with or without spaces, or the key for the standard setting, and for a crystal
   * class after a comma `hexagonal axes`, `rhombohedral axes` or `unique axis` and its letter. It
   * reads what {@link Setting.toString} writes back as the same setting.
   *
   * @throws TypeError where `type` is no class of keys with settings or `text` no string; a
   * {@link SymcrysError} of the kind `Parse` for a text of no setting, `Ambiguous` for a symbol of
   * several settings without the standard setting.
   * @example
   * ```ts
   * import { CrystalClass, Setting } from 'symcrys';
   *
   * const setting = Setting.parse(CrystalClass, '3 2, rhombohedral axes');
   * setting.number(); // => 3
   * setting.key() === CrystalClass.of('32'); // => true
   * ```
   */
  static parse<K extends Exclude<CatalogueKey, BlackWhitePointGroup>>(type: { readonly prototype: K }, text: string): Setting<K> {
    const family = familyOfType(type, SETTING_FAMILIES, 'Setting.parse');
    return settingOfData(call(() => native.setting_parse(family, text)));
  }

  /**
   * Reads the JSON form that {@link Setting.toJSON} writes, the text of the setting, in the
   * family `type`, as {@link Setting.parse} reads it.
   *
   * @throws TypeError where `type` is no class of keys with settings or `json` no string; the
   * errors of {@link Setting.parse}.
   * @example
   * ```ts
   * import { PlanePointGroup, Setting } from 'symcrys';
   *
   * Setting.fromJSON(PlanePointGroup, JSON.parse('"3 1 m"')).symbol(); // => '31m'
   * ```
   */
  static fromJSON<K extends Exclude<CatalogueKey, BlackWhitePointGroup>>(type: { readonly prototype: K }, json: unknown): Setting<K> {
    const family = familyOfType(type, SETTING_FAMILIES, 'Setting.fromJSON');
    return settingOfData(call(() => native.setting_from_json(family, json)));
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
   * The number of the setting among those of its group, counted from 1.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('mm2').settingWith({ symbol: 'm2m' }).number(); // => 3
   * ```
   */
  number(): number {
    return this.#number;
  }

  /**
   * Whether it is the standard setting, setting 1.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4mm').standardSetting().isStandard(); // => true
   * ```
   */
  isStandard(): boolean {
    return call(() => native.setting_is_standard(this.#family(), this.#ordinal(), this.#number));
  }

  /**
   * The short Hermann–Mauguin symbol of the setting, which names its orientation (`-4m2`,
   * `31m`, `1 1 2`).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').standardSetting().symbol(); // => '-3m1'
   * ```
   */
  symbol(): string {
    return call(() => native.setting_symbol(this.#family(), this.#ordinal(), this.#number));
  }

  /**
   * The full Hermann–Mauguin symbol of the setting, its positions separated by single spaces
   * (ITA 2016 § 2.1.3.4, pp. 151–152).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').standardSetting().fullSymbol(); // => '-3 2/m 1'
   * ```
   */
  fullSymbol(): string {
    return call(() => native.setting_full_symbol(this.#family(), this.#ordinal(), this.#number));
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
   * PlanePointGroup.of('4mm').standardSetting().operations().map(String); // => ['x,y', '-x,-y', '-y,x', 'y,-x', '-x,y', 'x,-y', 'y,x', '-y,-x']
   * ```
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // p2mg (ITA 2016, p. 182).
   * PlaneGroup.of('p2mg').standardSetting().operations().map(String); // => ['x,y', '-x,-y', '-x+1/2,y', 'x+1/2,-y']
   * ```
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // 4' = C4(C2): 1, 2_z, ±4'_z (ITC Vol. D Table 1.5.2.3, p. 111), each with the image of a
   * // moment, which time reversal reverses.
   * MagneticPointGroup.of("4'").standardSetting().operations().map(String); // => ['x,y,z [u,v,w]', '-x,-y,z [-u,-v,w]', '-y,x,z [v,-u,-w]', 'y,-x,z [-v,u,-w]']
   * ```
   */
  operations(this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>): readonly PointOp[];
  operations(this: Setting<MagneticPointGroup>): readonly PointOp<boolean>[];
  operations(this: Setting<AffineGroupKey>): readonly AffineOp[];
  operations(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): readonly SymOp<boolean | undefined, readonly Rational[] | undefined>[];
  operations(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): readonly SymOp<boolean | undefined, readonly Rational[] | undefined>[] {
    return operationsOf(
      call(() => native.setting_operations(this.#family(), this.#ordinal(), this.#number)),
    );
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
   * CrystalClass.of('4/mmm').standardSetting().generators().map(String); // => ['-x,-y,z', '-y,x,z', '-x,y,-z', '-x,-y,-z']
   * ```
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // c2mm: t(1/2,1/2); (2); (3) (ITA 2016, p. 184).
   * PlaneGroup.of('c2mm').standardSetting().generators().map(String); // => ['x+1/2,y+1/2', '-x,-y', '-x,y']
   * ```
   */
  generators(this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>): readonly PointOp[];
  generators(this: Setting<MagneticPointGroup>): readonly PointOp<boolean>[];
  generators(this: Setting<AffineGroupKey>): readonly AffineOp[];
  generators(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): readonly SymOp<boolean | undefined, readonly Rational[] | undefined>[];
  generators(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): readonly SymOp<boolean | undefined, readonly Rational[] | undefined>[] {
    return operationsOf(
      call(() => native.setting_generators(this.#family(), this.#ordinal(), this.#number)),
    );
  }

  /**
   * The change of coordinates (P, p) from the standard setting of the group to this setting,
   * exact: the basis from which the crate builds the setting, the change ITA prints (ITA 2016
   * Table 1.5.1.1, pp. 77–80). The columns of P are the basis vectors of this setting in the basis
   * of the standard one and p is its origin, so that the operations of the standard setting changed
   * by it ({@link SymOp.transformed}) are the operations of this setting; the identity for the
   * standard setting. The point group of the operations of a setting
   * (`AffineGroup.pointGroup`, `SiteSymmetry.pointGroup`) has this change.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * // 312: a′ = a − b, b′ = a + 2b, c′ = c, the triple hexagonal cell H₁.
   * const change = CrystalClass.of('32').setting(2).changeFromStandard();
   * change.linearPart().map((row) => row.map(String)); // => [['1', '1', '0'], ['-1', '2', '0'], ['0', '0', '1']]
   * ```
   * @example
   * ```ts
   * import { CoordinateChange, CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('mmm').standardSetting().changeFromStandard().equals(CoordinateChange.identity(3)); // => true
   * ```
   */
  changeFromStandard(): CoordinateChange {
    return Flat.read(
      call(() => native.setting_change_from_standard(this.#family(), this.#ordinal(), this.#number)),
      readChange,
    );
  }

  /**
   * The lattice basis of the setting in the Cartesian frame of the crate, the matrix B of its
   * {@link LatticeBasis.basis} whose columns are the basis vectors: the identity, but for hexagonal
   * axes the hexagonal basis of edges 1, whose first two columns are (1, 0) and (−1/2, √3/2) in the
   * plane of x and y, and for rhombohedral axes the obverse basis of that hexagonal cell (ITA 2016
   * Table 1.5.1.1, p. 78).
   *
   * @throws TypeError for a setting of a group with translations.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4mm').standardSetting().latticeBasis().basis(); // => [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
   * ```
   */
  latticeBasis(this: Setting<PointGroupKey>): LatticeBasis {
    this.#of(POINT_FAMILIES, 'Setting.latticeBasis');
    return given(
      LatticeBasis,
      Flat.read(
        call(() => native.setting_lattice_basis(this.#family(), this.#ordinal(), this.#number)),
        (r) => r.rows(),
      ),
    );
  }

  /**
   * The operations as Cartesian matrices R = B·W·B⁻¹ in the Cartesian frame of the crate, in the
   * order of {@link Setting.operations}: x ∥ a, y ∥ b, z ∥ c, but for hexagonal axes b at 120°
   * from a in the plane of x and y, and rhombohedral axes the obverse ones of that hexagonal cell.
   * Computed exactly and correctly rounded; of a magnetic point group with their time reversal.
   *
   * @throws TypeError for a setting of a group with translations.
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * // The threefold rotation of the plane, by +120°.
   * const three = PlanePointGroup.of('3').standardSetting().cartesianOperations()[1];
   * three?.matrix(); // => [[-0.5, -Math.sqrt(3) / 2], [Math.sqrt(3) / 2, -0.5]]
   * ```
   */
  cartesianOperations(this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>): readonly CartesianOp[];
  cartesianOperations(this: Setting<MagneticPointGroup>): readonly CartesianOp<boolean>[];
  cartesianOperations(this: Setting<PointGroupKey>): readonly CartesianOp<boolean | undefined>[];
  cartesianOperations(this: Setting<PointGroupKey>): readonly CartesianOp<boolean | undefined>[] {
    this.#of(POINT_FAMILIES, 'Setting.cartesianOperations');
    return cartesianOperationsOf(
      call(() => native.setting_cartesian_operations(this.#family(), this.#ordinal(), this.#number)),
    );
  }

  /**
   * The generators ({@link Setting.generators}) as Cartesian matrices R = B·W·B⁻¹ in the Cartesian
   * frame of the crate, in their order: each is the Cartesian operation
   * ({@link Setting.cartesianOperations}) at the index of its generator in
   * {@link Setting.operations}, and they generate the Cartesian operations. Of a magnetic point
   * group with their time reversal.
   *
   * @throws TypeError for a setting of a group with translations.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * // 3 with hexagonal axes: its one generator, 3⁺ along c (-y,x-y,z), the rotation by +120° about z.
   * const three = CrystalClass.of('3').standardSetting().cartesianGenerators();
   * three.map((op) => op.matrix()); // => [[[-0.5, -Math.sqrt(3) / 2, 0], [Math.sqrt(3) / 2, -0.5, 0], [0, 0, 1]]]
   * ```
   */
  cartesianGenerators(this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>): readonly CartesianOp[];
  cartesianGenerators(this: Setting<MagneticPointGroup>): readonly CartesianOp<boolean>[];
  cartesianGenerators(this: Setting<PointGroupKey>): readonly CartesianOp<boolean | undefined>[];
  cartesianGenerators(this: Setting<PointGroupKey>): readonly CartesianOp<boolean | undefined>[] {
    this.#of(POINT_FAMILIES, 'Setting.cartesianGenerators');
    return cartesianOperationsOf(
      call(() => native.setting_cartesian_generators(this.#family(), this.#ordinal(), this.#number)),
    );
  }

  /**
   * The Cartesian operations of the setting ({@link Setting.cartesianOperations}) as a Cartesian
   * group, in their order, so that its indices are those of the setting: it answers the
   * questions of a Cartesian direction within a tolerance, magnetic for a magnetic point group. A
   * handle to static data of the crate.
   *
   * @throws TypeError for a setting of a group with translations.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * // 10⁻⁶ from the twofold axis along z of mmm.
   * const site = CrystalClass.of('mmm').standardSetting().cartesianGroup().siteSymmetry([1e-6, 0, 1]);
   * [site.operations.length, site.multiplicity]; // => [4, 2]
   * ```
   */
  cartesianGroup(this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>): CartesianGroup;
  cartesianGroup(this: Setting<MagneticPointGroup>): CartesianGroup<boolean>;
  cartesianGroup(this: Setting<PointGroupKey>): CartesianGroup<boolean | undefined>;
  cartesianGroup(this: Setting<PointGroupKey>): CartesianGroup<boolean | undefined> {
    this.#of(POINT_FAMILIES, 'Setting.cartesianGroup');
    return cartesianGroupOf(
      call(() => native.setting_cartesian_group(this.#family(), this.#ordinal(), this.#number)),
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
   * const map = PlaneGroup.of('c2mm').standardSetting().pointGroupMap();
   * [map.operations().length, map.coset(2)]; // => [4, [2, 6]]
   * ```
   */
  pointGroupMap(this: Setting<AffineGroupKey>): PointGroupMap {
    this.#of(AFFINE_FAMILIES, 'Setting.pointGroupMap');
    return pointGroupMapOf(
      call(() => native.setting_point_group_map(this.#family(), this.#ordinal(), this.#number)),
      () => this.operations(),
    );
  }

  /**
   * The restrictions on the parameters of the conventional cell of the setting (ITA 2016 Table
   * 2.1.1.1, p. 143).
   *
   * @throws TypeError for a setting of a group with translations.
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('2').standardSetting().cellRestrictions(); // => { parameters: ['A', 'B', 'Gamma'], equalParameters: [], fixedAngles: [], nonAcuteAngles: ['Gamma'] }
   * ```
   */
  cellRestrictions(this: Setting<PointGroupKey>): CellRestrictions {
    this.#of(POINT_FAMILIES, 'Setting.cellRestrictions');
    return Flat.read(
      call(() => native.setting_cell_restrictions(this.#family(), this.#ordinal(), this.#number)),
      (r) => {
        const parameters = r.list((t) => t.text() as CellParameter);
        const equalParameters = r.list((t) => t.list((u) => u.text() as CellParameter));
        const fixedAngles = r.list((t) => {
          const angle = t.text() as CellAngle;
          return Object.freeze([angle, t.number()] as const);
        });
        const nonAcuteAngles = r.list((t) => t.text() as CellAngle);
        return Object.freeze({ parameters, equalParameters, fixedAngles, nonAcuteAngles });
      },
    );
  }

  /**
   * The axes of a setting of a trigonal or hexagonal group of space: hexagonal where c is the
   * threefold or sixfold axis, rhombohedral otherwise; `undefined` for the other groups.
   *
   * @throws TypeError for a setting of a group of another family than the crystal classes and the
   * magnetic point groups.
   * @example
   * ```ts
   * import { CrystalClass, MagneticPointGroup } from 'symcrys';
   *
   * CrystalClass.of('3').setting(2).axes(); // => 'Rhombohedral'
   * CrystalClass.of('mmm').standardSetting().axes(); // => undefined
   * MagneticPointGroup.of("-3'm").standardSetting().axes(); // => 'Hexagonal'
   * ```
   */
  axes(this: Setting<CrystalClass | MagneticPointGroup>): AxialSystem | undefined {
    this.#of(SPACE_FAMILIES, 'Setting.axes');
    return call(() => native.setting_axes(this.#family(), this.#ordinal(), this.#number)) as
      | AxialSystem
      | undefined;
  }

  /**
   * The unique axis of a setting of a monoclinic group of space: the basis vector along the
   * twofold axis or normal to the mirror plane; `undefined` for the other groups.
   *
   * @throws TypeError for a setting of a group of another family than the crystal classes and the
   * magnetic point groups.
   * @example
   * ```ts
   * import { CrystalClass, MagneticPointGroup } from 'symcrys';
   *
   * CrystalClass.of('2').standardSetting().uniqueAxis(); // => 'B'
   * MagneticPointGroup.of("2'/m").setting(2).uniqueAxis(); // => 'C'
   * ```
   */
  uniqueAxis(this: Setting<CrystalClass | MagneticPointGroup>): UniqueAxis | undefined {
    this.#of(SPACE_FAMILIES, 'Setting.uniqueAxis');
    return call(() => native.setting_unique_axis(this.#family(), this.#ordinal(), this.#number)) as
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
   * CrystalClass.of('-3m').standardSetting().describeOperations().map(String); // => ['1', '3+_001', '3-_001', '2_110', '2_100', '2_010', '-1', '-3+_001', '-3-_001', 'm_110', 'm_100', 'm_010']
   * ```
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * // p2mg: (1) 1, (2) 2 0,0, (3) m 1/4,y, (4) g x,0 (ITC Vol. E, p. 38).
   * FriezeGroup.of('p2mg').standardSetting().describeOperations().map((d) => `${d.kind} ${d.location ?? ''}`); // => ['Identity ', 'Rotation 0,0', 'Reflection 1/4,y', 'GlideReflection x,0']
   * ```
   */
  describeOperations(this: Setting<PointGroupKey>): readonly OperationDescription[];
  describeOperations(this: Setting<AffineGroupKey>): readonly AffineOperationDescription[];
  describeOperations(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): readonly OperationDescription[] | readonly AffineOperationDescription[];
  describeOperations(
    this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>,
  ): readonly OperationDescription[] | readonly AffineOperationDescription[] {
    if (this.#isAffine()) {
      return affineDescriptionsOf(
        call(() =>
          native.setting_describe_affine_operations(this.#family(), this.#ordinal(), this.#number),
        ),
      );
    }
    return descriptionsOf(
      call(() => native.setting_describe_operations(this.#family(), this.#ordinal(), this.#number)),
    );
  }

  /**
   * Every position of the Hermann–Mauguin symbol of the setting along its symmetry directions
   * (ITA 2016 Table 2.1.3.1, p. 151), with the entry of the full symbol at it and the elements
   * along each of its directions. A triclinic class and an oblique plane point group have none.
   *
   * @throws TypeError for a setting of a group with translations.
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').standardSetting().symbolPositions().map((p) => p.symbol); // => ['m', '1']
   * ```
   */
  symbolPositions(this: Setting<PointGroupKey>): readonly SymbolPosition[] {
    this.#of(POINT_FAMILIES, 'Setting.symbolPositions');
    return positionsOf(
      call(() => native.setting_symbol_positions(this.#family(), this.#ordinal(), this.#number)),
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
   * const s = CrystalClass.of('m-3m').standardSetting();
   * [new Hkl(1, 0, 0), new Hkl(1, 1, 0), new Hkl(1, 1, 1)].map((h) => s.siteSymmetry(h).multiplicity); // => [6, 12, 8]
   * ```
   * @example
   * ```ts
   * import { FriezeGroup, Rational } from 'symcrys';
   *
   * // p11m: on the mirror line y = 0, but not at y = 1/2, as a frieze has no translation along b.
   * const s = FriezeGroup.of('p11m').standardSetting();
   * const half = new Rational(1, 2);
   * s.siteSymmetry([half, Rational.ZERO]).operations; // => [0, 1]
   * s.siteSymmetry([Rational.ZERO, half]).isGeneral; // => true
   * s.siteSymmetry([0.3, 1e-9]).site; // => [0.3, 0]
   * s.siteSymmetry([0.3, 1e-9], { tolerance: 1e-12 }).isGeneral; // => true
   * ```
   * @example
   * ```ts
   * import { MagneticPointGroup, Rational } from 'symcrys';
   *
   * // In 4'/m the point 0,0,1/2 on the fourfold axis is fixed by 1, 2, 4⁺' and 4⁻'.
   * const s = MagneticPointGroup.of("4'/m").standardSetting();
   * const site = s.siteSymmetry([Rational.ZERO, Rational.ZERO, new Rational(1, 2)]);
   * site.group.map((op) => op.timeReversal()); // => [false, false, true, true]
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
  siteSymmetry(this: Setting<MagneticPointGroup>, x: Uvw): SiteSymmetry<Uvw, PointOp<boolean>>;
  siteSymmetry(this: Setting<MagneticPointGroup>, x: Hkl): SiteSymmetry<Hkl, PointOp<boolean>>;
  siteSymmetry(
    this: Setting<MagneticPointGroup>,
    x: readonly Rational[],
  ): SiteSymmetry<readonly Rational[], PointOp<boolean>>;
  siteSymmetry(
    this: Setting<MagneticPointGroup>,
    x: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): SiteSymmetry<readonly number[], PointOp<boolean>>;
  siteSymmetry(
    this: Setting<AffineGroupKey>,
    x: readonly Rational[],
  ): SiteSymmetry<readonly Rational[], AffineOp>;
  siteSymmetry(
    this: Setting<AffineGroupKey>,
    x: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): SiteSymmetry<readonly number[], AffineOp>;
  siteSymmetry(this: Setting<PointGroupKey>, x: Uvw): SiteSymmetry<Uvw, PointOp<boolean | undefined>>;
  siteSymmetry(this: Setting<PointGroupKey>, x: Hkl): SiteSymmetry<Hkl, PointOp<boolean | undefined>>;
  siteSymmetry(
    this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>,
    x: readonly Rational[],
  ): SiteSymmetry<readonly Rational[], PointOp<boolean | undefined> | AffineOp>;
  siteSymmetry(
    this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>,
    x: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): SiteSymmetry<readonly number[], PointOp<boolean | undefined> | AffineOp>;
  siteSymmetry(
    this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>,
    x: Site,
    options?: { readonly tolerance?: number | undefined },
  ): SiteSymmetry<Site, PointOp<boolean | undefined> | AffineOp> {
    const operation = 'Setting.siteSymmetry';
    if (x instanceof Uvw || x instanceof Hkl) {
      this.#of(POINT_FAMILIES, operation);
      this.#noOptions(options, operation);
      const [kind, type] = x instanceof Uvw ? (['uvw', 'Uvw'] as const) : (['hkl', 'Hkl'] as const);
      return siteSymmetryOf(
        type,
        call(() =>
          native.setting_site_symmetry(
            this.#family(),
            this.#ordinal(),
            this.#number,
            kind,
            vectorInput('indices', x.indices, 'the indices of the site', operation),
          ),
        ),
      ) as SiteSymmetry<Site, PointOp<boolean | undefined> | AffineOp>;
    }
    const [kind, point] = pointInput(x, operation);
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    return siteSymmetryOf(
      kind,
      call(() =>
        native.setting_site_symmetry_point(
          this.#family(),
          this.#ordinal(),
          this.#number,
          kind,
          point,
          tolerance,
        ),
      ),
    ) as SiteSymmetry<Site, PointOp<boolean | undefined> | AffineOp>;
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
   * CrystalClass.of('-3m').standardSetting().orbit(new Hkl(1, 0, 1)).map((e) => String(e.image)); // => ['(101)', '(-111)', '(0-11)', '(01-1)', '(1-1-1)', '(-10-1)']
   * ```
   * @example
   * ```ts
   * import { PlaneGroup, Rational } from 'symcrys';
   *
   * // The position c of p2mg, 1/4,y; 3/4,-y (ITA 2016, p. 182), at y = 1/3.
   * const orbit = PlaneGroup.of('p2mg').standardSetting().orbit([new Rational(1, 4), new Rational(1, 3)]);
   * orbit.map((e) => e.image.map(String).join(',')); // => ['1/4,1/3', '3/4,2/3']
   * ```
   */
  orbit(this: Setting<PointGroupKey>, x: Uvw): readonly OrbitEntry<Uvw>[];
  orbit(this: Setting<PointGroupKey>, x: Hkl): readonly OrbitEntry<Hkl>[];
  orbit(x: readonly Rational[]): readonly OrbitEntry<readonly Rational[]>[];
  orbit(x: readonly number[], options?: { readonly tolerance?: number | undefined }): readonly OrbitEntry<readonly number[]>[];
  orbit(
    this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>,
    x: Site,
    options?: { readonly tolerance?: number | undefined },
  ): readonly OrbitEntry<Site>[] {
    const operation = 'Setting.orbit';
    if (x instanceof Uvw || x instanceof Hkl) {
      this.#of(POINT_FAMILIES, operation);
      this.#noOptions(options, operation);
      const [kind, type] = x instanceof Uvw ? (['uvw', 'Uvw'] as const) : (['hkl', 'Hkl'] as const);
      return orbitOf(
        type,
        call(() =>
          native.setting_orbit(
            this.#family(),
            this.#ordinal(),
            this.#number,
            kind,
            vectorInput('indices', x.indices, 'the indices of the site', operation),
          ),
        ),
      );
    }
    const [kind, point] = pointInput(x, operation);
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    return orbitOf(
      kind,
      call(() =>
        native.setting_orbit_point(this.#family(), this.#ordinal(), this.#number, kind, point, tolerance),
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
   * LineGroup.of('pm').standardSetting().wyckoffPosition([new Rational(1, 2)]).letter(); // => 'b'
   * // m-3m: the point 1,1,0 on the line x,x,0, the position c of site symmetry m.m2.
   * const c = CrystalClass.of('m-3m').standardSetting().wyckoffPosition([1, 1, 1e-6]);
   * [c.letter(), c.siteSymmetrySymbol()]; // => ['c', 'm.m2']
   * ```
   * @example
   * ```ts
   * import { MagneticPointGroup, Setting } from 'symcrys';
   *
   * // 6'm'm: the point 1,-1,0 lies in the primed mirror x,-x,z, which keeps the moment [u,-u,w]
   * // (Litvin 2007, P6'm'm, No. 183.3.1417).
   * const e = Setting.parse(MagneticPointGroup, "6'm'm").wyckoffPosition([1, -1, 0]);
   * [e.siteSymmetrySymbol(), e.moments()[0]]; // => [".m'.", [[1, 0, 0], [-1, 0, 0], [0, 0, 1]]]
   * ```
   */
  wyckoffPosition(this: Setting<MagneticPointGroup>, x: readonly Rational[]): MagneticWyckoffPosition;
  wyckoffPosition(
    this: Setting<MagneticPointGroup>,
    x: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): MagneticWyckoffPosition;
  wyckoffPosition(
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup | AffineGroupKey>,
    x: readonly Rational[],
  ): WyckoffPosition;
  wyckoffPosition(
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup | AffineGroupKey>,
    x: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): WyckoffPosition;
  wyckoffPosition(
    this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>,
    x: readonly Rational[],
  ): WyckoffPosition | MagneticWyckoffPosition;
  wyckoffPosition(
    this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>,
    x: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): WyckoffPosition | MagneticWyckoffPosition;
  wyckoffPosition(
    this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>,
    x: Point,
    options?: { readonly tolerance?: number | undefined },
  ): WyckoffPosition | MagneticWyckoffPosition {
    const operation = 'Setting.wyckoffPosition';
    const [kind, point] = pointInput(x, operation);
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    return (this.#isMagnetic() ? magneticWyckoffPositionOf : wyckoffPositionOf)(
      call(() =>
        native.setting_wyckoff_position(
          this.#family(),
          this.#ordinal(),
          this.#number,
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
   * PlaneGroup.of('p2mm').standardSetting().wyckoffPositions().map((p) => `${p.multiplicity()}${p.letter()} ${p.siteSymmetrySymbol()}`); // => ['4i 1', '2h .m.', '2g .m.', '2f ..m', '2e ..m', '1d 2mm', '1c 2mm', '1b 2mm', '1a 2mm']
   * ```
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // Of a magnetic point group those of its family group, the site symmetries primed.
   * MagneticPointGroup.of("4'").standardSetting().wyckoffPositions().map((p) => `${p.letter()} ${p.siteSymmetrySymbol()}`); // => ['b 1', "a 4'.."]
   * ```
   */
  wyckoffPositions(this: Setting<MagneticPointGroup>): readonly MagneticWyckoffPosition[];
  wyckoffPositions(this: Setting<CrystalClass | PlanePointGroup | LinePointGroup | AffineGroupKey>): readonly WyckoffPosition[];
  wyckoffPositions(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): readonly WyckoffPosition[] | readonly MagneticWyckoffPosition[];
  wyckoffPositions(this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): readonly WyckoffPosition[] | readonly MagneticWyckoffPosition[] {
    return (this.#isMagnetic() ? magneticWyckoffPositionsOf : wyckoffPositionsOf)(
      call(() => native.setting_wyckoff_positions(this.#family(), this.#ordinal(), this.#number)),
    );
  }

  /**
   * The distance of a point to every Wyckoff position, in the order of {@link
   * Setting.wyckoffPositions}, each with the nearest point of the position: per coordinate modulo
   * the lattice, the largest amount by which a coordinate moves onto the position; with the option
   * `latticeBasis`, the Cartesian vectors of the cell as the columns of a `LatticeBasis`, for a
   * point in floating point Euclidean in its metric, which the operations of the group keep within
   * the tolerance. Decided exactly: an exact point gives exact distances.
   *
   * @throws The errors of {@link Setting.siteSymmetry} for a point; a `TypeError` for a setting of
   * a magnetic point group, a lattice basis that is no `LatticeBasis` or options with an exact
   * point; a `RangeError` for a lattice
   * basis of another dimension; a {@link SymcrysError} of the kind `MetricNotKept` for a lattice
   * basis whose metric an
   * operation does not keep within the tolerance, `Overflow` where an exact distance or point
   * does not fit, `OutOfRange` for one beyond the range of numbers.
   * @example
   * ```ts
   * import { FriezeGroup, LatticeBasis, Rational } from 'symcrys';
   *
   * // p2mg: the point 1/10,7/3 lies 3/20 from the mirror line 1/4,y and 7/3 from the twofold
   * // points on y = 0, as a frieze has no translation along b.
   * const s = FriezeGroup.of('p2mg').standardSetting();
   * s.wyckoffDistances([new Rational(1, 10), new Rational(7, 3)]).map((d) => String(d.distance)); // => ['0', '3/20', '7/3']
   * // p2mm with a = 2 and b = 3: 0.2,0.5 lies 0.4 from the mirror line 0,y (d).
   * const latticeBasis = new LatticeBasis([[2, 0], [0, 3]]);
   * FriezeGroup.of('p2mm').standardSetting().wyckoffDistances([0.2, 0.5], { latticeBasis }).find((d) => d.position.letter() === 'd')?.distance; // => 0.4
   * ```
   */
  wyckoffDistances(
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup | AffineGroupKey>,
    point: readonly Rational[],
  ): readonly WyckoffDistance<readonly Rational[]>[];
  wyckoffDistances(
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup | AffineGroupKey>,
    point: readonly number[],
    options?: { readonly latticeBasis?: LatticeBasis | undefined; readonly tolerance?: number | undefined },
  ): readonly WyckoffDistance<readonly number[]>[];
  wyckoffDistances(
    this: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>,
    x: Point,
    options?: { readonly latticeBasis?: LatticeBasis | undefined; readonly tolerance?: number | undefined },
  ): readonly WyckoffDistance<readonly Rational[] | readonly number[]>[] {
    const operation = 'Setting.wyckoffDistances';
    this.#of(PLAIN_FAMILIES, operation);
    const [kind, point] = pointInput(x, operation);
    const { latticeBasis, tolerance } = optionsOf(options, operation, ['latticeBasis', 'tolerance']);
    if (latticeBasis !== undefined) instance(latticeBasis, LatticeBasis, 'the lattice basis', operation);
    return distancesOf(
      kind === 'exact',
      call(() =>
        native.setting_wyckoff_distances(
          this.#family(),
          this.#ordinal(),
          this.#number,
          kind,
          point,
          Input.of(operation, (w) => w.option(latticeBasis?.basis(), (w, b) => w.rows(b, 'the lattice basis', 'numbers'))),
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
   * PlaneGroup.of('p4').standardSetting().symmetryElements().map((e) => `${e.n} ${e.location}`); // => ['4 0,0', '4 1/2,1/2', '2 1/2,0', '2 0,1/2']
   * ```
   */
  symmetryElements(): readonly SymmetryElement[] {
    return elementsOf(
      call(() => native.setting_symmetry_elements(this.#family(), this.#ordinal(), this.#number)),
    );
  }

  /**
   * Every translate of the symmetry elements by the translations of the lattice and the
   * centring that meets the box with the corners `lower` and `upper`, boundary included: the
   * points inside it and the lines that cross or touch it, not clipped.
   *
   * @throws TypeError for a setting of a point group or corners that are no arrays of
   * `Rational`s; a `RangeError` for a corner of another dimension; a {@link SymcrysError} of the
   * kind `InvalidInput` where a coordinate of `lower` exceeds that of `upper`, `SymmetryElementsExceeded`
   * where the box meets more than `tolerances.SYMMETRY_ELEMENT_COUNT` elements, `Overflow` where a
   * coordinate of an element does not fit.
   * @example
   * ```ts
   * import { PlaneGroup, Rational } from 'symcrys';
   *
   * // p4 in the unit cell: the fourfold points at the corners and the centre, the twofold ones on
   * // the edges.
   * const [zero, one] = [Rational.ZERO, Rational.ONE];
   * const cell = PlaneGroup.of('p4').standardSetting().symmetryElementsIn([zero, zero], [one, one]);
   * [cell.filter((e) => e.n === 4).length, cell.filter((e) => e.n === 2).length]; // => [5, 4]
   * ```
   */
  symmetryElementsIn(
    this: Setting<AffineGroupKey>,
    lower: readonly Rational[],
    upper: readonly Rational[],
  ): readonly SymmetryElement[] {
    const operation = 'Setting.symmetryElementsIn';
    this.#of(AFFINE_FAMILIES, operation);
    return elementsOf(
      call(() =>
        native.setting_symmetry_elements_in(
          this.#family(),
          this.#ordinal(),
          this.#number,
          Input.of(operation, (w) => w.rationals(lower, 'lower')),
          Input.of(operation, (w) => w.rationals(upper, 'upper')),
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
   * FriezeGroup.of('p2mm').standardSetting().asymmetricUnit().inequalities().map((e) => [...e.coefficients, e.bound]); // => [[-1, 0, 0], [2, 0, 1], [0, -1, 0]]
   * ```
   */
  asymmetricUnit(this: Setting<AffineGroupKey>): AsymmetricUnit {
    this.#of(AFFINE_FAMILIES, 'Setting.asymmetricUnit');
    return unitOf(
      call(() => native.setting_asymmetric_unit(this.#family(), this.#ordinal(), this.#number)),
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
   * PlaneGroup.of('p31m').standardSetting().pointGroup().symbol(); // => '31m'
   * FriezeGroup.of('p11g').standardSetting().pointGroup().symbol(); // => '11m'
   * LineGroup.of('pm').standardSetting().pointGroup().key().toString(); // => 'm'
   * ```
   */
  pointGroup(this: Setting<PlaneGroup | FriezeGroup>): Setting<PlanePointGroup>;
  pointGroup(this: Setting<LineGroup>): Setting<LinePointGroup>;
  pointGroup(this: Setting<AffineGroupKey>): Setting<PlanePointGroup> | Setting<LinePointGroup>;
  pointGroup(this: Setting<AffineGroupKey>): Setting<PlanePointGroup> | Setting<LinePointGroup> {
    this.#of(AFFINE_FAMILIES, 'Setting.pointGroup');
    return settingOfData<PlanePointGroup | LinePointGroup>(
      call(() => native.setting_point_group(this.#family(), this.#ordinal(), this.#number)),
    ) as Setting<PlanePointGroup> | Setting<LinePointGroup>;
  }

  /**
   * The crystal forms of the setting, in the order of ITA 2016 Table 3.2.3.2 (pp. 745–769), each
   * position by its letter from the general one, its basic forms before its limiting forms; in
   * the plane the edge forms (Table 3.2.3.1, pp. 742–744), on the line the pedion and the
   * pinacoid.
   *
   * @throws TypeError for a setting of a magnetic point group or of a group with translations.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-42m').standardSetting().crystalForms().map((f) => f.formType()); // => ['TetragonalScalenohedron', 'DitetragonalPrism', 'TetragonalDipyramid', 'TetragonalDisphenoid', 'TetragonalPrism', 'TetragonalPrism', 'Pinacoid']
   * ```
   */
  crystalForms(this: Setting<CrystalClass>): readonly CrystalForm<CrystalFormType>[];
  crystalForms(this: Setting<PlanePointGroup>): readonly CrystalForm<PlaneCrystalFormType>[];
  crystalForms(this: Setting<LinePointGroup>): readonly CrystalForm<LineCrystalFormType>[];
  crystalForms(
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>,
  ): readonly CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType>[];
  crystalForms(
    this: Setting<PointGroupKey>,
  ): readonly CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType>[] {
    this.#of(PLAIN_POINT_FAMILIES, 'Setting.crystalForms');
    return formsOf(
      call(() => native.setting_crystal_forms(this.#family(), this.#ordinal(), this.#number)),
    );
  }

  /**
   * The form of a tensor under the group in this setting, in the Cartesian frame of
   * {@link Setting.cartesianOperations}; computed once by the crate. A crystal class takes a
   * {@link TensorSpec}, time-even; a magnetic point group a {@link MagneticTensorSpec}, whose
   * time-odd tensor changes sign under an operation with time reversal.
   *
   * @throws TypeError for a setting of a family without tensor forms, or a specification of
   * another kind than the group takes.
   * @example
   * ```ts
   * import { CrystalClass, TensorSpec } from 'symcrys';
   *
   * // The photoelastic p_ijkl of m-3 has 4 independent components, p11, p12, p13 and p44 (ITC
   * // Vol. D § 1.1.4.10.6.7, p. 29).
   * const p = new TensorSpec('Four', 'Polar', 'SymmetricPairs');
   * CrystalClass.of('m-3').standardSetting().tensorForm(p).parameters().length; // => 4
   * ```
   * @example
   * ```ts
   * import { MagneticPointGroup, MagneticTensorProperty } from 'symcrys';
   *
   * // The magnetoelectric α_ij of 4/m'm'm': α11 = α22 and α33 (ITC Vol. D Table 1.5.8.1, p. 139).
   * const alpha = MagneticTensorProperty.spec('Magnetoelectric');
   * MagneticPointGroup.of("4/m'm'm'").standardSetting().tensorForm(alpha).parameters(); // => [[0, 0], [2, 2]]
   * ```
   */
  tensorForm(this: Setting<CrystalClass>, spec: TensorSpec): TensorForm;
  tensorForm(this: Setting<MagneticPointGroup>, spec: MagneticTensorSpec): TensorForm;
  tensorForm(this: Setting<CrystalClass | MagneticPointGroup>, spec: TensorSpec | MagneticTensorSpec): TensorForm {
    const operation = 'Setting.tensorForm';
    this.#of(SPACE_FAMILIES, operation);
    // A specification of the other kind than the group takes is refused by the native module, as
    // that of a Cartesian group (`TakesSpec` of `src/tensors.rs`).
    const [rank, kind, intrinsic, parity] = specArgument(spec, 'the specification', operation);
    return tensorFormOf(
      call(() =>
        native.setting_tensor_form(this.#family(), this.#ordinal(), this.#number, rank, kind, intrinsic, parity),
      ),
    );
  }

  /**
   * The family group F of a magnetic point group, its crystal class, and the map onto it,
   * (W, θ) ↦ W, time reversal dropped (ITA 2016 § 3.6.2.1, p. 852): the setting of F in the same
   * frame, and for each operation of the magnetic group the operation of F it is mapped onto.
   *
   * @throws TypeError for a setting of a group of another family.
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // 41' maps each operation of 4 and the same one with time reversal onto it.
   * const map = MagneticPointGroup.of("41'").standardSetting().familyGroupMap();
   * [map.setting().toString(), map.correspondence()]; // => ['4', [0, 1, 2, 3, 0, 1, 2, 3]]
   * ```
   */
  familyGroupMap(this: Setting<MagneticPointGroup>): FamilyGroupMap<CrystalClass> {
    this.#of(MAGNETIC_FAMILIES, 'Setting.familyGroupMap');
    return familyGroupMapOf(
      call(() => native.setting_family_group_map(this.#family(), this.#ordinal(), this.#number)),
    ) as FamilyGroupMap<CrystalClass>;
  }

  /**
   * The unitary subgroup D of a magnetic point group, its operations without time reversal,
   * identified as a crystal class with the change of basis that carries its standard setting onto
   * them: D of a white or a grey group is its class, D of a black-and-white group F(D) a subgroup
   * of index 2 (ITA 2016 § 3.6.2.1, p. 852).
   *
   * @throws TypeError for a setting of a group of another family.
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // 4'/mmm' = D4h(D2h): D = mmm (ITC Vol. D Table 1.5.2.3, p. 111).
   * const d = MagneticPointGroup.of("4'/mmm'").standardSetting().unitarySubgroup();
   * [d.key().toString(), d.correspondence().length]; // => ['mmm', 8]
   * ```
   */
  unitarySubgroup(this: Setting<MagneticPointGroup>): Identified<CrystalClass> {
    this.#of(MAGNETIC_FAMILIES, 'Setting.unitarySubgroup');
    return identifiedOf(
      Identified,
      call(() => native.setting_unitary_subgroup(this.#family(), this.#ordinal(), this.#number)),
    ) as Identified<CrystalClass>;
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
    return call(() => native.setting_to_string(this.#family(), this.#ordinal(), this.#number));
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
   * Whether the two are the same setting: the same key, compared by `===`, and the same number.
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
  equals(other: Setting<Exclude<CatalogueKey, BlackWhitePointGroup>>): boolean {
    const o = instance(other, Setting, 'other', 'Setting.equals');
    return o.#key === this.#key && o.#number === this.#number;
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

  /** Whether the key is one of a magnetic point group. */
  #isMagnetic(): boolean {
    return MAGNETIC_FAMILIES.includes(this.#family());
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

}



/** The map onto a family group of a result of the crate: the setting of the group, with its
 * family, and the correspondence. */
function familyGroupMapOf(data: Float64Array): FamilyGroupMap<Exclude<CatalogueKey, BlackWhitePointGroup>> {
  return Flat.read(data, (r) => {
    const setting = readSetting(r);
    return given(FamilyGroupMap, setting, r.numbers()) as FamilyGroupMap<Exclude<CatalogueKey, BlackWhitePointGroup>>;
  });
}

/**
 * The family group F of a magnetic group and the map onto it, (W, θ) ↦ W: the setting of F in the
 * frame of the magnetic group, and for each operation of the magnetic group, in its order, the
 * 0-based index of the operation of that setting it is mapped onto. `F` is the type of the key of
 * F. A result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.FamilyGroupMap.html | FamilyGroupMap}
 * of the crate.
 * @example
 * ```ts
 * import { MagneticPointGroup } from 'symcrys';
 *
 * // 4'/mmm': each operation onto itself in 4/mmm, time reversal dropped.
 * const map = MagneticPointGroup.of("4'/mmm'").standardSetting().familyGroupMap();
 * map.setting().fullSymbol(); // => '4/m 2/m 2/m'
 * ```
 */
export class FamilyGroupMap<F extends Exclude<CatalogueKey, BlackWhitePointGroup>> {
  readonly #setting: Setting<F>;
  readonly #correspondence: readonly number[];

  private constructor(token: typeof GIVEN, setting: Setting<F>, correspondence: readonly number[]) {
    if (token !== GIVEN) {
      throw new TypeError('FamilyGroupMap: a map is given by familyGroupMap() of a setting of a magnetic group');
    }
    this.#setting = setting;
    this.#correspondence = correspondence;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link FamilyGroupMap.toJSON} writes, `{ setting, correspondence }`,
   * in the family `type` of F: the setting as its JSON form.
   *
   * @throws TypeError where `type` is no class of keys of a family group of a magnetic family or
   * `json` no object of the fields of their types; a `RangeError` for an index of no operation of
   * the setting, a negative index, or a correspondence that does not map onto each operation of the setting; a
   * {@link SymcrysError} of the kind `Overflow` for an index beyond 2⁵³ − 1; the errors of
   * {@link Setting.fromJSON}.
   * @example
   * ```ts
   * import { CrystalClass, FamilyGroupMap, MagneticPointGroup } from 'symcrys';
   *
   * const map = MagneticPointGroup.of("m'm'm").standardSetting().familyGroupMap();
   * FamilyGroupMap.fromJSON(CrystalClass, JSON.parse(JSON.stringify(map))).equals(map); // => true
   * ```
   */
  static fromJSON<F extends Exclude<CatalogueKey, BlackWhitePointGroup>>(type: { readonly prototype: F }, json: unknown): FamilyGroupMap<F> {
    const operation = 'FamilyGroupMap.fromJSON';
    return within(operation, () => {
      // The families of the family groups, each asked of the standard setting of the first key of
      // a magnetic family.
      const groups = MAGNETIC_FAMILIES.map((f) =>
        familyOf((keyOf(f, 0) as MagneticPointGroup).standardSetting().familyGroupMap().setting().key()),
      );
      familyOfType(type, groups, operation);
      const fields = jsonObject(json, 'FamilyGroupMap', '{ setting, correspondence }', operation);
      const setting = Setting.fromJSON(type, fields['setting']);
      const correspondence = jsonIntegerList(fields['correspondence'], 'correspondence', operation, 0);
      // The operations of the setting, which the overloads of `operations` type per family.
      const order = (setting as unknown as Setting<CrystalClass>).operations().length;
      const bad = correspondence.find((i) => i >= order);
      if (bad !== undefined) {
        throw new RangeError(
          `${operation}: the correspondence holds ${bad}, the index of no operation of the setting ` +
            `${String(setting)}, which has ${order}`,
        );
      }
      // A map onto F maps onto each of its operations (decision 22); the crate documents no order
      // of the operations of the magnetic group, which is not checked.
      const missed = Array.from({ length: order }, (_, i) => i).find((i) => !correspondence.includes(i));
      if (missed !== undefined) {
        throw new RangeError(
          `${operation}: the correspondence maps onto each of the ${order} operations of the setting ` +
            `${String(setting)}, not onto operation ${missed}`,
        );
      }
      return given(FamilyGroupMap, setting, correspondence) as FamilyGroupMap<F>;
    });
  }

  /**
   * The setting of the family group F in the frame of the magnetic group: the one with its
   * operations, time reversal dropped.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("2'/m").setting(2).familyGroupMap().setting().fullSymbol(); // => '1 1 2/m'
   * ```
   */
  setting(): Setting<F> {
    return this.#setting;
  }

  /**
   * For each operation of the magnetic group, in its order, the 0-based index of the operation of
   * {@link FamilyGroupMap.setting} it is mapped onto: operation k itself for a white or
   * black-and-white group; for a grey group, which lists the operations of F and then the same
   * ones with time reversal, both onto the one of F.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("-11'").standardSetting().familyGroupMap().correspondence(); // => [0, 1, 0, 1]
   * ```
   */
  correspondence(): readonly number[] {
    return this.#correspondence;
  }

  /**
   * The JSON form: the setting as its JSON form and the correspondence, which
   * {@link FamilyGroupMap.fromJSON} reads in the family of F.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * JSON.stringify(MagneticPointGroup.of("2'").standardSetting().familyGroupMap()); // => '{"setting":"1 2 1","correspondence":[0,1]}'
   * ```
   */
  toJSON(): { setting: Setting<F>; correspondence: readonly number[] } {
    return { setting: this.#setting, correspondence: this.#correspondence };
  }

  /**
   * Whether the two are the same map, field by field.
   *
   * @throws TypeError where `other` is no `FamilyGroupMap`.
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * const grey = MagneticPointGroup.of("21'").standardSetting().familyGroupMap();
   * grey.equals(MagneticPointGroup.of("2'").standardSetting().familyGroupMap()); // => false
   * ```
   */
  equals(other: FamilyGroupMap<Exclude<CatalogueKey, BlackWhitePointGroup>>): boolean {
    const o = instance(other, FamilyGroupMap, 'other', 'FamilyGroupMap.equals') as FamilyGroupMap<Exclude<CatalogueKey, BlackWhitePointGroup>>;
    return o.#setting.equals(this.#setting) && sameNumbers(o.#correspondence, this.#correspondence);
  }
}

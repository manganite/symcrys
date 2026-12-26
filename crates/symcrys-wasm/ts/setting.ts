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
import { jsonIndices, jsonOnto, jsonText, options as optionsOf } from './arguments.js';
import { affineDescriptionsOf, descriptionsOf, positionsOf } from './descriptions.js';
import type {
  AffineOperationDescription,
  OperationDescription,
  SymbolPosition,
} from './descriptions.js';
import { elementsOf, unitOf } from './elements.js';
import type { AsymmetricUnit, SymmetryElement } from './elements.js';
import { formOf, formsOf } from './forms.js';
import type { CrystalForm } from './forms.js';
import { Hkl, Uvw, readDirections } from './indices.js';
import type { SymbolicDirection } from './indices.js';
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
import { Identified, directionType, identifiedOf, orbitOf, siteSymmetryOf } from './sites.js';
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
 * A setting of a group: the group described on one choice of axes and, where it has translations,
 * of the origin.
 *
 * All that depends on the axes is asked of a setting: the operations, the symbols, site symmetry
 * and orbits, Wyckoff positions, symmetry elements, crystal forms and the forms of tensors. Most
 * groups have one setting. The monoclinic groups have three, with unique axis b, c or a; groups
 * whose symbol tells their orientation have one for each, such as `321` and `312` or `mm2`, `2mm`
 * and `m2m`; and the trigonal groups have settings on hexagonal and on rhombohedral axes. The
 * settings of a group are numbered from 1, and setting 1 is the standard one. Another cell of the
 * same lattice is no setting, but a change of coordinates ({@link LatticeCell.changeTo}).
 *
 * Given by the key of the group (`standardSetting()`, `setting(2)`, `settingWith(...)`,
 * `settings()`), or read from its text by {@link Setting.parse}. A method that does not apply to a
 * family, such as {@link Setting.asymmetricUnit} to a point group, throws a `TypeError`. Immutable;
 * two settings are compared by {@link Setting.equals}.
 *
 * The operations of the crystal classes, the plane point groups and the plane and frieze groups
 * stand in the order of the International Tables, whose numbers, where they print them, count from
 * 1. For the settings with unique axis a, `2mm` and `m2m` of `mm2` and `11m` of the plane point
 * group `m` they list no operations; symcrys derives these from those of the listed settings by a
 * change of axes.
 *
 * Guide: {@link https://manganite.github.io/symcrys/settings.html | Settings}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#settings | Settings}, {@link https://manganite.github.io/symcrys/conventions.html#operations | Operations}.
 *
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
   * The setting that a text names, in the family `type`.
   *
   * The text is a short or full Hermann–Mauguin symbol, `312` or `3 1 2`, followed after a comma,
   * where the symbol alone does not tell the setting, by its axes or its unique axis, as in
   * `3 2, rhombohedral axes` and `2, unique axis c`. A symbol that several settings share is read
   * as the standard setting. The text that {@link Setting.toString} writes is read back as the same
   * setting.
   *
   * @throws TypeError where `type` is no class of keys with settings or `text` no string; a
   * {@link SymcrysError} of the kind `Parse` for a text that names no setting of the family.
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
   * Reads the JSON form that {@link Setting.toJSON} writes, the text of the setting, in the family
   * `type`, as {@link Setting.parse} reads it.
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
   * The group that the setting describes.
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
   * Whether this is the standard setting of the group, setting 1.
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
   * The short Hermann–Mauguin symbol of the setting, such as `-3m1`, `-31m` or `pm`.
   *
   * It tells the orientation of `-3m1` and `-31m`, but not the unique axis of a monoclinic setting,
   * `2` in all three; the full symbol does ({@link Setting.fullSymbol}). Neither symbol always
   * tells hexagonal from rhombohedral axes, `3` on both; the text of the setting does
   * ({@link Setting.toString}).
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
   * The full Hermann–Mauguin symbol of the setting, its entries separated by spaces, such as
   * `-3 2/m 1`, `1 1 2` or `p 1 m 1`.
   *
   * A `1` stands for directions along which there is no symmetry.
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
   * The operations of the group, in the basis of the setting, the identity first.
   *
   * - **A point group:** its matrices W. A white or black-and-white magnetic point group has them
   *   in the order of its family group, each with or without time reversal; a grey one lists the
   *   operations of its family group, then the same ones combined with time reversal.
   * - **A group with translations:** its operations (W, w), one for each coset of the lattice
   *   translations, with the components of w along the lattice in [0, 1). A centred group lists
   *   them once without and then once with the centring translation.
   *
   * The indices of operations in other results, such as {@link SiteSymmetry.operations}, count in
   * this order, from 0.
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
   * // p2mg: 1, 2, the mirror line 1/4,y and the glide line x,0.
   * PlaneGroup.of('p2mg').standardSetting().operations().map(String); // => ['x,y', '-x,-y', '-x+1/2,y', 'x+1/2,-y']
   * ```
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // 4': 1, 2 and the two rotations 4' about c, each with the image of a magnetic moment, which
   * // time reversal reverses.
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
   * Operations that generate the group: the others are products of them.
   *
   * Each enlarges the group of those before it, and {@link Setting.operations} lists the elements
   * as they arise. A centring translation stands first here but is applied last: the operations
   * with it are the second half of the list. The identity and the lattice translations are left
   * out. A magnetic point group has the generators of its family group, each with or without time
   * reversal, and a grey one time reversal itself, 1′, as the last.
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
   * // c2mm: the centring translation, the rotation 2 and a reflection.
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
   * The change of coordinates from the standard setting of the group to this one, exact.
   *
   * The columns of its matrix P are the basis vectors of this setting in the basis of the standard
   * one, (a′, b′, c′) = (a, b, c)·P; the origin stays where it is. For the standard setting it is
   * the identity. The operations of the standard setting changed by it ({@link SymOp.transformed})
   * are those of this setting, for some settings in another order.
   *
   * Guide: {@link https://manganite.github.io/symcrys/settings.html#the-change-from-the-standard-setting | The change from the standard setting}.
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
   * The basis vectors of the setting in the frame of its {@link Setting.cartesianOperations}, the
   * columns of a matrix B, so that R = B·W·B⁻¹ for the matrix W of an operation.
   *
   * Their lengths are 1, for rhombohedral axes those of the obverse cell of a hexagonal cell with
   * edges 1: (2a + b + c)/3, (−a + b + c)/3 and (−a − 2b + c)/3. It is not the cell of a crystal,
   * which {@link CellParameters.latticeBasis} gives.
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
   * The operations of the setting as orthogonal matrices in Cartesian coordinates, in the order of
   * {@link Setting.operations}, with their time reversal.
   *
   * The axes of the frame are x ∥ a, y ∥ b and z ∥ c; for hexagonal axes b lies at 120° from a in
   * the plane of x and y, and for rhombohedral axes the frame is that of the obverse hexagonal
   * cell, with the threefold axis along z. For a monoclinic or triclinic class, whose operations
   * are the same whatever its free angles are, a, b and c are taken along x, y and z. Settings of
   * point groups have Cartesian operations.
   *
   * Guide: {@link https://manganite.github.io/symcrys/operations.html#the-cartesian-frame-of-a-setting | The Cartesian frame of a setting}.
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
   * The generators of the setting as orthogonal matrices in Cartesian coordinates, in the order of
   * {@link Setting.generators}, with their time reversal.
   *
   * The frame is that of {@link Setting.cartesianOperations}, of which each is one.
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
   * The Cartesian group of the setting: its operations as orthogonal matrices, in the order of
   * {@link Setting.operations}, as a group to be asked about directions in Cartesian coordinates.
   *
   * It gives the site symmetry and the orbit of such a direction within a tolerance
   * ({@link CartesianGroup.siteSymmetry}), with the indices of the operations of the setting; as
   * these are exact, every tolerance of a direction, above 0 and below 1, is accepted. The axes of
   * the setting lie in the Cartesian frame as {@link Setting.cartesianOperations} states. Settings
   * of point groups have it.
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
   * The Wyckoff position of a direction in Cartesian coordinates, such as the normal of a surface,
   * within a tolerance: that of the points on the direction, seen from the origin.
   *
   * The direction lies in the frame of the {@link Setting.cartesianOperations}, and it is set onto an
   * axis or a plane as {@link CartesianGroup.siteSymmetry} of the {@link Setting.cartesianGroup} sets
   * it, so that the two always agree. The `tolerance`, 10⁻⁵ (`EPSILON`) where it is not given, is the
   * distance of the unit vector from the element. {@link Setting.wyckoffPosition}, of a point by its
   * coordinates in the basis, compares each coordinate instead, so that near the tolerance its answer
   * can be another for the same direction. The position `o`, the origin where it is a position of its
   * own, is that of no direction.
   *
   * @throws The errors of {@link CartesianGroup.siteSymmetry} for the direction and the tolerance; a
   * `TypeError` for a setting of a group with translations.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * // A pole at 1.2·10⁻⁴ from the mirror plane x,y,y of m-3m.
   * const cubic = CrystalClass.of('m-3m').standardSetting();
   * const pole = [0.390524, 0.650873, 0.651042];
   * cubic.cartesianWyckoffPosition(pole).siteSymmetrySymbol(); // => '1'
   * cubic.cartesianWyckoffPosition(pole, { tolerance: 1e-3 }).siteSymmetrySymbol(); // => '..m'
   * ```
   */
  cartesianWyckoffPosition(
    this: Setting<MagneticPointGroup>,
    direction: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): MagneticWyckoffPosition;
  cartesianWyckoffPosition(
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>,
    direction: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): WyckoffPosition;
  cartesianWyckoffPosition(
    this: Setting<PointGroupKey>,
    direction: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): WyckoffPosition | MagneticWyckoffPosition;
  cartesianWyckoffPosition(
    this: Setting<PointGroupKey>,
    direction: readonly number[],
    options?: { readonly tolerance?: number | undefined },
  ): WyckoffPosition | MagneticWyckoffPosition {
    const operation = 'Setting.cartesianWyckoffPosition';
    this.#of(POINT_FAMILIES, operation);
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    const input = Input.of(operation, (w) => w.numbers(direction, 'the direction'));
    return (this.#isMagnetic() ? magneticWyckoffPositionOf : wyckoffPositionOf)(
      call(() =>
        native.setting_cartesian_wyckoff_position(this.#family(), this.#ordinal(), this.#number, input, tolerance),
      ),
    );
  }

  /**
   * The map of the operations onto the point group, (W, w) ↦ W: the operations of the point group,
   * and which of them each of the {@link Setting.operations} has as its linear part.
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
   * What the point group in this setting fixes of the parameters of its conventional cell, and what
   * is left to be determined.
   *
   * A magnetic point group has the restrictions of its family group.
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
   * The axes of a setting of a trigonal or hexagonal group, hexagonal or rhombohedral; `undefined`
   * for every other group.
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
   * The unique axis of a setting of a monoclinic group, the one along the twofold axis or normal to
   * the mirror plane; `undefined` for every other group.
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
   * What each operation of the setting is, in the order of {@link Setting.operations}.
   *
   * - An operation of a **point group** is described by the data of its Seitz symbol, an
   *   {@link OperationDescription}: kind, n, axis and sense.
   * - An operation of a **group with translations** is described by an
   *   {@link AffineOperationDescription}, which gives besides the location of its symmetry element
   *   and its glide vector.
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
   * // p2mg: 1, the rotation 2 about 0,0, the reflection in 1/4,y, the glide reflection in x,0.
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
   * The positions of the Hermann–Mauguin symbol of a point group in this setting, each with its
   * symmetry directions and the elements along them.
   *
   * A triclinic class, and in the plane the groups `1` and `2`, have no positions. In the plane the
   * positions are those after the rotation point; a point group of the line has one, the direction
   * `[1]` of the line. In a magnetic point group the entries carry the primes of time reversal,
   * `4'/m`, and a grey group has the entries of its class, without its `1'`; the elements are those
   * of the operations with and without time reversal alike.
   *
   * The positions are those of the axes of the setting: the twofold axes of `321` lie along the
   * second set of hexagonal axes, those of `312` along the third.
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
   * The polar axes of a point group in this setting: the axes of its rotations whose two senses are
   * not equivalent.
   *
   * They are equivalent to each other, each given in the sense that an operation carries the first
   * one onto. A direction can be polar without being an axis: every direction is that is not among
   * the {@link Setting.nonpolarDirections}, so that the classes `1` and `m` have polar directions
   * but no polar axis. In the plane and on a line no rotation has an axis, and the list is empty. A
   * magnetic point group has the polar axes of its crystal class: the two senses are compared as
   * directions, which time reversal leaves as they are.
   *
   * @throws TypeError for a setting of a group with translations.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * // The twofold axes of quartz, class 32, are polar, its threefold axis is not.
   * CrystalClass.of('32').standardSetting().polarAxes().map(String); // => ['[100]', '[010]', '[-1-10]']
   * ```
   */
  polarAxes(this: Setting<PointGroupKey>): readonly Uvw[] {
    this.#of(POINT_FAMILIES, 'Setting.polarAxes');
    const data = call(() => native.setting_polar_axes(this.#family(), this.#ordinal(), this.#number));
    return Flat.read(data, (r) => r.list((t) => given(Uvw, t.numbers())));
  }

  /**
   * The nonpolar directions of a point group in this setting: those that an operation carries onto
   * their opposites, as sets with free letters, equivalent sets together.
   *
   * A set is a plane of directions, such as those normal to a twofold axis, or one direction, the
   * normal of a mirror plane or the axis of a rotoinversion that lies in no such plane. Every other
   * direction is polar. Where the group holds the inversion every direction is nonpolar, `[u,v,w]`,
   * and there is no set where every direction is polar. The sets are in the order of the symmetry
   * directions to which they belong. A magnetic point group has the nonpolar directions of its
   * crystal class.
   *
   * @throws TypeError for a setting of a group with translations.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * // In quartz the directions normal to a twofold axis.
   * const sets = CrystalClass.of('32').standardSetting().nonpolarDirections();
   * sets.map((equivalent) => equivalent.map(String)); // => [['[u,2u,w]', '[2u,u,w]', '[u,-u,w]']]
   * ```
   */
  nonpolarDirections(this: Setting<PointGroupKey>): readonly (readonly SymbolicDirection[])[] {
    this.#of(POINT_FAMILIES, 'Setting.nonpolarDirections');
    const data = call(() =>
      native.setting_nonpolar_directions(this.#family(), this.#ordinal(), this.#number),
    );
    return Flat.read(data, (r) => r.list((sets) => sets.list(readDirections)));
  }

  /**
   * The site symmetry of a direction, a face or a point: the operations of the group that leave it
   * unchanged.
   *
   * - **A lattice direction or a face,** {@link Uvw} or {@link Hkl} (an edge in the plane), is
   *   asked of a point group; for a group with translations, {@link PointGroupMap} answers it. A
   *   direction counts with its sense: the reflection normal to `[001]` maps it onto `[00-1]`, and
   *   does not belong to its site symmetry.
   * - **A point** is given by its coordinates in the basis of the setting. In a group with
   *   translations an operation belongs to its site symmetry where it maps the point onto itself or
   *   onto a lattice translate; in a frieze group these are the translates along a. Exact
   *   coordinates, {@link Rational}s, are decided exactly.
   *
   * A point in floating point is first moved onto the most special position within a tolerance: a
   * rotation point rather than a mirror line through it, and of equally special positions the
   * nearest. The `tolerance`, 10⁻⁵ (`EPSILON`) where it is not given, bounds the difference of each
   * coordinate. A coordinate rounded to four places, 0.3333 for 1/3, needs a tolerance of 10⁻⁴.
   *
   * Time reversal moves neither a direction nor a point, so that an operation of a magnetic point
   * group counts with or without it.
   *
   * @throws TypeError where `x` is no `Uvw`, `Hkl` or array of coordinates, a point mixes
   * `Rational`s and numbers, a direction or a face is asked of a group with translations, or a
   * tolerance is given with a site that is decided exactly; a `RangeError` for a site of another
   * dimension; a {@link SymcrysError} of the kind `ZeroVector` for a direction that is the zero
   * vector, `InvalidTolerance` for a tolerance that is not above 0 and below 1/2
   * (`tolerances.POINTS_TOLERANCE_BOUND`), `NotFinite` for a coordinate that is not finite,
   * `OutOfRange` where a coordinate of the point moved onto its position is beyond the range of
   * `number`.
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
      this.#ofPointGroup(operation);
      this.#noOptions(options, operation);
      const type = directionType(x, operation);
      return siteSymmetryOf(
        type,
        call(() =>
          native.setting_site_symmetry(
            this.#family(),
            this.#ordinal(),
            this.#number,
            type,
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
   * The orbit of a direction, a face or a point: all that the group makes of it, each once.
   *
   * The given one comes first, the others in the order in which {@link Setting.operations} reach
   * them; each entry holds the operations that map the given one onto it. The faces of a crystal
   * form are the orbit of one of them. The number of entries is the
   * {@link SiteSymmetry.multiplicity} of the site symmetry. In a group with translations the orbit
   * of a point holds its images in one cell, with coordinates along the lattice in [0, 1).
   *
   * `x` and `tolerance` are passed as to {@link Setting.siteSymmetry}, and a point in floating
   * point is first moved as there.
   *
   * @throws The errors of {@link Setting.siteSymmetry}, and a {@link SymcrysError} of the kind
   * `Overflow` or, in floating point, `OutOfRange` for an image that does not fit.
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
   * // The position c of p2mg, 1/4,y; 3/4,-y, at y = 1/3.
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
      this.#ofPointGroup(operation);
      this.#noOptions(options, operation);
      const type = directionType(x, operation);
      return orbitOf(
        type,
        call(() =>
          native.setting_orbit(
            this.#family(),
            this.#ordinal(),
            this.#number,
            type,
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
   * The Wyckoff position to which a point belongs.
   *
   * The point is passed as to {@link Setting.siteSymmetry}: exact, or in floating point, then the
   * most special position within `tolerance`, 10⁻⁵ (`EPSILON`) where it is not given. Of a magnetic
   * point group it is a {@link MagneticWyckoffPosition}. The position of a face is that of its
   * crystal form ({@link Setting.crystalForm}).
   *
   * @throws The errors of {@link Setting.siteSymmetry} for a point, and a `TypeError` for a
   * direction or a face.
   * @example
   * ```ts
   * import { CrystalClass, LineGroup, Rational } from 'symcrys';
   *
   * // pm: the mirror point 1/2, the position b.
   * LineGroup.of('pm').standardSetting().wyckoffPosition([new Rational(1, 2)]).letter(); // => 'b'
   * // m-3m: the point 1,1,0 on the line x,x,0, the position c of site symmetry m.m2.
   * const c = CrystalClass.of('m-3m').standardSetting().wyckoffPosition([1, 1, 1e-6]);
   * [c.letter(), c.siteSymmetrySymbol()]; // => ['c', 'm.m2']
   * ```
   * @example
   * ```ts
   * import { MagneticPointGroup, Setting } from 'symcrys';
   *
   * // 6'm'm: the point 1,-1,0 lies in the primed mirror x,-x,z, which allows the moment u,-u,w.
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
   * The Wyckoff positions of the group: the general position first, then the special ones by
   * descending letter.
   *
   * A point group has positions too, such as the points on its axes and mirror planes. The origin
   * is a position of its own, the last, with the letter `o`, where it is the only point that every
   * operation leaves unchanged; in a polar group such as `4mm` it lies on the axis, the position
   * `a`. A magnetic point group has the positions of its family group, each a
   * {@link MagneticWyckoffPosition} with the magnetic site symmetry and the magnetic moment allowed
   * there.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // The nine positions of p2mm, each with its multiplicity, letter and site symmetry.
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
   * How far a point lies from every Wyckoff position, each with the point of the position nearest
   * to it, in the order of {@link Setting.wyckoffPositions}.
   *
   * The distance is the largest amount by which a coordinate has to change, a fraction of the edges
   * of the cell, with coordinates along lattice translations taken modulo 1. That of an exact point
   * is exact, and that to the general position is 0. With the option `latticeBasis`, for a point in
   * floating point, the distance is the Euclidean one in the unit of the basis, to the point that
   * is nearest there. The cell must have the symmetry of the group, a ⟂ b for a group with a mirror
   * line along a: for each operation R in Cartesian coordinates the entries of `|RᵀR − 1|` must be
   * below the `tolerance`, 10⁻⁵ (`EPSILON`) where it is not given. Not asked of a magnetic point
   * group: time reversal moves no point, and the distances are those of its family group.
   *
   * @throws The errors of {@link Setting.siteSymmetry} for a point; a `TypeError` for a setting of
   * a magnetic point group, a basis that is no `LatticeBasis` or options with an exact point; a
   * `RangeError` for a basis of another dimension; a {@link SymcrysError} of the kind
   * `MetricNotKept` for a basis whose cell does not have the symmetry of the group, `InvalidInput`
   * for a tolerance without a `latticeBasis`, `InvalidTolerance` for one that is not above 0 and
   * below 1 (`tolerances.METRIC_TENSORS_TOLERANCE_BOUND`), `Overflow` where an exact distance or
   * point does not fit, `OutOfRange` for one beyond the range of `number`, or a distance that is
   * not zero and rounds to zero.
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
   * The symmetry elements of the group: the points, lines and planes about which its operations
   * rotate, invert or reflect.
   *
   * In a group with translations each stands once for all its translates by the lattice and the
   * centring, given as the one with its constants in [0, 1) along the lattice;
   * {@link Setting.symmetryElementsIn} gives every one that meets a box. In a point group all pass
   * through the origin. A magnetic point group has the elements of its family group, each with or
   * without time reversal; a grey one has each twice, first without and then with it.
   *
   * Points come before lines and lines before planes, and among those of one dimension the axes and
   * points of higher order first.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // p4: the fourfold points 0,0 and 1/2,1/2, the twofold points 1/2,0 and 0,1/2.
   * PlaneGroup.of('p4').standardSetting().symmetryElements().map((e) => `${e.n} ${e.location}`); // => ['4 0,0', '4 1/2,1/2', '2 1/2,0', '2 0,1/2']
   * ```
   */
  symmetryElements(): readonly SymmetryElement[] {
    return elementsOf(
      call(() => native.setting_symmetry_elements(this.#family(), this.#ordinal(), this.#number)),
    );
  }

  /**
   * The symmetry elements of a group with translations that meet a box, such as all those of the
   * unit cell from 0,0 to 1,1.
   *
   * The box is given by its corners `lower` and `upper`, exact coordinates in the basis of the
   * setting, no coordinate of `lower` above that of `upper`; its boundary belongs to it. Every
   * translate is an element of its own here. A line that crosses or touches the box is given as a
   * line, not cut off at the boundary. The order is that of {@link Setting.symmetryElements}.
   *
   * @throws TypeError for a setting of a point group or corners that are no arrays of `Rational`s;
   * a `RangeError` for a corner of another dimension; a {@link SymcrysError} of the kind
   * `InvalidInput` where a coordinate of `lower` is above that of `upper`,
   * `SymmetryElementsExceeded` where the box meets more than 10⁶ elements
   * (`tolerances.SYMMETRY_ELEMENT_COUNT`), `Overflow` where a coordinate does not fit.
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
   * The asymmetric unit of a group with translations: a region that holds a point of every orbit,
   * and two points of one orbit only on its boundary.
   *
   * It is given by inequalities in the coordinates of the conventional cell, and by its vertices,
   * edges and unbounded directions: that of `p2mm` as a plane group is a rectangle, 0 ≤ x ≤ 1/2,
   * 0 ≤ y ≤ 1/2, as a frieze group the half-strip 0 ≤ x ≤ 1/2, 0 ≤ y.
   *
   * @throws TypeError for a setting of a point group.
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * // p2mm: 0 ≤ x ≤ 1/2 and 0 ≤ y, as −x ≤ 0, 2x ≤ 1 and −y ≤ 0.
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
   * The point group of a group with translations, in the setting whose operations are the linear
   * parts of its {@link Setting.operations}, in their order.
   *
   * `p4gm` has the point group `4mm`; `p31m` has `3m` in its setting 2, `31m`; the frieze group
   * `p1m1` has `m` with the reflection −x, y, and `p11m` and `p11g` have it in the setting `11m`,
   * with the reflection x, −y. A group made of a caller's operations gives its point group with a
   * change of basis instead ({@link AffineGroup.pointGroup}).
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
   * The crystal forms of a point group: for each kind of face the form that the group makes of it,
   * with its type and its face symmetry; in the plane of edges, on the line of points.
   *
   * They follow the letters of the Wyckoff positions, from the general one on. For each position
   * come its basic form, for faces with general indices, then its limiting forms, the special
   * shapes it takes at certain indices: for `4mm` the ditetragonal pyramid (hkl), then the
   * ditetragonal prism (hk0). In a cubic class the faces (hhl) give two forms, one for `|h| < |l|`,
   * then one for `|h| > |l|`: both are basic forms in `-43m` and `m-3m`, limiting forms in the
   * other classes. {@link Setting.crystalForm} gives the one that a given face makes.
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
   * The crystal form that a face makes: the one of {@link Setting.crystalForms} whose faces are
   * those equivalent to it; in the plane of an edge, on the line of a point.
   *
   * It is the form of these very indices, a limiting form where the face makes one: in `4mm` the
   * face (321) makes the ditetragonal pyramid (hkl), the face (210) the ditetragonal prism (hk0).
   * The two belong to one Wyckoff position, whose letter {@link CrystalForm.letter} gives. The
   * indices need not be coprime.
   *
   * The faces of the form are the {@link Setting.orbit} of the face. The face itself need not be the
   * one that {@link CrystalForm.millerIndices} writes, only equivalent to it for some values of the
   * letters. {@link CrystalForm.faceSymmetryOperations} are those of the written face;
   * {@link Setting.siteSymmetry} gives those of the face asked.
   *
   * @throws TypeError where `face` is no `Hkl`, and for a setting of a magnetic point group or of a
   * group with translations; a `RangeError` for a face of another dimension; a
   * {@link SymcrysError} of the kind `ZeroVector` for a face whose indices are all zero.
   * @example
   * ```ts
   * import { CrystalClass, Hkl } from 'symcrys';
   *
   * const setting = CrystalClass.of('4mm').standardSetting();
   * setting.crystalForm(new Hkl(3, 2, 1)).formType(); // => 'DitetragonalPyramid'
   * const prism = setting.crystalForm(new Hkl(2, 1, 0));
   * [prism.letter(), prism.formType(), prism.isBasic()]; // => ['d', 'DitetragonalPrism', false]
   * ```
   */
  crystalForm(this: Setting<CrystalClass>, face: Hkl): CrystalForm<CrystalFormType>;
  crystalForm(this: Setting<PlanePointGroup>, face: Hkl): CrystalForm<PlaneCrystalFormType>;
  crystalForm(this: Setting<LinePointGroup>, face: Hkl): CrystalForm<LineCrystalFormType>;
  crystalForm(
    this: Setting<CrystalClass | PlanePointGroup | LinePointGroup>,
    face: Hkl,
  ): CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType>;
  crystalForm(
    this: Setting<PointGroupKey>,
    face: Hkl,
  ): CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType> {
    const operation = 'Setting.crystalForm';
    this.#of(PLAIN_POINT_FAMILIES, operation);
    const { indices } = instance(face, Hkl, 'face', operation);
    const given = vectorInput('indices', indices, 'the indices of the face', operation);
    return formOf(
      call(() => native.setting_crystal_form(this.#family(), this.#ordinal(), this.#number, given)),
    );
  }

  /**
   * The form of a property tensor under a crystal class or a magnetic point group in this setting:
   * which components vanish, which are equal or related, and which are independent.
   *
   * The components refer to the Cartesian frame of {@link Setting.cartesianOperations}. A crystal
   * class takes a {@link TensorSpec}, a magnetic point group a {@link MagneticTensorSpec}, which
   * tells whether the tensor is time-even or time-odd: a time-odd tensor changes sign under an
   * operation with time reversal.
   *
   * @throws TypeError for a setting of a group of the plane, of the line or with translations, or
   * for a specification of the other kind.
   * @example
   * ```ts
   * import { CrystalClass, TensorSpec } from 'symcrys';
   *
   * // The photoelastic p_ijkl of m-3 has 4 independent components, p11, p12, p13 and
   * // p44.
   * const p = new TensorSpec('Four', 'Polar', 'SymmetricPairs');
   * CrystalClass.of('m-3').standardSetting().tensorForm(p).parameters().length; // => 4
   * ```
   * @example
   * ```ts
   * import { MagneticPointGroup, MagneticTensorProperty } from 'symcrys';
   *
   * // The magnetoelectric α_ij of 4/m'm'm': α11 = α22 and α33.
   * const alpha = MagneticTensorProperty.spec('Magnetoelectric');
   * MagneticPointGroup.of("4/m'm'm'").standardSetting().tensorForm(alpha).parameters(); // => [[0, 0], [2, 2]]
   * ```
   */
  tensorForm(this: Setting<CrystalClass>, spec: TensorSpec): TensorForm;
  tensorForm(this: Setting<MagneticPointGroup>, spec: MagneticTensorSpec): TensorForm;
  tensorForm(this: Setting<CrystalClass | MagneticPointGroup>, spec: TensorSpec | MagneticTensorSpec): TensorForm {
    // The components of the examples: ITC Vol. D § 1.1.4.10.6.7, p. 29; Table 1.5.8.1, p. 139.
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
   * The family group F of the magnetic group, time reversal dropped from its operations, and which
   * of its operations each operation of the magnetic group becomes.
   *
   * @throws TypeError for a setting of a group without time reversal.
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
   * The subgroup of the operations without time reversal, identified: its group, and the change of
   * basis from the standard setting of that group to the axes of this setting.
   *
   * Of a white or a grey group it is the crystal class, of a black-and-white group a subgroup with
   * half of the operations, on axes that need not be those of one of its settings.
   *
   * Guide: {@link https://manganite.github.io/symcrys/magnetic-point-groups.html#the-family-group-and-the-unitary-subgroup | The family group and the unitary subgroup}.
   *
   * @throws TypeError for a setting of a group without time reversal.
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // The operations of 4'/mmm' without time reversal are those of mmm.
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
   * The text of the setting: its full symbol, followed after a comma by the axes where the symbol
   * alone names another setting, such as `3 2, rhombohedral axes`.
   *
   * {@link Setting.parse} reads it back as the same setting.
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
   * The JSON form, the text of the setting, which {@link Setting.fromJSON} reads in the family of
   * its key.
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
   * Whether the two are the same setting: the same group, and the same number.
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

  /** Refuses a lattice direction or a face that `operation` is asked of for a setting of a group
   * with translations, whose settings answer it of points. */
  #ofPointGroup(operation: string): void {
    if (this.#isAffine()) {
      throw new TypeError(
        `${operation}: a lattice direction or a face is asked of the settings of a point group; ` +
          `this is a setting of the family ${this.#family()}: ask its pointGroupMap()`,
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
 * The family group F of a magnetic group, time reversal dropped from its operations, and for each
 * operation of the magnetic group the operation of F that it becomes.
 *
 * That of a magnetic point group is its crystal class: `4/mmm` of `4'/mmm'`, `4` of the grey group
 * `41'`. Given by {@link Setting.familyGroupMap}.
 *
 * Guide: {@link https://manganite.github.io/symcrys/magnetic-point-groups.html#the-family-group-and-the-unitary-subgroup | The family group and the unitary subgroup}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#magnetic-groups | Magnetic groups}.
 *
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
   * where `type` is the family of the family group, such as `CrystalClass`.
   *
   * @throws TypeError where `type` is no class of keys of a family group of a magnetic family or
   * `json` no object of the fields of their types; a `RangeError` for an index of no operation of
   * the setting, a negative index, or a correspondence that does not map onto each operation of the
   * setting; a {@link SymcrysError} of the kind `Overflow` for an index beyond ±(2⁵³ − 1); the
   * errors of {@link Setting.fromJSON}.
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
      const setting = jsonText(fields['setting'], 'setting', operation, (s) => Setting.fromJSON(type, s));
      // The operations of the setting, which the overloads of `operations` type per family.
      const order = (setting as unknown as Setting<CrystalClass>).operations().length;
      const correspondence = jsonIndices(fields['correspondence'], 'correspondence', order, operation);
      // The crate documents no order of the operations of the magnetic group, which is not checked.
      jsonOnto(correspondence, order, `the setting ${String(setting)}`, operation);
      return given(FamilyGroupMap, setting, correspondence) as FamilyGroupMap<F>;
    });
  }

  /**
   * The setting of the family group on the axes of the magnetic group.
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
   * For each operation of the magnetic group, in its order, the index of the operation of
   * {@link FamilyGroupMap.setting} that it becomes, counted from 0.
   *
   * In a white or black-and-white group, operation k becomes operation k. A grey group lists the
   * operations without time reversal first and then the same ones with it, so that two of its
   * operations become one.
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
   * The JSON form: the setting as its text and the correspondence, which
   * {@link FamilyGroupMap.fromJSON} reads.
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

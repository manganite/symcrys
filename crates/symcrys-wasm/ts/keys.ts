// The keys of the families of the catalogue (`crates/MAPPING.md`, rule K, decision 11): of the
// point groups `CrystalClass`, `MagneticPointGroup` (and of its subset `BlackWhitePointGroup`),
// `PlanePointGroup` and `LinePointGroup`, of the groups with translations `PlaneGroup`,
// `FriezeGroup` and `LineGroup`; classes whose instances are module-level singletons made
// from the symbols of the crate (`crates/members.txt`, written into `members.ts` by
// `scripts/members.mjs`, in the order of `ALL`), so that `===` holds for equal keys. A key holds its
// symbol, as the crate writes it, and its ordinal, its position in `ALL`, which it passes to the
// native module with each question, and a key of a result is the singleton of the ordinal the crate
// gives (decision 23); every answer is the crate's.

import * as native from '../pkg/symcrys_wasm.js';
import { options } from './arguments.js';
import type {
  AxialSystem,
  LatticeSystem,
  PlaneBravaisLattice,
  PlaneLatticeSystem,
  UniqueAxis,
} from './cells.js';
import { call } from './errors.js';
import { Flat } from './flat.js';
import * as members from './members.js';
import type { Rational } from './rational.js';
import type { MagneticTensorProperty } from './tensors.js';
import type { Setting } from './setting.js';
import { settingOf } from './setting.js';
import type {
  CrystalSystem,
  PlaneCrystalSystem,
  TensorProperty,
} from './vocabulary.js';
import { GIVEN, describe, instance } from './values.js';

/**
 * The symbol of a crystal class, such as `'4/mmm'`: what {@link CrystalClass.symbol} gives.
 *
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 * import type { CrystalClassSymbol } from 'symcrys';
 *
 * const symbol: CrystalClassSymbol = CrystalClass.of('4/m 2/m 2/m').toString();
 * symbol; // => '4/mmm'
 * ```
 */
export type CrystalClassSymbol =
  | '1' | '-1' | '2' | 'm' | '2/m' | '222' | 'mm2' | 'mmm' | '4' | '-4' | '4/m' | '422' | '4mm'
  | '-42m' | '4/mmm' | '3' | '-3' | '32' | '3m' | '-3m' | '6' | '-6' | '6/m' | '622' | '6mm'
  | '-6m2' | '6/mmm' | '23' | 'm-3' | '432' | '-43m' | 'm-3m';

/**
 * The symbol of a plane point group, such as `'2mm'`: what {@link PlanePointGroup.symbol} gives.
 *
 * @example
 * ```ts
 * import { PlanePointGroup } from 'symcrys';
 * import type { PlanePointGroupSymbol } from 'symcrys';
 *
 * const symbol: PlanePointGroupSymbol = PlanePointGroup.of('3m1').toString();
 * symbol; // => '3m'
 * ```
 */
export type PlanePointGroupSymbol =
  | '1' | '2' | 'm' | '2mm' | '4' | '4mm' | '3' | '3m' | '6' | '6mm';

/**
 * The symbol of a point group of the line, `'1'` or `'m'`.
 *
 * @example
 * ```ts
 * import { LinePointGroup } from 'symcrys';
 * import type { LinePointGroupSymbol } from 'symcrys';
 *
 * const symbol: LinePointGroupSymbol = LinePointGroup.of('m').toString();
 * symbol; // => 'm'
 * ```
 */
export type LinePointGroupSymbol = '1' | 'm';

/**
 * The symbol of a plane group, such as `'p2mg'`: what {@link PlaneGroup.symbol} gives.
 *
 * @example
 * ```ts
 * import { PlaneGroup } from 'symcrys';
 * import type { PlaneGroupSymbol } from 'symcrys';
 *
 * const symbol: PlaneGroupSymbol = PlaneGroup.of('p 2 m g').toString();
 * symbol; // => 'p2mg'
 * ```
 */
export type PlaneGroupSymbol =
  | 'p1' | 'p2' | 'pm' | 'pg' | 'cm' | 'p2mm' | 'p2mg' | 'p2gg' | 'c2mm' | 'p4' | 'p4mm' | 'p4gm'
  | 'p3' | 'p3m1' | 'p31m' | 'p6' | 'p6mm';

/**
 * The symbol of a frieze group, such as `'p2mg'`: what {@link FriezeGroup.symbol} gives.
 *
 * @example
 * ```ts
 * import { FriezeGroup } from 'symcrys';
 * import type { FriezeGroupSymbol } from 'symcrys';
 *
 * const symbol: FriezeGroupSymbol = FriezeGroup.of('p 1 1 m').toString();
 * symbol; // => 'p11m'
 * ```
 */
export type FriezeGroupSymbol = 'p1' | 'p211' | 'p1m1' | 'p11m' | 'p11g' | 'p2mm' | 'p2mg';

/**
 * The symbol of a line group, `'p1'` or `'pm'`.
 *
 * @example
 * ```ts
 * import { LineGroup } from 'symcrys';
 * import type { LineGroupSymbol } from 'symcrys';
 *
 * const symbol: LineGroupSymbol = LineGroup.of('pm').toString();
 * symbol; // => 'pm'
 * ```
 */
export type LineGroupSymbol = 'p1' | 'pm';

/** The families of the keys, by the names of their classes, as the native module reads them
 * ({@link FAMILIES}). */
export type Family = keyof typeof FAMILIES;

// `crates/MAPPING.md`, rule X.
/** The argument `name` of `operation` that is to be a key of the class `type`: a `TypeError` for a
 * value that is no instance of the class, and for an instance that is none of its singletons,
 * which a caller makes only by forging one (`Object.create(CrystalClass.prototype)`), a value of
 * the wrong type as well. */
export function keyArgument<K>(
  value: unknown,
  type: Function & { readonly prototype: K },
  name: string,
  operation: string,
): K {
  const key = instance(value, type, name, operation);
  if (!POSITIONS.has(key as CatalogueKey)) {
    throw new TypeError(
      `${operation}: ${name} must be a key of ${type.name}, one of its singletons, not another ` +
        `instance of ${type.name}`,
    );
  }
  return key;
}

/**
 * One of the 32 crystal classes, the crystallographic point groups of space.
 *
 * It names the class, not its orientation: `-6m2` and `-62m` are one class. Operations, positions,
 * crystal forms and tensors are asked of one of its settings ({@link CrystalClass.standardSetting},
 * {@link CrystalClass.settings}). Made by {@link CrystalClass.of} from its symbol; there is one
 * object for each class, so that `===` compares.
 *
 * Guide: {@link https://manganite.github.io/symcrys/families.html#keys | Keys}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#groups-and-symbols | Groups and symbols}.
 *
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * const m3m = CrystalClass.of('m-3m');
 * m3m === CrystalClass.of('4/m -3 2/m'); // => true
 * m3m.order(); // => 48
 * String(m3m); // => 'm-3m'
 * ```
 */
export class CrystalClass {
  readonly #symbol: CrystalClassSymbol;
  /** The ordinal, the position in {@link CrystalClass.ALL}, by which the native module reads the key. */
  readonly #position: number;

  private constructor(token: typeof GIVEN, symbol: CrystalClassSymbol, position: number) {
    if (token !== GIVEN) {
      throw new TypeError('CrystalClass: the keys are the singletons of CrystalClass.of(symbol)');
    }
    this.#symbol = symbol;
    this.#position = position;
    Object.freeze(this);
  }

  /**
   * The 32 crystal classes, from triclinic to cubic.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.ALL.length; // => 32
   * CrystalClass.ALL.slice(0, 5).map(String); // => ['1', '-1', '2', 'm', '2/m']
   * ```
   */
  static readonly ALL: readonly CrystalClass[] = Object.freeze(
    members.CrystalClassValues.map((symbol, position) => new CrystalClass(GIVEN, symbol, position)),
  );

  /**
   * The crystal class of a symbol: its Hermann–Mauguin symbol, short or full and in any setting
   * (`-62m` is `-6m2`), a spelling such as `m3m` for `m-3m`, or its Schoenflies symbol, such as
   * `D4h`; `S6` and `C3i` are both `-3`.
   *
   * An overbar is read also over its digit (`3̅`) or in LaTeX, white space anywhere; letters in
   * their own case. `6̅` alone is refused, since in Shubnikov's notation it is the class `-3`:
   * write `-6` or `-3`. A symbol with a prime or `1'` is one of a {@link MagneticPointGroup}.
   *
   * @throws TypeError where `symbol` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that names no crystal class.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-6 2 m').toString(); // => '-6m2'
   * CrystalClass.of('D4h').toString(); // => '4/mmm'
   * ```
   */
  static of(symbol: string): CrystalClass {
    return crystalClassOf(call(() => native.key_of('CrystalClass', symbol)));
  }

  /**
   * Compares two classes in the order of {@link CrystalClass.ALL}: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `CrystalClass`.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.compare(CrystalClass.of('m-3m'), CrystalClass.of('1')); // => 1
   * ```
   */
  static compare(a: CrystalClass, b: CrystalClass): -1 | 0 | 1 {
    const x = keyArgument(a, CrystalClass, 'a', 'CrystalClass.compare');
    const y = keyArgument(b, CrystalClass, 'b', 'CrystalClass.compare');
    return call(() => native.key_compare('CrystalClass', x.#position, y.#position));
  }

  /**
   * Reads the JSON form, the symbol, as {@link CrystalClass.of} reads it.
   *
   * @throws TypeError where `json` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text that names no crystal class.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.fromJSON(JSON.parse('"-42m"')) === CrystalClass.of('-42m'); // => true
   * ```
   */
  static fromJSON(json: unknown): CrystalClass {
    return crystalClassOf(call(() => native.key_from_json('CrystalClass', json)));
  }

  /**
   * The JSON form, the symbol, which {@link CrystalClass.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * JSON.stringify([CrystalClass.of('mmm')]); // => '["mmm"]'
   * ```
   */
  toJSON(): CrystalClassSymbol {
    return this.#symbol;
  }

  /**
   * The symbol, as {@link CrystalClass.symbol} gives it.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('2/m 2/m 2/m').toString(); // => 'mmm'
   * ```
   */
  toString(): CrystalClassSymbol {
    return this.#symbol;
  }

  /**
   * The short Hermann–Mauguin symbol, without a `1` that only fixes the orientation: `-3m`, not
   * `-3m1`.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3 2/m 1').symbol(); // => '-3m'
   * ```
   */
  symbol(): CrystalClassSymbol {
    return this.#symbol;
  }

  /**
   * Whether the two are the same class, as `===` tells.
   *
   * @throws TypeError where `other` is no `CrystalClass`.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('mm2').equals(CrystalClass.of('2mm')); // => true
   * ```
   */
  equals(other: CrystalClass): boolean {
    return keyArgument(other, CrystalClass, 'other', 'CrystalClass.equals') === this;
  }

  /**
   * The position of the class in {@link CrystalClass.ALL}, counted from 0.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-1').ordinal(); // => 1
   * ```
   */
  ordinal(): number {
    return call(() => native.key_ordinal('CrystalClass', this.#position));
  }

  /**
   * The Schoenflies symbol, such as `D2d`, its subscripts written on the line; the same in every
   * setting. That of `-3` is `C3i`, which is also written `S6`.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-42m').schoenfliesSymbol(); // => 'D2d'
   * ```
   */
  schoenfliesSymbol(): string {
    return call(() => native.space_schoenflies_symbol('CrystalClass', this.#position));
  }

  /**
   * The Shubnikov symbol, such as `m·2:m` for `mmm`; the same in every setting.
   *
   * An overbar marks a rotoreflection, not a rotoinversion as in a Hermann–Mauguin symbol: `6̅` is
   * the class `-3`. It is the combining character U+0305 after its digit.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('mmm').shubnikovSymbol(); // => 'm·2:m'
   * ```
   */
  shubnikovSymbol(): string {
    return call(() => native.space_shubnikov_symbol('CrystalClass', this.#position));
  }

  /**
   * Whether a crystal of the class can have the property, such as piezoelectricity: whether its
   * symmetry leaves a component of the tensor of the property different from zero. It is the same
   * in every setting.
   *
   * @throws TypeError where `property` is no `TensorProperty`.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4mm').allowsProperty('Pyroelectric'); // => true
   * CrystalClass.of('432').allowsProperty('Piezoelectric'); // => false
   * ```
   */
  allowsProperty(property: TensorProperty): boolean {
    return call(() => native.space_allows_property('CrystalClass', this.#position, property));
  }

  /**
   * The tensor properties that a crystal of the class can have, in the order of
   * {@link TensorProperty.ALL}.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('6mm').allowedProperties(); // => ['Pyroelectric', 'Piezoelectric']
   * ```
   */
  allowedProperties(): readonly TensorProperty[] {
    return Object.freeze(
      call(() => native.space_allowed_properties('CrystalClass', this.#position)) as readonly TensorProperty[],
    );
  }

  /**
   * The settings of the class, the standard setting first, in the order of their numbers.
   *
   * A monoclinic class has one for each unique axis, b, c and a; `mm2` one for each direction of
   * the twofold axis, c, a and b; `-42m` and `-6m2` a second orientation, `-4m2` and `-62m`. A
   * trigonal class has one on rhombohedral axes, the last, after those on hexagonal axes: two for
   * `32`, `3m` and `-3m` (`321`, `312`), one for `3` and `-3`. Every other class has one.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('32').settings().map(String); // => ['3 2 1', '3 1 2', '3 2, rhombohedral axes']
   * ```
   */
  settings(): readonly Setting<CrystalClass>[] {
    return Flat.read(call(() => native.key_settings('CrystalClass', this.#position)), (r) =>
      r.list((t) => settingOf(this, t.number())),
    );
  }

  /**
   * The standard setting, setting 1: with unique axis b for a monoclinic class, on hexagonal axes
   * for a trigonal one.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('2/m').standardSetting().fullSymbol(); // => '1 2/m 1'
   * ```
   */
  standardSetting(): Setting<CrystalClass> {
    return settingOf(this, call(() => native.key_standard_setting('CrystalClass', this.#position)));
  }

  /**
   * The setting with a given number; the standard setting has number 1.
   *
   * @throws TypeError where `number` is no integer; a {@link SymcrysError} of the kind
   * `UnknownSetting` for a number that no setting of the group has, but a `RangeError` for a
   * negative one or one above 2³² − 1, and the kind `Overflow` for one beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').setting(3).toString(); // => '-3 2/m'
   * ```
   */
  setting(number: number): Setting<CrystalClass> {
    return settingOf(
      this,
      call(() => native.key_setting('CrystalClass', this.#position, number)),
    );
  }

  /**
   * The setting that meets the given criteria, each optional: a symbol, the axes of a trigonal or
   * hexagonal class, the unique axis of a monoclinic one.
   *
   * Where several settings meet them, it is the standard setting, as it is without criteria. The
   * symbol is that of the class or of one of its settings, short or full, without the axes that the
   * text of a setting may add (`3 2, rhombohedral axes`): give those as `axes`. The whole text is
   * read by {@link Setting.parse}.
   *
   * @throws TypeError where the query is no object of the options `symbol`, `axes` and `uniqueAxis`
   * or an option is of another type; a {@link SymcrysError} of the kind `InvalidInput` for a
   * criterion that does not apply to the class, such as axes of a cubic one, or that none of its
   * settings meets, `Parse` for a symbol of none of its settings, or of none that meets the other
   * criteria.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * const m = CrystalClass.of('m');
   * m.settingWith({ uniqueAxis: 'C' }).fullSymbol(); // => '1 1 m'
   * CrystalClass.of('-3m').settingWith({ axes: 'Rhombohedral' }).axes(); // => 'Rhombohedral'
   * ```
   */
  settingWith(query?: {
    readonly symbol?: string | undefined;
    readonly axes?: AxialSystem | undefined;
    readonly uniqueAxis?: UniqueAxis | undefined;
  }): Setting<CrystalClass> {
    const { symbol, axes, uniqueAxis } = options(query, 'CrystalClass.settingWith', [
      'symbol',
      'axes',
      'uniqueAxis',
    ]);
    return settingOf(
      this,
      call(() => native.key_setting_with_axes('CrystalClass', this.#position, symbol, axes, uniqueAxis)),
    );
  }

  /**
   * The number of operations of the class.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-43m').order(); // => 24
   * ```
   */
  order(): number {
    return call(() => native.key_order('CrystalClass', this.#position));
  }

  /**
   * The crystal system: cubic with more than one threefold axis, hexagonal with a sixfold one,
   * trigonal with one threefold axis, tetragonal with a fourfold one, orthorhombic with three
   * twofold axes, monoclinic with one, triclinic otherwise.
   *
   * An axis of rotoinversion counts as one of rotation, and the normal of a mirror plane as a
   * twofold axis.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').crystalSystem(); // => 'Trigonal'
   * ```
   */
  crystalSystem(): CrystalSystem {
    return call(() => native.space_crystal_system('CrystalClass', this.#position)) as CrystalSystem;
  }

  /**
   * The lattice systems on whose lattices the class acts, the same in every setting: the hexagonal
   * and the rhombohedral one for a trigonal class, that of its crystal system for every other.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('3').latticeSystems(); // => ['Hexagonal', 'Rhombohedral']
   * ```
   */
  latticeSystems(): readonly LatticeSystem[] {
    return Object.freeze(
      call(() => native.space_lattice_systems('CrystalClass', this.#position)) as readonly LatticeSystem[],
    );
  }

  /**
   * Whether the class contains the inversion.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3').isCentrosymmetric(); // => true
   * ```
   */
  isCentrosymmetric(): boolean {
    return call(() => native.key_is_centrosymmetric('CrystalClass', this.#position));
  }

  /**
   * Whether the class is polar: whether there is a direction that every operation leaves unchanged,
   * along which a crystal can have a spontaneous electric polarization.
   *
   * The 10 polar classes are `1`, `2`, `m`, `mm2`, `4`, `4mm`, `3`, `3m`, `6` and `6mm`.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('mm2').isPolar(); // => true
   * CrystalClass.of('-4').isPolar(); // => false
   * ```
   */
  isPolar(): boolean {
    return call(() => native.key_is_polar('CrystalClass', this.#position));
  }

  /**
   * Whether the class contains rotations only, so that its crystals can occur in a right- and a
   * left-handed form.
   *
   * The 11 enantiomorphic classes are `1`, `2`, `222`, `4`, `422`, `3`, `32`, `6`, `622`, `23` and
   * `432`.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('432').isEnantiomorphic(); // => true
   * ```
   */
  isEnantiomorphic(): boolean {
    return call(() => native.key_is_enantiomorphic('CrystalClass', this.#position));
  }

  /**
   * The Laue class, the class with the inversion added: `m-3m` for `-43m`.
   *
   * There are 11: `-1`, `2/m`, `mmm`, `4/m`, `4/mmm`, `-3`, `-3m`, `6/m`, `6/mmm`, `m-3` and
   * `m-3m`.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-6m2').laueClass().toString(); // => '6/mmm'
   * ```
   */
  laueClass(): CrystalClass {
    return crystalClassOf(call(() => native.key_laue_class('CrystalClass', this.#position)));
  }
}

/**
 * The symbol of a magnetic point group, such as `'32'` (white), `"321'"` (grey) or `"4'/mmm'"`
 * (black-and-white): what {@link MagneticPointGroup.symbol} gives.
 *
 * @example
 * ```ts
 * import { MagneticPointGroup } from 'symcrys';
 * import type { MagneticPointGroupSymbol } from 'symcrys';
 *
 * const symbol: MagneticPointGroupSymbol = MagneticPointGroup.of("4'/m 2/m 2'/m'").toString();
 * symbol; // => "4'/mmm'"
 * ```
 */
export type MagneticPointGroupSymbol =
  | '1' | '-1' | '2' | 'm' | '2/m' | '222' | 'mm2' | 'mmm' | '4' | '-4' | '4/m' | '422' | '4mm'
  | '-42m' | '4/mmm' | '3' | '-3' | '32' | '3m' | '-3m' | '6' | '-6' | '6/m' | '622' | '6mm'
  | '-6m2' | '6/mmm' | '23' | 'm-3' | '432' | '-43m' | 'm-3m' | '11\'' | '-11\'' | '21\'' | 'm1\''
  | '2/m1\'' | '2221\'' | 'mm21\'' | 'mmm1\'' | '41\'' | '-41\'' | '4/m1\'' | '4221\'' | '4mm1\''
  | '-42m1\'' | '4/mmm1\'' | '31\'' | '-31\'' | '321\'' | '3m1\'' | '-3m1\'' | '61\'' | '-61\''
  | '6/m1\'' | '6221\'' | '6mm1\'' | '-6m21\'' | '6/mmm1\'' | '231\'' | 'm-31\'' | '4321\''
  | '-43m1\'' | 'm-3m1\'' | '-1\'' | '2\'' | 'm\'' | '2\'/m\'' | '2/m\'' | '2\'/m' | '2\'2\'2'
  | 'm\'m\'2' | '2\'m\'m' | 'mm\'m\'' | 'm\'m\'m\'' | 'mmm\'' | '4\'' | '-4\'' | '4\'/m' | '4/m\''
  | '4\'/m\'' | '4\'22\'' | '42\'2\'' | '4\'mm\'' | '4m\'m\'' | '-4\'2m\'' | '-4\'m2\''
  | '-42\'m\'' | '4\'/mmm\'' | '4/mm\'m\'' | '4/m\'m\'m\'' | '4/m\'mm' | '4\'/m\'m\'m' | '-3\''
  | '32\'' | '3m\'' | '-3m\'' | '-3\'m\'' | '-3\'m' | '6\'' | '-6\'' | '6\'/m\'' | '6/m\''
  | '6\'/m' | '6\'22\'' | '62\'2\'' | '6\'mm\'' | '6m\'m\'' | '-6\'2m\'' | '-6\'m2\'' | '-6m\'2\''
  | '6\'/m\'mm\'' | '6/mm\'m\'' | '6/m\'m\'m\'' | '6/m\'mm' | '6\'/mmm\'' | 'm\'-3\'' | '4\'32\''
  | '-4\'3m\'' | 'm-3m\'' | 'm\'-3\'m\'' | 'm\'-3\'m';

/**
 * One of the 122 magnetic point groups: a white, a grey or a black-and-white group.
 *
 * A white group is a crystal class, none of its operations combined with time reversal; a grey
 * group holds every operation of a class with and without time reversal, the symmetry of a crystal
 * without magnetic order; in a black-and-white group, half of the operations of a class are
 * combined with time reversal. Thus `32` is the white group, and a crystal of the class `32`
 * without magnetic order has the grey group `321'`. Made by {@link MagneticPointGroup.of} from its
 * symbol; there is one object for each group, so that `===` compares.
 *
 * Guide: {@link https://manganite.github.io/symcrys/magnetic-point-groups.html#the-magnetic-groups-of-a-crystal-class | The magnetic groups of a crystal class}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#groups-and-symbols | Groups and symbols}.
 *
 * @example
 * ```ts
 * import { MagneticPointGroup } from 'symcrys';
 *
 * // 4'/mmm' = 4'/m 2/m 2'/m', D4h(D2h).
 * const group = MagneticPointGroup.of("4'/m 2/m 2'/m'");
 * [group.kind, group.order(), group.schoenfliesSymbol()]; // => ['BlackWhite', 16, 'D4h(D2h)']
 * ```
 */
export class MagneticPointGroup {
  readonly #symbol: MagneticPointGroupSymbol;
  /** The ordinal, the position in {@link MagneticPointGroup.ALL}, by which the native module reads
   * the key. */
  readonly #position: number;

  private constructor(token: typeof GIVEN, symbol: MagneticPointGroupSymbol, position: number) {
    if (token !== GIVEN) {
      throw new TypeError('MagneticPointGroup: the keys are the singletons of MagneticPointGroup.of(symbol)');
    }
    this.#symbol = symbol;
    this.#position = position;
    Object.freeze(this);
  }

  /**
   * The 122 magnetic point groups: the 32 white, the 32 grey and the 58 black-and-white groups,
   * each from triclinic to cubic.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.ALL.length; // => 122
   * MagneticPointGroup.ALL.filter((g) => g.kind === 'BlackWhite').length; // => 58
   * ```
   */
  static readonly ALL: readonly MagneticPointGroup[] = Object.freeze(
    members.MagneticPointGroupValues.map((symbol, position) => new MagneticPointGroup(GIVEN, symbol, position)),
  );

  /**
   * The magnetic point group of a symbol: its Hermann–Mauguin symbol, short or full and in any
   * setting, its Schoenflies symbol, such as `D4h(D2h)` or `D4R`, or a spelling such as `m'3m`,
   * `21'/m` or `1'`.
   *
   * A symbol without a prime or `1'` is that of the white group. A prime is read also as `’` or
   * `′`, an overbar also over its digit or in LaTeX, white space anywhere; letters in their own
   * case. `6̅` alone is refused, since in Shubnikov's notation it is the class `-3`: write `-6` or
   * `-3`.
   *
   * @throws TypeError where `symbol` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that names no magnetic point group.
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("4'/m 2/m 2'/m'").toString(); // => "4'/mmm'"
   * MagneticPointGroup.of('32').kind; // => 'White'
   * ```
   */
  static of(symbol: string): MagneticPointGroup {
    return magneticPointGroupOf(call(() => native.key_of('MagneticPointGroup', symbol)));
  }

  /**
   * The white group of a crystal class: its operations, none combined with time reversal.
   *
   * @throws TypeError where `crystalClass` is no `CrystalClass`.
   * @example
   * ```ts
   * import { CrystalClass, MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.white(CrystalClass.of('422')) === MagneticPointGroup.of('422'); // => true
   * ```
   */
  static white(crystalClass: CrystalClass): MagneticPointGroup {
    const c = keyArgument(crystalClass, CrystalClass, 'the crystal class', 'MagneticPointGroup.white');
    return magneticPointGroupOf(call(() => native.magnetic_point_group_of_class(positionOf(c), false)));
  }

  /**
   * The grey group of a crystal class: every operation of the class with and without time reversal,
   * the symmetry of a crystal without magnetic order.
   *
   * @throws TypeError where `crystalClass` is no `CrystalClass`.
   * @example
   * ```ts
   * import { CrystalClass, MagneticPointGroup } from 'symcrys';
   *
   * const grey = MagneticPointGroup.grey(CrystalClass.of('422'));
   * [grey.toString(), grey.schoenfliesSymbol()]; // => ["4221'", 'D4R']
   * ```
   */
  static grey(crystalClass: CrystalClass): MagneticPointGroup {
    const c = keyArgument(crystalClass, CrystalClass, 'the crystal class', 'MagneticPointGroup.grey');
    return magneticPointGroupOf(call(() => native.magnetic_point_group_of_class(positionOf(c), true)));
  }

  /**
   * The magnetic point group of a black-and-white point group.
   *
   * @throws TypeError where `group` is no `BlackWhitePointGroup`.
   * @example
   * ```ts
   * import { BlackWhitePointGroup, MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.blackWhite(BlackWhitePointGroup.of("4'22'")).kind; // => 'BlackWhite'
   * ```
   */
  static blackWhite(group: BlackWhitePointGroup): MagneticPointGroup {
    const g = keyArgument(group, BlackWhitePointGroup, 'the black-and-white group', 'MagneticPointGroup.blackWhite');
    return magneticPointGroupOf(call(() => native.magnetic_point_group_black_white(positionOf(g))));
  }

  /**
   * Compares two groups in the order of {@link MagneticPointGroup.ALL}: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `MagneticPointGroup`.
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.compare(MagneticPointGroup.of("21'"), MagneticPointGroup.of('m-3m')); // => 1
   * ```
   */
  static compare(a: MagneticPointGroup, b: MagneticPointGroup): -1 | 0 | 1 {
    const x = keyArgument(a, MagneticPointGroup, 'a', 'MagneticPointGroup.compare');
    const y = keyArgument(b, MagneticPointGroup, 'b', 'MagneticPointGroup.compare');
    return call(() => native.key_compare('MagneticPointGroup', x.#position, y.#position));
  }

  /**
   * Reads the JSON form, the symbol, as {@link MagneticPointGroup.of} reads it.
   *
   * @throws TypeError where `json` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text that names no magnetic point group.
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.fromJSON(JSON.parse('"m\'m\'m"')) === MagneticPointGroup.of("m'm'm"); // => true
   * ```
   */
  static fromJSON(json: unknown): MagneticPointGroup {
    return magneticPointGroupOf(call(() => native.key_from_json('MagneticPointGroup', json)));
  }

  /**
   * Whether the group is white, grey or black-and-white (types I, II and III).
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * ['4', "41'", "4'"].map((s) => MagneticPointGroup.of(s).kind); // => ['White', 'Grey', 'BlackWhite']
   * ```
   */
  get kind(): 'White' | 'Grey' | 'BlackWhite' {
    return call(() => native.magnetic_point_group_kind(this.#position)) as 'White' | 'Grey' | 'BlackWhite';
  }

  /**
   * The JSON form, the symbol, which {@link MagneticPointGroup.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // The setting m'm'm of the group mm'm'.
   * JSON.stringify([MagneticPointGroup.of("m'm'm")]); // => '["mm\'m\'"]'
   * ```
   */
  toJSON(): MagneticPointGroupSymbol {
    return this.#symbol;
  }

  /**
   * The symbol, as {@link MagneticPointGroup.symbol} gives it.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // The full symbol of the setting m'm'm of the group mm'm'.
   * MagneticPointGroup.of("2'/m' 2'/m' 2/m").toString(); // => "mm'm'"
   * ```
   */
  toString(): MagneticPointGroupSymbol {
    return this.#symbol;
  }

  /**
   * The symbol: of a white group that of its crystal class (`32`), of a grey group the same
   * followed by `1'` (`321'`), of a black-and-white group the short Hermann–Mauguin symbol with its
   * primes (`4'/mmm'`).
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("3 2 1 1'").symbol(); // => "321'"
   * ```
   */
  symbol(): MagneticPointGroupSymbol {
    return this.#symbol;
  }

  /**
   * Whether the two are the same group, as `===` tells.
   *
   * @throws TypeError where `other` is no `MagneticPointGroup`.
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("m'm2'").equals(MagneticPointGroup.of("2'mm'")); // => true
   * ```
   */
  equals(other: MagneticPointGroup): boolean {
    return keyArgument(other, MagneticPointGroup, 'other', 'MagneticPointGroup.equals') === this;
  }

  /**
   * The position of the group in {@link MagneticPointGroup.ALL}, counted from 0.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("11'").ordinal(); // => 32
   * ```
   */
  ordinal(): number {
    return call(() => native.key_ordinal('MagneticPointGroup', this.#position));
  }

  /**
   * The crystal class: the group with time reversal dropped from its operations, `4/mmm` for
   * `4'/mmm'`.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("4'/mmm'").crystalClass().toString(); // => '4/mmm'
   * ```
   */
  crystalClass(): CrystalClass {
    return crystalClassOf(call(() => native.key_crystal_class('MagneticPointGroup', this.#position)));
  }

  /**
   * The key of a black-and-white group as a {@link BlackWhitePointGroup}; `undefined` for a white
   * or a grey group.
   *
   * @example
   * ```ts
   * import { BlackWhitePointGroup, MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("4'/mmm'").blackWhitePointGroup() === BlackWhitePointGroup.of("4'/mmm'"); // => true
   * MagneticPointGroup.of("4/mmm1'").blackWhitePointGroup(); // => undefined
   * MagneticPointGroup.of('4/mmm').blackWhitePointGroup(); // => undefined
   * ```
   */
  blackWhitePointGroup(): BlackWhitePointGroup | undefined {
    return Flat.read(call(() => native.magnetic_point_group_black_white_point_group(this.#position)), (r) =>
      r.option((t) => blackWhitePointGroupOf(t.number())),
    );
  }

  /**
   * The Schoenflies symbol, its subscripts written on the line; the same in every setting.
   *
   * A white group has that of its crystal class (`S6` for `-3`), a grey group the same with `R`
   * added (`D4R`), a black-and-white group that of its crystal class and, in brackets, that of the
   * class of its operations without time reversal (`D4h(D2h)`).
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("42'2'").schoenfliesSymbol(); // => 'D4(C4)'
   * ```
   */
  schoenfliesSymbol(): string {
    return call(() => native.space_schoenflies_symbol('MagneticPointGroup', this.#position));
  }

  /**
   * The Shubnikov symbol, such as `m·4̲:m` for `4'/mmm'`; the same in every setting.
   *
   * An underlined element is combined with time reversal; a grey group is its crystal class
   * followed by `·1̲`. An overbar marks a rotoreflection, not a rotoinversion as in a
   * Hermann–Mauguin symbol: `6̅` is the class `-3`. Underline and overbar are the combining
   * characters U+0332 and U+0305 after their character.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // 4'22', 4̲:2.
   * MagneticPointGroup.of("4'22'").shubnikovSymbol(); // => '4\u0332:2'
   * ```
   */
  shubnikovSymbol(): string {
    return call(() => native.space_shubnikov_symbol('MagneticPointGroup', this.#position));
  }

  /**
   * Whether a crystal of the group can have the property, time-even or time-odd, such as
   * ferromagnetism: whether its symmetry leaves a component of the tensor of the property different
   * from zero. It is the same in every setting.
   *
   * @throws TypeError where `property` is no `MagneticTensorProperty`.
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // 4/mm'm' admits ferromagnetism along the fourfold axis.
   * MagneticPointGroup.of("4/mm'm'").allowsProperty('Ferromagnetic'); // => true
   * MagneticPointGroup.of("41'").allowsProperty('Ferromagnetic'); // => false
   * ```
   */
  allowsProperty(property: MagneticTensorProperty): boolean {
    return call(() => native.space_allows_property('MagneticPointGroup', this.#position, property));
  }

  /**
   * The tensor properties that a crystal of the group can have, in the order of
   * {@link MagneticTensorProperty.ALL}.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // m'-3'm' admits the magnetoelectric effect.
   * MagneticPointGroup.of("m'-3'm'").allowedProperties(); // => ['Magnetoelectric']
   * ```
   */
  allowedProperties(): readonly MagneticTensorProperty[] {
    return Object.freeze(
      call(() => native.space_allowed_properties('MagneticPointGroup', this.#position)) as readonly MagneticTensorProperty[],
    );
  }

  /**
   * The settings of the group, the standard setting first, in the order of their numbers.
   *
   * A white or a grey group has those of its crystal class. A black-and-white group has, if
   * monoclinic, one for each unique axis, b, c and a; if orthorhombic, one for each different
   * orientation to the axes a, b, c (six for `2'm'm`, one for `m'm'm'`, three for the others); if
   * tetragonal, a second one in the axes a′ = a − b, b′ = a + b, and if trigonal or hexagonal in
   * a′ = a − b, b′ = a + 2b, where it differs from the first; if trigonal, a last one on
   * rhombohedral axes; if triclinic or cubic, one.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // The six orientations of 2'm'm, the twofold axis along each basis vector.
   * MagneticPointGroup.of("m'm2'").settings().map(String); // => ["2' m' m", "m' 2' m", "m 2' m'", "m m' 2'", "m' m 2'", "2' m m'"]
   * ```
   */
  settings(): readonly Setting<MagneticPointGroup>[] {
    return Flat.read(call(() => native.key_settings('MagneticPointGroup', this.#position)), (r) =>
      r.list((t) => settingOf(this, t.number())),
    );
  }

  /**
   * The standard setting, setting 1: with unique axis b for a monoclinic group, on hexagonal axes
   * for a trigonal one.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // 4'/m 2/m 2'/m'.
   * MagneticPointGroup.of("4'/mmm'").standardSetting().fullSymbol(); // => "4'/m 2/m 2'/m'"
   * ```
   */
  standardSetting(): Setting<MagneticPointGroup> {
    return settingOf(this, call(() => native.key_standard_setting('MagneticPointGroup', this.#position)));
  }

  /**
   * The setting with a given number; the standard setting has number 1.
   *
   * @throws TypeError where `number` is no integer; a {@link SymcrysError} of the kind
   * `UnknownSetting` for a number that no setting of the group has, but a `RangeError` for a
   * negative one or one above 2³² − 1, and the kind `Overflow` for one beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("m'm2'").setting(2).symbol(); // => "m'2'm"
   * ```
   */
  setting(number: number): Setting<MagneticPointGroup> {
    return settingOf(this, call(() => native.key_setting('MagneticPointGroup', this.#position, number)));
  }

  /**
   * The setting that meets the given criteria, each optional: a symbol, the axes of a trigonal or
   * hexagonal group, the unique axis of a monoclinic one.
   *
   * Where several settings meet them, it is the standard setting, as it is without criteria. The
   * symbol is that of the group or of one of its settings, short or full, without the axes that the
   * text of a setting may add (`3 2, rhombohedral axes`): give those as `axes`. The whole text is
   * read by {@link Setting.parse}.
   *
   * @throws TypeError where the query is no object of the options `symbol`, `axes` and `uniqueAxis`
   * or an option is of another type; a {@link SymcrysError} of the kind `InvalidInput` for a
   * criterion that does not apply to the group, such as axes of a cubic one, or that none of its
   * settings meets, `Parse` for a symbol of none of its settings, or of none that meets the other
   * criteria.
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("2'/m").settingWith({ uniqueAxis: 'C' }).fullSymbol(); // => "1 1 2'/m"
   * MagneticPointGroup.of("-3'm").settingWith({ axes: 'Rhombohedral' }).axes(); // => 'Rhombohedral'
   * ```
   */
  settingWith(query?: {
    readonly symbol?: string | undefined;
    readonly axes?: AxialSystem | undefined;
    readonly uniqueAxis?: UniqueAxis | undefined;
  }): Setting<MagneticPointGroup> {
    const { symbol, axes, uniqueAxis } = options(query, 'MagneticPointGroup.settingWith', [
      'symbol',
      'axes',
      'uniqueAxis',
    ]);
    return settingOf(
      this,
      call(() =>
        native.key_setting_with_axes('MagneticPointGroup', this.#position, symbol, axes, uniqueAxis),
      ),
    );
  }

  /**
   * The number of operations of the group, with and without time reversal.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * [MagneticPointGroup.of('4/mmm').order(), MagneticPointGroup.of("4/mmm1'").order()]; // => [16, 32]
   * ```
   */
  order(): number {
    return call(() => native.key_order('MagneticPointGroup', this.#position));
  }

  /**
   * The crystal system, that of its crystal class.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("-3'm").crystalSystem(); // => 'Trigonal'
   * ```
   */
  crystalSystem(): CrystalSystem {
    return call(() => native.space_crystal_system('MagneticPointGroup', this.#position)) as CrystalSystem;
  }

  /**
   * The lattice systems on whose lattices the group acts, those of its crystal class.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("3m'").latticeSystems(); // => ['Hexagonal', 'Rhombohedral']
   * ```
   */
  latticeSystems(): readonly LatticeSystem[] {
    return Object.freeze(
      call(() => native.space_lattice_systems('MagneticPointGroup', this.#position)) as readonly LatticeSystem[],
    );
  }

  /**
   * Whether the group contains the inversion without time reversal: `m'm'm'`, which holds it only
   * combined with time reversal, is not centrosymmetric.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * [MagneticPointGroup.of("m'm'm").isCentrosymmetric(), MagneticPointGroup.of("m'm'm'").isCentrosymmetric()]; // => [true, false]
   * ```
   */
  isCentrosymmetric(): boolean {
    return call(() => native.key_is_centrosymmetric('MagneticPointGroup', this.#position));
  }

  /**
   * Whether the crystal class of the group is polar; time reversal changes no electric
   * polarization.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("m'm2'").isPolar(); // => true
   * ```
   */
  isPolar(): boolean {
    return call(() => native.key_is_polar('MagneticPointGroup', this.#position));
  }

  /**
   * Whether the crystal class of the group contains rotations only; time reversal changes no
   * handedness.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("4'22'").isEnantiomorphic(); // => true
   * ```
   */
  isEnantiomorphic(): boolean {
    return call(() => native.key_is_enantiomorphic('MagneticPointGroup', this.#position));
  }

  /**
   * The Laue class of its crystal class, the class with the inversion added.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("-4'2m'").laueClass().toString(); // => '4/mmm'
   * ```
   */
  laueClass(): CrystalClass {
    return crystalClassOf(call(() => native.key_laue_class('MagneticPointGroup', this.#position)));
  }
}

/**
 * The symbol of a black-and-white point group, such as `"4'/mmm'"`: what
 * {@link BlackWhitePointGroup.symbol} gives.
 *
 * @example
 * ```ts
 * import { BlackWhitePointGroup } from 'symcrys';
 * import type { BlackWhitePointGroupSymbol } from 'symcrys';
 *
 * const symbol: BlackWhitePointGroupSymbol = BlackWhitePointGroup.of("4'/m 2/m 2'/m'").toString();
 * symbol; // => "4'/mmm'"
 * ```
 */
export type BlackWhitePointGroupSymbol =
  | '-1\'' | '2\'' | 'm\'' | '2\'/m\'' | '2/m\'' | '2\'/m' | '2\'2\'2' | 'm\'m\'2' | '2\'m\'m'
  | 'mm\'m\'' | 'm\'m\'m\'' | 'mmm\'' | '4\'' | '-4\'' | '4\'/m' | '4/m\'' | '4\'/m\'' | '4\'22\''
  | '42\'2\'' | '4\'mm\'' | '4m\'m\'' | '-4\'2m\'' | '-4\'m2\'' | '-42\'m\'' | '4\'/mmm\''
  | '4/mm\'m\'' | '4/m\'m\'m\'' | '4/m\'mm' | '4\'/m\'m\'m' | '-3\'' | '32\'' | '3m\'' | '-3m\''
  | '-3\'m\'' | '-3\'m' | '6\'' | '-6\'' | '6\'/m\'' | '6/m\'' | '6\'/m' | '6\'22\'' | '62\'2\''
  | '6\'mm\'' | '6m\'m\'' | '-6\'2m\'' | '-6\'m2\'' | '-6m\'2\'' | '6\'/m\'mm\'' | '6/mm\'m\''
  | '6/m\'m\'m\'' | '6/m\'mm' | '6\'/mmm\'' | 'm\'-3\'' | '4\'32\'' | '-4\'3m\'' | 'm-3m\''
  | 'm\'-3\'m\'' | 'm\'-3\'m';

/**
 * One of the 58 black-and-white point groups, the magnetic point groups in which half of the
 * operations are combined with time reversal.
 *
 * It names the group only; settings, operations and tensors are asked of its magnetic point group
 * ({@link MagneticPointGroup.blackWhite}). Made by {@link BlackWhitePointGroup.of} from its symbol;
 * there is one object for each group, so that `===` compares.
 *
 * Guide: {@link https://manganite.github.io/symcrys/magnetic-point-groups.html#the-magnetic-groups-of-a-crystal-class | The magnetic groups of a crystal class}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#groups-and-symbols | Groups and symbols}.
 *
 * @example
 * ```ts
 * import { BlackWhitePointGroup, MagneticPointGroup } from 'symcrys';
 *
 * const group = BlackWhitePointGroup.of("m'm2'");
 * MagneticPointGroup.blackWhite(group).settings().length; // => 6
 * ```
 */
export class BlackWhitePointGroup {
  readonly #symbol: BlackWhitePointGroupSymbol;
  /** The ordinal, the position in {@link BlackWhitePointGroup.ALL}, by which the native module
   * reads the key. */
  readonly #position: number;

  private constructor(token: typeof GIVEN, symbol: BlackWhitePointGroupSymbol, position: number) {
    if (token !== GIVEN) {
      throw new TypeError('BlackWhitePointGroup: the keys are the singletons of BlackWhitePointGroup.of(symbol)');
    }
    this.#symbol = symbol;
    this.#position = position;
    Object.freeze(this);
  }

  /**
   * The 58 black-and-white point groups, from triclinic to cubic.
   *
   * @example
   * ```ts
   * import { BlackWhitePointGroup } from 'symcrys';
   *
   * BlackWhitePointGroup.ALL.length; // => 58
   * BlackWhitePointGroup.ALL.slice(0, 3).map(String); // => ["-1'", "2'", "m'"]
   * ```
   */
  static readonly ALL: readonly BlackWhitePointGroup[] = Object.freeze(
    members.BlackWhitePointGroupValues.map((symbol, position) => new BlackWhitePointGroup(GIVEN, symbol, position)),
  );

  /**
   * The black-and-white point group of a symbol, which is read as by {@link MagneticPointGroup.of}.
   *
   * @throws TypeError where `symbol` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that names no black-and-white point group.
   * @example
   * ```ts
   * import { BlackWhitePointGroup } from 'symcrys';
   *
   * // The full symbol of the setting m'm'm of the group mm'm'.
   * BlackWhitePointGroup.of("2'/m' 2'/m' 2/m").toString(); // => "mm'm'"
   * ```
   */
  static of(symbol: string): BlackWhitePointGroup {
    return blackWhitePointGroupOf(call(() => native.key_of('BlackWhitePointGroup', symbol)));
  }

  /**
   * Compares two groups in the order of {@link BlackWhitePointGroup.ALL}: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `BlackWhitePointGroup`.
   * @example
   * ```ts
   * import { BlackWhitePointGroup } from 'symcrys';
   *
   * BlackWhitePointGroup.compare(BlackWhitePointGroup.of("-1'"), BlackWhitePointGroup.of("2'")); // => -1
   * ```
   */
  static compare(a: BlackWhitePointGroup, b: BlackWhitePointGroup): -1 | 0 | 1 {
    const x = keyArgument(a, BlackWhitePointGroup, 'a', 'BlackWhitePointGroup.compare');
    const y = keyArgument(b, BlackWhitePointGroup, 'b', 'BlackWhitePointGroup.compare');
    return call(() => native.key_compare('BlackWhitePointGroup', x.#position, y.#position));
  }

  /**
   * Reads the JSON form, the symbol, as {@link BlackWhitePointGroup.of} reads it.
   *
   * @throws TypeError where `json` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text that names no black-and-white point group.
   * @example
   * ```ts
   * import { BlackWhitePointGroup } from 'symcrys';
   *
   * BlackWhitePointGroup.fromJSON(JSON.parse('"2\'"')) === BlackWhitePointGroup.of("2'"); // => true
   * ```
   */
  static fromJSON(json: unknown): BlackWhitePointGroup {
    return blackWhitePointGroupOf(call(() => native.key_from_json('BlackWhitePointGroup', json)));
  }

  /**
   * The JSON form, the symbol, which {@link BlackWhitePointGroup.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { BlackWhitePointGroup } from 'symcrys';
   *
   * JSON.stringify(BlackWhitePointGroup.of("4'")); // => '"4\'"'
   * ```
   */
  toJSON(): BlackWhitePointGroupSymbol {
    return this.#symbol;
  }

  /**
   * The symbol, as {@link BlackWhitePointGroup.symbol} gives it.
   *
   * @example
   * ```ts
   * import { BlackWhitePointGroup } from 'symcrys';
   *
   * BlackWhitePointGroup.of("4'/m 2/m 2'/m'").toString(); // => "4'/mmm'"
   * ```
   */
  toString(): BlackWhitePointGroupSymbol {
    return this.#symbol;
  }

  /**
   * The short Hermann–Mauguin symbol with its primes, such as `4'/mmm'`.
   *
   * @example
   * ```ts
   * import { BlackWhitePointGroup } from 'symcrys';
   *
   * BlackWhitePointGroup.of("4'/m 2/m 2'/m'").symbol(); // => "4'/mmm'"
   * ```
   */
  symbol(): BlackWhitePointGroupSymbol {
    return this.#symbol;
  }

  /**
   * Whether the two are the same group, as `===` tells.
   *
   * @throws TypeError where `other` is no `BlackWhitePointGroup`.
   * @example
   * ```ts
   * import { BlackWhitePointGroup } from 'symcrys';
   *
   * BlackWhitePointGroup.of("m'm2'").equals(BlackWhitePointGroup.of("2'mm'")); // => true
   * ```
   */
  equals(other: BlackWhitePointGroup): boolean {
    return keyArgument(other, BlackWhitePointGroup, 'other', 'BlackWhitePointGroup.equals') === this;
  }

  /**
   * The position of the group in {@link BlackWhitePointGroup.ALL}, counted from 0.
   *
   * @example
   * ```ts
   * import { BlackWhitePointGroup } from 'symcrys';
   *
   * BlackWhitePointGroup.of("2'").ordinal(); // => 1
   * ```
   */
  ordinal(): number {
    return call(() => native.key_ordinal('BlackWhitePointGroup', this.#position));
  }

  /**
   * The crystal class: the group with time reversal dropped from its operations, `4/mmm` for
   * `4'/mmm'`.
   *
   * @example
   * ```ts
   * import { BlackWhitePointGroup } from 'symcrys';
   *
   * BlackWhitePointGroup.of("m'-3'm").crystalClass().toString(); // => 'm-3m'
   * ```
   */
  crystalClass(): CrystalClass {
    return crystalClassOf(call(() => native.key_crystal_class('BlackWhitePointGroup', this.#position)));
  }
}

/**
 * One of the 10 plane point groups, the crystallographic point groups of the plane.
 *
 * It names the group, not its orientation: `3m1` and `31m` are the group `3m`. Operations,
 * positions and edge forms are asked of one of its settings
 * ({@link PlanePointGroup.standardSetting}, {@link PlanePointGroup.settings}). Made by
 * {@link PlanePointGroup.of} from its symbol; there is one object for each group, so that `===`
 * compares.
 *
 * Guide: {@link https://manganite.github.io/symcrys/families.html#keys | Keys}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#groups-and-symbols | Groups and symbols}.
 *
 * @example
 * ```ts
 * import { PlanePointGroup } from 'symcrys';
 *
 * const p4mm = PlanePointGroup.of('4mm');
 * p4mm.order(); // => 8
 * p4mm.crystalSystem(); // => 'Square'
 * ```
 */
export class PlanePointGroup {
  readonly #symbol: PlanePointGroupSymbol;
  /** The ordinal, the position in {@link PlanePointGroup.ALL}, by which the native module reads the key. */
  readonly #position: number;

  private constructor(token: typeof GIVEN, symbol: PlanePointGroupSymbol, position: number) {
    if (token !== GIVEN) {
      throw new TypeError(
        'PlanePointGroup: the keys are the singletons of PlanePointGroup.of(symbol)',
      );
    }
    this.#symbol = symbol;
    this.#position = position;
    Object.freeze(this);
  }

  /**
   * The 10 plane point groups, from oblique to hexagonal.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.ALL.map(String); // => ['1', '2', 'm', '2mm', '4', '4mm', '3', '3m', '6', '6mm']
   * ```
   */
  static readonly ALL: readonly PlanePointGroup[] = Object.freeze(
    members.PlanePointGroupValues.map((symbol, position) => new PlanePointGroup(GIVEN, symbol, position)),
  );

  /**
   * The plane point group of a symbol: its own, or that of one of its settings (`3m1`, `31m`,
   * `11m`), white space anywhere; letters in lower case.
   *
   * @throws TypeError where `symbol` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that names no plane point group.
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('31m').toString(); // => '3m'
   * ```
   */
  static of(symbol: string): PlanePointGroup {
    return planePointGroupOf(call(() => native.key_of('PlanePointGroup', symbol)));
  }

  /**
   * Compares two groups in the order of {@link PlanePointGroup.ALL}: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `PlanePointGroup`.
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.compare(PlanePointGroup.of('2'), PlanePointGroup.of('m')); // => -1
   * ```
   */
  static compare(a: PlanePointGroup, b: PlanePointGroup): -1 | 0 | 1 {
    const x = keyArgument(a, PlanePointGroup, 'a', 'PlanePointGroup.compare');
    const y = keyArgument(b, PlanePointGroup, 'b', 'PlanePointGroup.compare');
    return call(() => native.key_compare('PlanePointGroup', x.#position, y.#position));
  }

  /**
   * Reads the JSON form, the symbol, as {@link PlanePointGroup.of} reads it.
   *
   * @throws TypeError where `json` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text that names no plane point group.
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.fromJSON('6mm') === PlanePointGroup.of('6mm'); // => true
   * ```
   */
  static fromJSON(json: unknown): PlanePointGroup {
    return planePointGroupOf(call(() => native.key_from_json('PlanePointGroup', json)));
  }

  /**
   * The JSON form, the symbol, which {@link PlanePointGroup.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * JSON.stringify(PlanePointGroup.of('2mm')); // => '"2mm"'
   * ```
   */
  toJSON(): PlanePointGroupSymbol {
    return this.#symbol;
  }

  /**
   * The symbol, as {@link PlanePointGroup.symbol} gives it.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m1').toString(); // => '3m'
   * ```
   */
  toString(): PlanePointGroupSymbol {
    return this.#symbol;
  }

  /**
   * The symbol, without a `1` that only fixes the orientation: `3m`, not `3m1`.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m1').symbol(); // => '3m'
   * ```
   */
  symbol(): PlanePointGroupSymbol {
    return this.#symbol;
  }

  /**
   * Whether the two are the same group, as `===` tells.
   *
   * @throws TypeError where `other` is no `PlanePointGroup`.
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m1').equals(PlanePointGroup.of('31m')); // => true
   * ```
   */
  equals(other: PlanePointGroup): boolean {
    return keyArgument(other, PlanePointGroup, 'other', 'PlanePointGroup.equals') === this;
  }

  /**
   * The position of the group in {@link PlanePointGroup.ALL}, counted from 0.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('6mm').ordinal(); // => 9
   * ```
   */
  ordinal(): number {
    return call(() => native.key_ordinal('PlanePointGroup', this.#position));
  }

  /**
   * The settings of the group, the standard setting first, in the order of their numbers.
   *
   * `3m` has two, `3m1`, whose mirror lines are normal to a, b and a + b, and `31m`, whose mirror
   * lines lie along them. `m` has two, `m`, whose mirror line lies along b, and `11m`, whose mirror
   * line lies along a, the orientation of the frieze groups `p11m` and `p11g`. Every other group
   * has one.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').settings().map((s) => s.symbol()); // => ['3m1', '31m']
   * ```
   */
  settings(): readonly Setting<PlanePointGroup>[] {
    return Flat.read(call(() => native.key_settings('PlanePointGroup', this.#position)), (r) =>
      r.list((t) => settingOf(this, t.number())),
    );
  }

  /**
   * The standard setting, setting 1.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('m').standardSetting().symbol(); // => 'm'
   * ```
   */
  standardSetting(): Setting<PlanePointGroup> {
    return settingOf(
      this,
      call(() => native.key_standard_setting('PlanePointGroup', this.#position)),
    );
  }

  /**
   * The setting with a given number; the standard setting has number 1.
   *
   * @throws TypeError where `number` is no integer; a {@link SymcrysError} of the kind
   * `UnknownSetting` for a number that no setting of the group has, but a `RangeError` for a
   * negative one or one above 2³² − 1, and the kind `Overflow` for one beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').setting(2).symbol(); // => '31m'
   * ```
   */
  setting(number: number): Setting<PlanePointGroup> {
    return settingOf(
      this,
      call(() => native.key_setting('PlanePointGroup', this.#position, number)),
    );
  }

  /**
   * The setting of a symbol, that of the group or of one of its settings, short or full; the
   * standard setting where several have the symbol, or without one.
   *
   * @throws TypeError where the query is no object of the option `symbol` or the symbol no string;
   * a {@link SymcrysError} of the kind `Parse` for a symbol that is not one of the group.
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').settingWith({ symbol: '31m' }).number(); // => 2
   * ```
   */
  settingWith(query?: { readonly symbol?: string | undefined }): Setting<PlanePointGroup> {
    const { symbol } = options(query, 'PlanePointGroup.settingWith', ['symbol']);
    return settingOf(
      this,
      call(() => native.key_setting_with('PlanePointGroup', this.#position, symbol)),
    );
  }

  /**
   * The number of operations of the group.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('6mm').order(); // => 12
   * ```
   */
  order(): number {
    return call(() => native.key_order('PlanePointGroup', this.#position));
  }

  /**
   * The crystal system: hexagonal with a threefold or sixfold rotation, square with a fourfold one,
   * rectangular with a reflection, oblique otherwise.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('2mm').crystalSystem(); // => 'Rectangular'
   * ```
   */
  crystalSystem(): PlaneCrystalSystem {
    return call(() =>
      native.plane_crystal_system('PlanePointGroup', this.#position),
    ) as PlaneCrystalSystem;
  }

  /**
   * The lattice systems on whose lattices the group acts: one, that of its crystal system.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').latticeSystems(); // => ['Hexagonal']
   * ```
   */
  latticeSystems(): readonly PlaneLatticeSystem[] {
    return Object.freeze(
      call(() =>
        native.plane_lattice_systems('PlanePointGroup', this.#position),
      ) as PlaneLatticeSystem[],
    );
  }

  /**
   * Whether the group contains the twofold rotation, which is the inversion of the plane: `2`,
   * `2mm`, `4`, `4mm`, `6` and `6mm`.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').isCentrosymmetric(); // => false
   * ```
   */
  isCentrosymmetric(): boolean {
    return call(() => native.key_is_centrosymmetric('PlanePointGroup', this.#position));
  }

  /**
   * Whether there is a direction of the plane that every operation leaves unchanged: `1` and `m`.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('m').isPolar(); // => true
   * ```
   */
  isPolar(): boolean {
    return call(() => native.key_is_polar('PlanePointGroup', this.#position));
  }

  /**
   * Whether the group contains rotations only, so that its patterns can occur in two forms, mirror
   * images of each other: `1`, `2`, `4`, `3` and `6`.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('4').isEnantiomorphic(); // => true
   * ```
   */
  isEnantiomorphic(): boolean {
    return call(() => native.key_is_enantiomorphic('PlanePointGroup', this.#position));
  }

  /**
   * The Laue class, the group with the twofold rotation added, which is the inversion of the plane:
   * `2`, `2mm`, `4`, `4mm`, `6` or `6mm`.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').laueClass().toString(); // => '6mm'
   * ```
   */
  laueClass(): PlanePointGroup {
    return planePointGroupOf(
      call(() => native.key_laue_class('PlanePointGroup', this.#position)),
    );
  }
}

/**
 * One of the 2 point groups of the line: `1`, or `m`, the reflection through the origin, which on a
 * line is the inversion `-1` as well.
 *
 * Operations, positions and crystal forms are asked of its one setting
 * ({@link LinePointGroup.standardSetting}). Made by {@link LinePointGroup.of} from its symbol;
 * there is one object for each group, so that `===` compares.
 *
 * Guide: {@link https://manganite.github.io/symcrys/families.html#keys | Keys}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#the-plane-and-the-line | The plane and the line}.
 *
 * @example
 * ```ts
 * import { LinePointGroup } from 'symcrys';
 *
 * LinePointGroup.of('m').order(); // => 2
 * ```
 */
export class LinePointGroup {
  readonly #symbol: LinePointGroupSymbol;
  /** The ordinal, the position in {@link LinePointGroup.ALL}, by which the native module reads the key. */
  readonly #position: number;

  private constructor(token: typeof GIVEN, symbol: LinePointGroupSymbol, position: number) {
    if (token !== GIVEN) {
      throw new TypeError(
        'LinePointGroup: the keys are the singletons of LinePointGroup.of(symbol)',
      );
    }
    this.#symbol = symbol;
    this.#position = position;
    Object.freeze(this);
  }

  /**
   * The 2 point groups of the line, `1` and `m`.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.ALL.map(String); // => ['1', 'm']
   * ```
   */
  static readonly ALL: readonly LinePointGroup[] = Object.freeze(
    members.LinePointGroupValues.map((symbol, position) => new LinePointGroup(GIVEN, symbol, position)),
  );

  /**
   * The point group of the line of a symbol, `1` or `m`; `-1` is read as `m`.
   *
   * @throws TypeError where `symbol` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that names no point group of the line.
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('1').toString(); // => '1'
   * ```
   */
  static of(symbol: string): LinePointGroup {
    return linePointGroupOf(call(() => native.key_of('LinePointGroup', symbol)));
  }

  /**
   * Compares two groups in the order of {@link LinePointGroup.ALL}: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `LinePointGroup`.
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.compare(LinePointGroup.of('m'), LinePointGroup.of('1')); // => 1
   * ```
   */
  static compare(a: LinePointGroup, b: LinePointGroup): -1 | 0 | 1 {
    const x = keyArgument(a, LinePointGroup, 'a', 'LinePointGroup.compare');
    const y = keyArgument(b, LinePointGroup, 'b', 'LinePointGroup.compare');
    return call(() => native.key_compare('LinePointGroup', x.#position, y.#position));
  }

  /**
   * Reads the JSON form, the symbol, as {@link LinePointGroup.of} reads it.
   *
   * @throws TypeError where `json` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text that names no point group of the line.
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.fromJSON('m') === LinePointGroup.of('m'); // => true
   * ```
   */
  static fromJSON(json: unknown): LinePointGroup {
    return linePointGroupOf(call(() => native.key_from_json('LinePointGroup', json)));
  }

  /**
   * The JSON form, the symbol, which {@link LinePointGroup.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * JSON.stringify(LinePointGroup.of('m')); // => '"m"'
   * ```
   */
  toJSON(): LinePointGroupSymbol {
    return this.#symbol;
  }

  /**
   * The symbol, as {@link LinePointGroup.symbol} gives it.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * `${LinePointGroup.of('m')}`; // => 'm'
   * ```
   */
  toString(): LinePointGroupSymbol {
    return this.#symbol;
  }

  /**
   * The symbol, `1` or `m`.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').symbol(); // => 'm'
   * ```
   */
  symbol(): LinePointGroupSymbol {
    return this.#symbol;
  }

  /**
   * Whether the two are the same group, as `===` tells.
   *
   * @throws TypeError where `other` is no `LinePointGroup`.
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').equals(LinePointGroup.of('1')); // => false
   * ```
   */
  equals(other: LinePointGroup): boolean {
    return keyArgument(other, LinePointGroup, 'other', 'LinePointGroup.equals') === this;
  }

  /**
   * The position of the group in {@link LinePointGroup.ALL}, counted from 0.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').ordinal(); // => 1
   * ```
   */
  ordinal(): number {
    return call(() => native.key_ordinal('LinePointGroup', this.#position));
  }

  /**
   * The settings of the group: one, the standard setting.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').settings().length; // => 1
   * ```
   */
  settings(): readonly Setting<LinePointGroup>[] {
    return Flat.read(call(() => native.key_settings('LinePointGroup', this.#position)), (r) =>
      r.list((t) => settingOf(this, t.number())),
    );
  }

  /**
   * The standard setting, the only one.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').standardSetting().isStandard(); // => true
   * ```
   */
  standardSetting(): Setting<LinePointGroup> {
    return settingOf(
      this,
      call(() => native.key_standard_setting('LinePointGroup', this.#position)),
    );
  }

  /**
   * The setting with a given number: 1, the only one.
   *
   * @throws TypeError where `number` is no integer; a {@link SymcrysError} of the kind
   * `UnknownSetting` for a number that no setting of the group has, but a `RangeError` for a
   * negative one or one above 2³² − 1, and the kind `Overflow` for one beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('1').setting(1).symbol(); // => '1'
   * ```
   */
  setting(number: number): Setting<LinePointGroup> {
    return settingOf(
      this,
      call(() => native.key_setting('LinePointGroup', this.#position, number)),
    );
  }

  /**
   * The one setting of the group, for a symbol of the group, short or full, or without one.
   *
   * @throws TypeError where the query is no object of the option `symbol` or the symbol no string;
   * a {@link SymcrysError} of the kind `Parse` for a symbol that is not one of the group.
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').settingWith({ symbol: 'm' }).isStandard(); // => true
   * ```
   */
  settingWith(query?: { readonly symbol?: string | undefined }): Setting<LinePointGroup> {
    const { symbol } = options(query, 'LinePointGroup.settingWith', ['symbol']);
    return settingOf(
      this,
      call(() => native.key_setting_with('LinePointGroup', this.#position, symbol)),
    );
  }

  /**
   * The number of operations of the group.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('1').order(); // => 1
   * ```
   */
  order(): number {
    return call(() => native.key_order('LinePointGroup', this.#position));
  }

  /**
   * Whether the group contains the reflection, which is the inversion of the line: `m`.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').isCentrosymmetric(); // => true
   * ```
   */
  isCentrosymmetric(): boolean {
    return call(() => native.key_is_centrosymmetric('LinePointGroup', this.#position));
  }

  /**
   * Whether every operation leaves the direction of the line unchanged: `1`.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('1').isPolar(); // => true
   * ```
   */
  isPolar(): boolean {
    return call(() => native.key_is_polar('LinePointGroup', this.#position));
  }

  /**
   * Whether the group contains no reflection, so that its patterns can occur in two forms, mirror
   * images of each other: `1`.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').isEnantiomorphic(); // => false
   * ```
   */
  isEnantiomorphic(): boolean {
    return call(() => native.key_is_enantiomorphic('LinePointGroup', this.#position));
  }

  /**
   * The Laue class, the group with the reflection added, which is the inversion of the line: `m`.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('1').laueClass().toString(); // => 'm'
   * ```
   */
  laueClass(): LinePointGroup {
    return linePointGroupOf(call(() => native.key_laue_class('LinePointGroup', this.#position)));
  }
}

/**
 * One of the 17 plane groups, the space groups of the plane.
 *
 * Operations, Wyckoff positions, symmetry elements and the asymmetric unit are asked of its one
 * setting ({@link PlaneGroup.standardSetting}). Made by {@link PlaneGroup.of} from its symbol;
 * there is one object for each group, so that `===` compares.
 *
 * Guide: {@link https://manganite.github.io/symcrys/families.html#keys | Keys}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#groups-and-symbols | Groups and symbols}.
 *
 * @example
 * ```ts
 * import { PlaneGroup } from 'symcrys';
 *
 * const p4gm = PlaneGroup.of('p4gm');
 * p4gm.number(); // => 12
 * p4gm.crystalSystem(); // => 'Square'
 * ```
 */
export class PlaneGroup {
  readonly #symbol: PlaneGroupSymbol;
  /** The ordinal, the position in {@link PlaneGroup.ALL}, by which the native module reads the key. */
  readonly #position: number;

  private constructor(token: typeof GIVEN, symbol: PlaneGroupSymbol, position: number) {
    if (token !== GIVEN) {
      throw new TypeError('PlaneGroup: the keys are the singletons of PlaneGroup.of(symbol)');
    }
    this.#symbol = symbol;
    this.#position = position;
    Object.freeze(this);
  }

  /**
   * The 17 plane groups, in the order of their numbers.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.ALL.length; // => 17
   * PlaneGroup.ALL.slice(0, 5).map(String); // => ['p1', 'p2', 'pm', 'pg', 'cm']
   * ```
   */
  static readonly ALL: readonly PlaneGroup[] = Object.freeze(
    members.PlaneGroupValues.map((symbol, position) => new PlaneGroup(GIVEN, symbol, position)),
  );

  /**
   * The plane group of a symbol: its short or full Hermann–Mauguin symbol (`pm`, `p1m1`) or one of
   * the older short symbols `pmm`, `pmg`, `pgg`, `cmm`, `p4m`, `p4g` and `p6m`; white space
   * anywhere, letters in lower case.
   *
   * @throws TypeError where `symbol` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that names no plane group.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('pmg').toString(); // => 'p2mg'
   * PlaneGroup.of('p 1 m 1').toString(); // => 'pm'
   * ```
   */
  static of(symbol: string): PlaneGroup {
    return planeGroupOf(call(() => native.key_of('PlaneGroup', symbol)));
  }

  /**
   * Compares two groups in the order of {@link PlaneGroup.ALL}: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `PlaneGroup`.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.compare(PlaneGroup.of('p6mm'), PlaneGroup.of('p1')); // => 1
   * ```
   */
  static compare(a: PlaneGroup, b: PlaneGroup): -1 | 0 | 1 {
    const x = keyArgument(a, PlaneGroup, 'a', 'PlaneGroup.compare');
    const y = keyArgument(b, PlaneGroup, 'b', 'PlaneGroup.compare');
    return call(() => native.key_compare('PlaneGroup', x.#position, y.#position));
  }

  /**
   * Reads the JSON form, the symbol, as {@link PlaneGroup.of} reads it.
   *
   * @throws TypeError where `json` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text that names no plane group.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.fromJSON(JSON.parse('"c2mm"')) === PlaneGroup.of('c2mm'); // => true
   * ```
   */
  static fromJSON(json: unknown): PlaneGroup {
    return planeGroupOf(call(() => native.key_from_json('PlaneGroup', json)));
  }

  /**
   * The JSON form, the symbol, which {@link PlaneGroup.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * JSON.stringify([PlaneGroup.of('p2gg')]); // => '["p2gg"]'
   * ```
   */
  toJSON(): PlaneGroupSymbol {
    return this.#symbol;
  }

  /**
   * The symbol, as {@link PlaneGroup.symbol} gives it.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p 3 1 m').toString(); // => 'p31m'
   * ```
   */
  toString(): PlaneGroupSymbol {
    return this.#symbol;
  }

  /**
   * The short Hermann–Mauguin symbol, such as `p2mg` or `pm`.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p 2 m g').symbol(); // => 'p2mg'
   * ```
   */
  symbol(): PlaneGroupSymbol {
    return this.#symbol;
  }

  /**
   * Whether the two are the same group, as `===` tells.
   *
   * @throws TypeError where `other` is no `PlaneGroup`.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p3m1').equals(PlaneGroup.of('p31m')); // => false
   * ```
   */
  equals(other: PlaneGroup): boolean {
    return keyArgument(other, PlaneGroup, 'other', 'PlaneGroup.equals') === this;
  }

  /**
   * The position of the group in {@link PlaneGroup.ALL}, counted from 0.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p2mm').ordinal(); // => 5
   * ```
   */
  ordinal(): number {
    return call(() => native.key_ordinal('PlaneGroup', this.#position));
  }

  /**
   * The settings of the group: one, the standard setting.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p4mm').settings().map(String); // => ['p 4 m m']
   * ```
   */
  settings(): readonly Setting<PlaneGroup>[] {
    return Flat.read(call(() => native.key_settings('PlaneGroup', this.#position)), (r) =>
      r.list((t) => settingOf(this, t.number())),
    );
  }

  /**
   * The standard setting, the only one.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('pm').standardSetting().fullSymbol(); // => 'p 1 m 1'
   * ```
   */
  standardSetting(): Setting<PlaneGroup> {
    return settingOf(this, call(() => native.key_standard_setting('PlaneGroup', this.#position)));
  }

  /**
   * The setting with a given number: 1, the only one.
   *
   * @throws TypeError where `number` is no integer; a {@link SymcrysError} of the kind
   * `UnknownSetting` for a number that no setting of the group has, but a `RangeError` for a
   * negative one or one above 2³² − 1, and the kind `Overflow` for one beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p6').setting(1).isStandard(); // => true
   * ```
   */
  setting(number: number): Setting<PlaneGroup> {
    return settingOf(this, call(() => native.key_setting('PlaneGroup', this.#position, number)));
  }

  /**
   * The one setting of the group, for a symbol of the group, short or full, or without one.
   *
   * @throws TypeError where the query is no object of the option `symbol` or the symbol no string;
   * a {@link SymcrysError} of the kind `Parse` for a symbol that is not one of the group.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p2mg').settingWith({ symbol: 'p 2 m g' }).number(); // => 1
   * ```
   */
  settingWith(query?: { readonly symbol?: string | undefined }): Setting<PlaneGroup> {
    const { symbol } = options(query, 'PlaneGroup.settingWith', ['symbol']);
    return settingOf(
      this,
      call(() => native.key_setting_with('PlaneGroup', this.#position, symbol)),
    );
  }

  /**
   * The number of the group, 1 (`p1`) to 17 (`p6mm`).
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p6mm').number(); // => 17
   * ```
   */
  number(): number {
    return call(() => native.key_number('PlaneGroup', this.#position));
  }

  /**
   * The crystal system: hexagonal with a threefold or sixfold rotation, square with a fourfold one,
   * rectangular with a reflection or glide reflection, oblique otherwise.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p3m1').crystalSystem(); // => 'Hexagonal'
   * ```
   */
  crystalSystem(): PlaneCrystalSystem {
    return call(() => native.plane_crystal_system('PlaneGroup', this.#position)) as PlaneCrystalSystem;
  }

  /**
   * The Bravais lattice of the group: `oc` for `cm` and `c2mm`, the primitive one of its crystal
   * system for the others.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('c2mm').bravaisLattice(); // => 'Oc'
   * PlaneGroup.of('p2gg').bravaisLattice(); // => 'Op'
   * ```
   */
  bravaisLattice(): PlaneBravaisLattice {
    return call(() => native.plane_group_bravais_lattice(this.#position)) as PlaneBravaisLattice;
  }

  /**
   * The Patterson symmetry, that of the map of interatomic vectors of a structure with this group:
   * the symmorphic group with the lattice of the group and with its Laue class as point group;
   * `p2mm` for `p2mg`, `c2mm` for `cm`, `p6mm` for `p3m1`.
   *
   * Guide: {@link https://manganite.github.io/symcrys/groups-with-translations.html#the-patterson-symmetry | The Patterson symmetry}.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p2mg').pattersonSymmetry().toString(); // => 'p2mm'
   * PlaneGroup.of('cm').pattersonSymmetry().toString(); // => 'c2mm'
   * ```
   */
  pattersonSymmetry(): PlaneGroup {
    return planeGroupOf(call(() => native.key_patterson_symmetry('PlaneGroup', this.#position)));
  }

  /**
   * The centring translations of the conventional cell besides (0, 0): (1/2, 1/2) for `cm` and
   * `c2mm`, none for the others.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('cm').centringTranslations().map((t) => t.map(String)); // => [['1/2', '1/2']]
   * PlaneGroup.of('p2').centringTranslations(); // => []
   * ```
   */
  centringTranslations(): readonly (readonly Rational[])[] {
    return Flat.read(call(() => native.plane_group_centring_translations(this.#position)), (r) =>
      r.rationalRows(),
    );
  }
}

/**
 * One of the 7 frieze groups, the symmetry groups of patterns of the plane that repeat along one
 * direction only.
 *
 * The pattern repeats along a, and along b not at all. After the lattice letter, the symbol gives
 * the rotation, the symmetry normal to a, and that normal to b: `p1m1` has mirror lines normal to
 * a, `p11m` one along a. Operations, Wyckoff positions and the asymmetric unit are asked of its one
 * setting ({@link FriezeGroup.standardSetting}). Made by {@link FriezeGroup.of} from its symbol;
 * there is one object for each group, so that `===` compares.
 *
 * Guide: {@link https://manganite.github.io/symcrys/families.html#keys | Keys}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#the-plane-and-the-line | The plane and the line}.
 *
 * @example
 * ```ts
 * import { FriezeGroup } from 'symcrys';
 *
 * const p2mg = FriezeGroup.of('p2mg');
 * p2mg.number(); // => 7
 * p2mg.crystalSystem(); // => 'Rectangular'
 * ```
 */
export class FriezeGroup {
  readonly #symbol: FriezeGroupSymbol;
  /** The ordinal, the position in {@link FriezeGroup.ALL}, by which the native module reads the key. */
  readonly #position: number;

  private constructor(token: typeof GIVEN, symbol: FriezeGroupSymbol, position: number) {
    if (token !== GIVEN) {
      throw new TypeError('FriezeGroup: the keys are the singletons of FriezeGroup.of(symbol)');
    }
    this.#symbol = symbol;
    this.#position = position;
    Object.freeze(this);
  }

  /**
   * The 7 frieze groups, in the order of their numbers.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.ALL.map(String); // => ['p1', 'p211', 'p1m1', 'p11m', 'p11g', 'p2mm', 'p2mg']
   * ```
   */
  static readonly ALL: readonly FriezeGroup[] = Object.freeze(
    members.FriezeGroupValues.map((symbol, position) => new FriezeGroup(GIVEN, symbol, position)),
  );

  /**
   * The frieze group of a symbol, white space anywhere, letters in lower case. `p2` is read as
   * `p211`. Each of the seven symbols is also read with the subscript a at its lattice letter,
   * which names the direction of the translations: `pa2mg` is `p2mg`.
   *
   * @throws TypeError where `symbol` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that names no frieze group.
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.of('p 1 1 g').toString(); // => 'p11g'
   * FriezeGroup.of('p2').toString(); // => 'p211'
   * ```
   */
  static of(symbol: string): FriezeGroup {
    return friezeGroupOf(call(() => native.key_of('FriezeGroup', symbol)));
  }

  /**
   * Compares two groups in the order of {@link FriezeGroup.ALL}: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `FriezeGroup`.
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.compare(FriezeGroup.of('p11m'), FriezeGroup.of('p1m1')); // => 1
   * ```
   */
  static compare(a: FriezeGroup, b: FriezeGroup): -1 | 0 | 1 {
    const x = keyArgument(a, FriezeGroup, 'a', 'FriezeGroup.compare');
    const y = keyArgument(b, FriezeGroup, 'b', 'FriezeGroup.compare');
    return call(() => native.key_compare('FriezeGroup', x.#position, y.#position));
  }

  /**
   * Reads the JSON form, the symbol, as {@link FriezeGroup.of} reads it.
   *
   * @throws TypeError where `json` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text that names no frieze group.
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.fromJSON('p211') === FriezeGroup.of('p211'); // => true
   * ```
   */
  static fromJSON(json: unknown): FriezeGroup {
    return friezeGroupOf(call(() => native.key_from_json('FriezeGroup', json)));
  }

  /**
   * The JSON form, the symbol, which {@link FriezeGroup.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * JSON.stringify(FriezeGroup.of('p11g')); // => '"p11g"'
   * ```
   */
  toJSON(): FriezeGroupSymbol {
    return this.#symbol;
  }

  /**
   * The symbol, as {@link FriezeGroup.symbol} gives it.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * `${FriezeGroup.of('p1m1')}`; // => 'p1m1'
   * ```
   */
  toString(): FriezeGroupSymbol {
    return this.#symbol;
  }

  /**
   * The Hermann–Mauguin symbol, such as `p11g`.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.of('p 1 1 g').symbol(); // => 'p11g'
   * ```
   */
  symbol(): FriezeGroupSymbol {
    return this.#symbol;
  }

  /**
   * Whether the two are the same group, as `===` tells.
   *
   * @throws TypeError where `other` is no `FriezeGroup`.
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.of('p1m1').equals(FriezeGroup.of('p11m')); // => false
   * ```
   */
  equals(other: FriezeGroup): boolean {
    return keyArgument(other, FriezeGroup, 'other', 'FriezeGroup.equals') === this;
  }

  /**
   * The position of the group in {@link FriezeGroup.ALL}, counted from 0.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.of('p2mg').ordinal(); // => 6
   * ```
   */
  ordinal(): number {
    return call(() => native.key_ordinal('FriezeGroup', this.#position));
  }

  /**
   * The settings of the group: one, the standard setting, with the translations along a.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.of('p2mg').settings().length; // => 1
   * ```
   */
  settings(): readonly Setting<FriezeGroup>[] {
    return Flat.read(call(() => native.key_settings('FriezeGroup', this.#position)), (r) =>
      r.list((t) => settingOf(this, t.number())),
    );
  }

  /**
   * The standard setting, the only one.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.of('p11m').standardSetting().symbol(); // => 'p11m'
   * ```
   */
  standardSetting(): Setting<FriezeGroup> {
    return settingOf(this, call(() => native.key_standard_setting('FriezeGroup', this.#position)));
  }

  /**
   * The setting with a given number: 1, the only one.
   *
   * @throws TypeError where `number` is no integer; a {@link SymcrysError} of the kind
   * `UnknownSetting` for a number that no setting of the group has, but a `RangeError` for a
   * negative one or one above 2³² − 1, and the kind `Overflow` for one beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.of('p211').setting(1).isStandard(); // => true
   * ```
   */
  setting(number: number): Setting<FriezeGroup> {
    return settingOf(this, call(() => native.key_setting('FriezeGroup', this.#position, number)));
  }

  /**
   * The one setting of the group, for a symbol of the group, short or full, or without one.
   *
   * @throws TypeError where the query is no object of the option `symbol` or the symbol no string;
   * a {@link SymcrysError} of the kind `Parse` for a symbol that is not one of the group.
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.of('p2mm').settingWith().number(); // => 1
   * ```
   */
  settingWith(query?: { readonly symbol?: string | undefined }): Setting<FriezeGroup> {
    const { symbol } = options(query, 'FriezeGroup.settingWith', ['symbol']);
    return settingOf(
      this,
      call(() => native.key_setting_with('FriezeGroup', this.#position, symbol)),
    );
  }

  /**
   * The number of the group, 1 (`p1`) to 7 (`p2mg`).
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.of('p11g').number(); // => 5
   * ```
   */
  number(): number {
    return call(() => native.key_number('FriezeGroup', this.#position));
  }

  /**
   * The crystal system: rectangular with a reflection or glide reflection, oblique otherwise.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.of('p211').crystalSystem(); // => 'Oblique'
   * ```
   */
  crystalSystem(): PlaneCrystalSystem {
    return call(() => native.plane_crystal_system('FriezeGroup', this.#position)) as PlaneCrystalSystem;
  }

  /**
   * The Patterson symmetry, that of the map of interatomic vectors of a structure with this group:
   * the symmorphic group with the lattice of the group and with its Laue class as point group;
   * `p211` for the oblique groups, `p2mm` for the rectangular ones.
   *
   * Guide: {@link https://manganite.github.io/symcrys/groups-with-translations.html#the-patterson-symmetry | The Patterson symmetry}.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * FriezeGroup.of('p11g').pattersonSymmetry().toString(); // => 'p2mm'
   * ```
   */
  pattersonSymmetry(): FriezeGroup {
    return friezeGroupOf(call(() => native.key_patterson_symmetry('FriezeGroup', this.#position)));
  }
}

/**
 * One of the 2 line groups, the space groups of the line: `p1`, with translations only, and `pm`,
 * with reflections as well.
 *
 * Operations, Wyckoff positions and the asymmetric unit are asked of its one setting
 * ({@link LineGroup.standardSetting}). Made by {@link LineGroup.of} from its symbol; there is one
 * object for each group, so that `===` compares.
 *
 * Guide: {@link https://manganite.github.io/symcrys/families.html#keys | Keys}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#the-plane-and-the-line | The plane and the line}.
 *
 * @example
 * ```ts
 * import { LineGroup } from 'symcrys';
 *
 * LineGroup.of('pm').number(); // => 2
 * ```
 */
export class LineGroup {
  readonly #symbol: LineGroupSymbol;
  /** The ordinal, the position in {@link LineGroup.ALL}, by which the native module reads the key. */
  readonly #position: number;

  private constructor(token: typeof GIVEN, symbol: LineGroupSymbol, position: number) {
    if (token !== GIVEN) {
      throw new TypeError('LineGroup: the keys are the singletons of LineGroup.of(symbol)');
    }
    this.#symbol = symbol;
    this.#position = position;
    Object.freeze(this);
  }

  /**
   * The 2 line groups, `p1` and `pm`.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.ALL.map(String); // => ['p1', 'pm']
   * ```
   */
  static readonly ALL: readonly LineGroup[] = Object.freeze(
    members.LineGroupValues.map((symbol, position) => new LineGroup(GIVEN, symbol, position)),
  );

  /**
   * The line group of a symbol, `p1` or `pm`; `p-1` is read as `pm`.
   *
   * @throws TypeError where `symbol` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that names no space group of the line.
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').toString(); // => 'pm'
   * ```
   */
  static of(symbol: string): LineGroup {
    return lineGroupOf(call(() => native.key_of('LineGroup', symbol)));
  }

  /**
   * Compares two groups in the order of {@link LineGroup.ALL}: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `LineGroup`.
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.compare(LineGroup.of('p1'), LineGroup.of('pm')); // => -1
   * ```
   */
  static compare(a: LineGroup, b: LineGroup): -1 | 0 | 1 {
    const x = keyArgument(a, LineGroup, 'a', 'LineGroup.compare');
    const y = keyArgument(b, LineGroup, 'b', 'LineGroup.compare');
    return call(() => native.key_compare('LineGroup', x.#position, y.#position));
  }

  /**
   * Reads the JSON form, the symbol, as {@link LineGroup.of} reads it.
   *
   * @throws TypeError where `json` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text that names no space group of the line.
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.fromJSON('p1') === LineGroup.of('p1'); // => true
   * ```
   */
  static fromJSON(json: unknown): LineGroup {
    return lineGroupOf(call(() => native.key_from_json('LineGroup', json)));
  }

  /**
   * The JSON form, the symbol, which {@link LineGroup.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * JSON.stringify(LineGroup.of('pm')); // => '"pm"'
   * ```
   */
  toJSON(): LineGroupSymbol {
    return this.#symbol;
  }

  /**
   * The symbol, as {@link LineGroup.symbol} gives it.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * `${LineGroup.of('p1')}`; // => 'p1'
   * ```
   */
  toString(): LineGroupSymbol {
    return this.#symbol;
  }

  /**
   * The symbol, `p1` or `pm`.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').symbol(); // => 'pm'
   * ```
   */
  symbol(): LineGroupSymbol {
    return this.#symbol;
  }

  /**
   * Whether the two are the same group, as `===` tells.
   *
   * @throws TypeError where `other` is no `LineGroup`.
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').equals(LineGroup.of('pm')); // => true
   * ```
   */
  equals(other: LineGroup): boolean {
    return keyArgument(other, LineGroup, 'other', 'LineGroup.equals') === this;
  }

  /**
   * The position of the group in {@link LineGroup.ALL}, counted from 0.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').ordinal(); // => 1
   * ```
   */
  ordinal(): number {
    return call(() => native.key_ordinal('LineGroup', this.#position));
  }

  /**
   * The settings of the group: one, the standard setting.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').settings().length; // => 1
   * ```
   */
  settings(): readonly Setting<LineGroup>[] {
    return Flat.read(call(() => native.key_settings('LineGroup', this.#position)), (r) =>
      r.list((t) => settingOf(this, t.number())),
    );
  }

  /**
   * The standard setting, the only one.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').standardSetting().symbol(); // => 'pm'
   * ```
   */
  standardSetting(): Setting<LineGroup> {
    return settingOf(this, call(() => native.key_standard_setting('LineGroup', this.#position)));
  }

  /**
   * The setting with a given number: 1, the only one.
   *
   * @throws TypeError where `number` is no integer; a {@link SymcrysError} of the kind
   * `UnknownSetting` for a number that no setting of the group has, but a `RangeError` for a
   * negative one or one above 2³² − 1, and the kind `Overflow` for one beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('p1').setting(1).symbol(); // => 'p1'
   * ```
   */
  setting(number: number): Setting<LineGroup> {
    return settingOf(this, call(() => native.key_setting('LineGroup', this.#position, number)));
  }

  /**
   * The one setting of the group, for a symbol of the group, short or full, or without one.
   *
   * @throws TypeError where the query is no object of the option `symbol` or the symbol no string;
   * a {@link SymcrysError} of the kind `Parse` for a symbol that is not one of the group.
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').settingWith({ symbol: 'pm' }).isStandard(); // => true
   * ```
   */
  settingWith(query?: { readonly symbol?: string | undefined }): Setting<LineGroup> {
    const { symbol } = options(query, 'LineGroup.settingWith', ['symbol']);
    return settingOf(this, call(() => native.key_setting_with('LineGroup', this.#position, symbol)));
  }

  /**
   * The number of the group, 1 (`p1`) or 2 (`pm`).
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('p1').number(); // => 1
   * ```
   */
  number(): number {
    return call(() => native.key_number('LineGroup', this.#position));
  }

  /**
   * The Patterson symmetry, that of the map of interatomic vectors of a structure with this group:
   * the symmorphic group with the lattice of the group and with its Laue class as point group; `pm`
   * for both groups.
   *
   * Guide: {@link https://manganite.github.io/symcrys/groups-with-translations.html#the-patterson-symmetry | The Patterson symmetry}.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('p1').pattersonSymmetry().toString(); // => 'pm'
   * ```
   */
  pattersonSymmetry(): LineGroup {
    return lineGroupOf(call(() => native.key_patterson_symmetry('LineGroup', this.#position)));
  }
}

/**
 * The key of any group of the package: of a point group, magnetic or not, or of a group with
 * translations.
 *
 * @example
 * ```ts
 * import { CrystalClass, PlanePointGroup } from 'symcrys';
 * import type { CatalogueKey } from 'symcrys';
 *
 * const keys: CatalogueKey[] = [CrystalClass.of('m'), PlanePointGroup.of('m')];
 * keys.map((k) => k.ordinal()); // => [3, 2]
 * ```
 */
export type CatalogueKey =
  | CrystalClass
  | MagneticPointGroup
  | PlanePointGroup
  | LinePointGroup
  | PlaneGroup
  | FriezeGroup
  | LineGroup
  | BlackWhitePointGroup;

/**
 * The key of a point group, magnetic or not, of space, of the plane or of the line.
 *
 * @example
 * ```ts
 * import { LinePointGroup } from 'symcrys';
 * import type { PointGroupKey } from 'symcrys';
 *
 * const key: PointGroupKey = LinePointGroup.of('m');
 * key.standardSetting().operations().length; // => 2
 * ```
 */
export type PointGroupKey = CrystalClass | MagneticPointGroup | PlanePointGroup | LinePointGroup;

/**
 * The key of a group with translations: a plane, a frieze or a line group.
 *
 * @example
 * ```ts
 * import { FriezeGroup, LineGroup, PlaneGroup } from 'symcrys';
 * import type { AffineGroupKey } from 'symcrys';
 *
 * const keys: AffineGroupKey[] = [PlaneGroup.of('p2'), FriezeGroup.of('p211'), LineGroup.of('pm')];
 * keys.map((k) => k.standardSetting().operations().length); // => [2, 2, 2]
 * ```
 */
export type AffineGroupKey = PlaneGroup | FriezeGroup | LineGroup;

/**
 * The key of a magnetic group: a {@link MagneticPointGroup}.
 *
 * A setting of such a group gives its family group, time reversal dropped from its operations
 * ({@link Setting.familyGroupMap}), and its subgroup of the operations without time reversal
 * ({@link Setting.unitarySubgroup}).
 *
 * @example
 * ```ts
 * import { MagneticPointGroup } from 'symcrys';
 * import type { MagneticGroupKey } from 'symcrys';
 *
 * const key: MagneticGroupKey = MagneticPointGroup.of("41'");
 * key.standardSetting().familyGroupMap().correspondence(); // => [0, 1, 2, 3, 0, 1, 2, 3]
 * ```
 */
export type MagneticGroupKey = MagneticPointGroup;

/** The singleton at the position the crate gave, the ordinal of a key of `family`: an `Error`
 * where it is none, which no input causes, as a result that is not read as the native module
 * wrote it (`Flat` of `ts/flat.ts`): the singletons are made in the order of `ALL`
 * (`crates/members.txt`), which the test of the mapping holds to the crate. */
function singleton<K>(keys: readonly K[], position: number, family: string): K {
  const key = keys[position];
  if (key === undefined) {
    throw new Error(
      `symcrys: the native module gave the ordinal ${position} of a key of ${family}, which has ` +
        `${keys.length}: the layer and the native module of the package do not match`,
    );
  }
  return key;
}

/** The crystal class of an ordinal the crate gives. */
export function crystalClassOf(position: number): CrystalClass {
  return singleton(CrystalClass.ALL, position, 'CrystalClass');
}

/** The magnetic point group of an ordinal the crate gives. */
export function magneticPointGroupOf(position: number): MagneticPointGroup {
  return singleton(MagneticPointGroup.ALL, position, 'MagneticPointGroup');
}

/** The black-and-white point group of an ordinal the crate gives. */
export function blackWhitePointGroupOf(position: number): BlackWhitePointGroup {
  return singleton(BlackWhitePointGroup.ALL, position, 'BlackWhitePointGroup');
}

/** The plane point group of an ordinal the crate gives. */
export function planePointGroupOf(position: number): PlanePointGroup {
  return singleton(PlanePointGroup.ALL, position, 'PlanePointGroup');
}

/** The point group of the line of an ordinal the crate gives. */
export function linePointGroupOf(position: number): LinePointGroup {
  return singleton(LinePointGroup.ALL, position, 'LinePointGroup');
}

/** The plane group of an ordinal the crate gives. */
export function planeGroupOf(position: number): PlaneGroup {
  return singleton(PlaneGroup.ALL, position, 'PlaneGroup');
}

/** The frieze group of an ordinal the crate gives. */
export function friezeGroupOf(position: number): FriezeGroup {
  return singleton(FriezeGroup.ALL, position, 'FriezeGroup');
}

/** The space group of the line of an ordinal the crate gives. */
export function lineGroupOf(position: number): LineGroup {
  return singleton(LineGroup.ALL, position, 'LineGroup');
}

// The one list of the families in the native module is that of `src/settings.rs`, in the same
// order (crates/MAPPING.md, decision 23).
/**
 * The families of the keys, by the names of their classes as the native module reads them, in its
 * order: the one list of them in the layer, of which every other is made, each with the class of
 * its keys, the dimension of its groups and its kind, `point` for the point groups without time
 * reversal, `magnetic` for the magnetic point groups and `affine` for the groups with
 * translations; and the key of the black-and-white point groups, of the kind `subset`, a subset of
 * the magnetic point groups with a key of its own and no settings.
 */
const FAMILIES = Object.freeze({
  CrystalClass: { type: CrystalClass, dimension: 3, kind: 'point' },
  MagneticPointGroup: { type: MagneticPointGroup, dimension: 3, kind: 'magnetic' },
  PlanePointGroup: { type: PlanePointGroup, dimension: 2, kind: 'point' },
  LinePointGroup: { type: LinePointGroup, dimension: 1, kind: 'point' },
  PlaneGroup: { type: PlaneGroup, dimension: 2, kind: 'affine' },
  FriezeGroup: { type: FriezeGroup, dimension: 2, kind: 'affine' },
  LineGroup: { type: LineGroup, dimension: 1, kind: 'affine' },
  BlackWhitePointGroup: { type: BlackWhitePointGroup, dimension: 3, kind: 'subset' },
} as const);

/** The key type of the families `F`. */
type KeyOf<F extends Family> = (typeof FAMILIES)[F]['type']['prototype'];

/** The families of the kind `K`. */
type FamilyOfKind<K> = { [F in Family]: (typeof FAMILIES)[F]['kind'] extends K ? F : never }[Family];

/** Whether the types `A` and `B` are the same. */
type Same<A, B> = [A] extends [B] ? ([B] extends [A] ? true : false) : false;

// The unions of the key types, written out for the declarations (`crates/MAPPING.md`,
// decision 24), are those of the families.
[true, true, true, true] satisfies [
  Same<CatalogueKey, KeyOf<Family>>,
  Same<PointGroupKey, KeyOf<FamilyOfKind<'point' | 'magnetic'>>>,
  Same<AffineGroupKey, KeyOf<FamilyOfKind<'affine'>>>,
  Same<MagneticGroupKey, KeyOf<FamilyOfKind<'magnetic'>>>,
];

/** The families, in their order. */
const ALL_FAMILIES = Object.freeze(Object.keys(FAMILIES) as readonly Family[]);

/** The families of the kinds `kinds`. */
function ofKinds(...kinds: string[]): readonly Family[] {
  return Object.freeze(ALL_FAMILIES.filter((f) => kinds.includes(FAMILIES[f].kind)));
}

/** The families of the point groups, magnetic or not. */
export const POINT_FAMILIES: readonly Family[] = ofKinds('point', 'magnetic');

/** The families of the point groups without time reversal. */
export const PLAIN_POINT_FAMILIES: readonly Family[] = ofKinds('point');

/** The families of the groups without time reversal. */
export const PLAIN_FAMILIES: readonly Family[] = ofKinds('point', 'affine');

/** The families of the magnetic point groups. */
export const MAGNETIC_FAMILIES: readonly Family[] = ofKinds('magnetic');

/** The families of the groups with translations. */
export const AFFINE_FAMILIES: readonly Family[] = ofKinds('affine');

// `crates/MAPPING.md`, decision 23.
/** The families whose keys have settings: every kind but `subset`, the black-and-white point
 * groups, whose key has none. It exists for the functions that read a setting in a family a
 * caller names by its class (`Setting.parse`, `Setting.fromJSON`), which refuse the subset in the
 * layer before the native module is called. */
export const SETTING_FAMILIES: readonly Family[] = Object.freeze(
  ALL_FAMILIES.filter((f) => FAMILIES[f].kind !== 'subset'),
);

/** The families of the point groups of space, whose settings have tensor forms and axes. */
export const SPACE_FAMILIES: readonly Family[] = Object.freeze(
  POINT_FAMILIES.filter((f) => FAMILIES[f].dimension === 3),
);

/** What the groups of each list of families above are, as a refusal of a call for a family of
 * none of them names them. */
export const GROUPS_OF: ReadonlyMap<readonly Family[], string> = new Map([
  [POINT_FAMILIES, 'a point group'],
  [PLAIN_POINT_FAMILIES, 'a point group without time reversal'],
  [PLAIN_FAMILIES, 'a group without time reversal'],
  [MAGNETIC_FAMILIES, 'a magnetic point group'],
  [AFFINE_FAMILIES, 'a group with translations'],
  [SPACE_FAMILIES, 'a point group of space'],
]);

/** The dimension of the groups of each family. */
export const DIMENSIONS: Readonly<Record<Family, number>> = Object.freeze(
  Object.fromEntries(ALL_FAMILIES.map((f) => [f, FAMILIES[f].dimension])) as Record<Family, number>,
);

/** The key of the family, named as the native module names it, of an ordinal the crate gives: an
 * `Error` for a name of no family, which no input causes, as for an ordinal of no key. */
export function keyOf(family: string, position: number): CatalogueKey {
  if (!Object.hasOwn(FAMILIES, family)) {
    throw new Error(
      `symcrys: the native module gave the family ${family}, of no class of keys of the package: ` +
        'the layer and the native module of the package do not match',
    );
  }
  return singleton<CatalogueKey>(FAMILIES[family as Family].type.ALL, position, family);
}

/** The ordinals of the keys, their positions in the `ALL` of their classes. */
const POSITIONS: ReadonlyMap<CatalogueKey, number> = new Map(
  ALL_FAMILIES.flatMap((f) => (FAMILIES[f].type.ALL as readonly CatalogueKey[]).map((k, i) => [k, i] as const)),
);

/** The ordinal of a key, by which the native module reads it: a `TypeError` for a value that is
 * no singleton of the package, an instance of a class of keys that a caller forged
 * (`Object.create(CrystalClass.prototype)`), which {@link keyArgument} refuses where a caller
 * passes it. */
export function positionOf(key: CatalogueKey): number {
  const position = POSITIONS.get(key);
  if (position === undefined) {
    throw new TypeError(`symcrys: ${describe(key)} is no singleton of the keys of the package`);
  }
  return position;
}

/** The classes of the keys by their families. */
const CLASSES: readonly (readonly [Family, Function])[] = ALL_FAMILIES.map((f) => [f, FAMILIES[f].type] as const);

/** The family of a key: a `TypeError` for a value that is no instance of a class of keys of the
 * package, which the layer passes only after it checked the key ({@link keyArgument}). */
export function familyOf(key: CatalogueKey): Family {
  const found = CLASSES.find(([, type]) => key instanceof type);
  if (found === undefined) {
    throw new TypeError(`symcrys: ${describe(key)} is no key of a class of keys of the package`);
  }
  return found[0];
}

// `crates/MAPPING.md`, decision 23.
/** The family of the class of keys that a caller passes to `operation`, one of `families`: a
 * `TypeError` for a value that is no class of keys, or the class of another family, before the
 * native module is called. Every function of the layer that takes a class of keys reads it here, in
 * one text. */
export function familyOfType(type: unknown, families: readonly Family[], operation: string): Family {
  const found = CLASSES.find(([, t]) => t === type);
  if (found === undefined) {
    throw new TypeError(
      `${operation}: the class of keys must be a class of keys, such as CrystalClass, not ${describe(type)}`,
    );
  }
  const [family] = found;
  if (!families.includes(family)) {
    throw new TypeError(`${operation}: the class of keys is one of ${families.join(', ')}, not ${family}`);
  }
  return family;
}

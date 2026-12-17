// The keys of the point groups (`crates/MAPPING.md`, rule K, decision 11): `CrystalClass`,
// `PlanePointGroup` and `LinePointGroup`, classes whose instances are module-level singletons made
// from the symbols of the crate (`crates/members.txt`, written into `members.ts` by
// `scripts/members.mjs`), so that `===` holds for equal keys. A key holds its symbol, as the crate
// writes it, and passes it to the native module with each question; every answer is the crate's.

import * as native from '../pkg/symcrys_wasm.js';
import { instance } from './arguments.js';
import type { LatticeSystem, UniqueAxis } from './cells.js';
import { call } from './errors.js';
import * as members from './members.js';
import type { Setting } from './setting.js';
import { settingOf } from './setting.js';
import type {
  CrystalSystem,
  LatticeAxes,
  PlaneCrystalSystem,
  TensorProperty,
} from './vocabulary.js';
import { GIVEN, describe } from './values.js';

/**
 * The symbol of a crystal class, as the crate writes it: `'1'`, `'-1'`, … `'m-3m'`, the short
 * Hermann–Mauguin symbols of ITA 2016 Table 3.2.3.2 (pp. 745–769).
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
export type CrystalClassSymbol = (typeof members.CrystalClassValues)[number];

/**
 * The symbol of a plane point group, as the crate writes it: `'1'`, `'2'`, `'m'`, `'2mm'`, `'4'`,
 * `'4mm'`, `'3'`, `'3m'`, `'6'`, `'6mm'` (ITA 2016 Table 3.2.3.1, p. 743).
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
export type PlanePointGroupSymbol = (typeof members.PlanePointGroupValues)[number];

/**
 * The symbol of a point group of the line, as the crate writes it: `'1'` or `'m'` (D. B. Litvin,
 * _Magnetic Space Groups_ (2007), Table 3-1D).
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
export type LinePointGroupSymbol = (typeof members.LinePointGroupValues)[number];

/** The families of the keys, by the names of their classes, as the native module reads them. */
export type Family = 'CrystalClass' | 'PlanePointGroup' | 'LinePointGroup';

/** The options of `settingWith` of a crystal class: its criteria, each optional. */
interface CrystalClassQuery {
  /** The symbol of the setting, its key or its short or full symbol, without a qualifier. */
  readonly symbol?: string;
  /** The axes of a setting of a trigonal or hexagonal class. */
  readonly axes?: LatticeAxes;
  /** The unique axis of a setting of a monoclinic class. */
  readonly uniqueAxis?: UniqueAxis;
}

/** The options of `settingWith` of a family whose only criterion is the symbol. */
interface SymbolQuery {
  /** The symbol of the setting, its key or its short or full symbol. */
  readonly symbol?: string;
}

/** The argument `name` of `operation` that is to be a key of the class `type`. */
function keyArgument<K>(
  value: unknown,
  type: Function & { readonly prototype: K },
  name: string,
  operation: string,
): K {
  return instance(value, type, name, operation);
}

/**
 * A crystal class, a geometric crystal class of three dimensions (ITA 2016 Table 3.2.3.1,
 * p. 743), one of 32 singletons, in the order of ITA's Table 3.2.3.2 (pp. 745–769). A key: made
 * by {@link CrystalClass.of} from its symbol, compared by `===`, written as its short
 * Hermann–Mauguin symbol.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.CrystalClass.html |
 * CrystalClass} of the crate.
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

  private constructor(token: typeof GIVEN, symbol: CrystalClassSymbol) {
    if (token !== GIVEN) {
      throw new TypeError('CrystalClass: the keys are the singletons of CrystalClass.of(symbol)');
    }
    this.#symbol = symbol;
    Object.freeze(this);
  }

  /**
   * The 32 crystal classes, in the order of ITA 2016 Table 3.2.3.2 (pp. 745–769).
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
    members.CrystalClassValues.map((symbol) => new CrystalClass(GIVEN, symbol)),
  );

  /**
   * The crystal class that a symbol names, as the crate reads it: a short or full
   * Hermann–Mauguin symbol in any orientation ITA prints (`-62m` is `-6m2`), with spaces, an
   * overbar `¯`, `−` or a combining overline for the minus sign, or a Schoenflies symbol.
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
    return call(() => native.key_compare('CrystalClass', x.#symbol, y.#symbol));
  }

  /**
   * Reads the JSON form, the symbol, back as the singleton, as {@link CrystalClass.of} reads
   * it.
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
   * The short Hermann–Mauguin symbol, which {@link CrystalClass.of} reads.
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
   * Whether the two are the same class, which `===` tells as well.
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
   * The 0-based position in {@link CrystalClass.ALL}.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-1').ordinal(); // => 1
   * ```
   */
  ordinal(): number {
    return call(() => native.key_ordinal('CrystalClass', this.#symbol));
  }

  /**
   * The Schoenflies symbol, subscripts written inline, as ITA 2016 Table 3.2.3.2 prints it
   * (`C3i` for `-3`).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-42m').schoenflies(); // => 'D2d'
   * ```
   */
  schoenflies(): string {
    return call(() => native.crystal_class_schoenflies(this.#symbol));
  }

  /**
   * The Shubnikov symbol of ITC Vol. D Table 1.5.2.3 (pp. 111–112), the overbar of a
   * rotoreflection as the combining overline U+0305 after its digit, `·` for the centred dot.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('mmm').shubnikov(); // => 'm·2:m'
   * ```
   */
  shubnikov(): string {
    return call(() => native.crystal_class_shubnikov(this.#symbol));
  }

  /**
   * Whether the class allows a tensor property: the tensor form of the property has a non-zero
   * component.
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
    return call(() => native.crystal_class_allows_property(this.#symbol, property));
  }

  /**
   * The tensor properties the class allows, in the order of `TensorProperty.ALL`.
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
      call(() => native.crystal_class_allowed_properties(this.#symbol)) as TensorProperty[],
    );
  }

  /**
   * The settings of the class, in their order: those ITA 2016 Table 3.2.3.2 prints, then those
   * of the further orientations of Table 3.2.2.1 (p. 738).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('32').settings().map(String); // => ['3 2 1', '3 1 2', '3 2, rhombohedral axes']
   * ```
   */
  settings(): Setting<CrystalClass>[] {
    return call(() => native.key_settings('CrystalClass', this.#symbol)).map((index) =>
      settingOf(this, index),
    );
  }

  /**
   * The default setting, setting 1 of ITA.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('2/m').defaultSetting().fullSymbol(); // => '1 2/m 1'
   * ```
   */
  defaultSetting(): Setting<CrystalClass> {
    return settingOf(this, call(() => native.key_default_setting('CrystalClass', this.#symbol)));
  }

  /**
   * The setting with the 1-based index.
   *
   * @throws TypeError where `index` is no integer; a `RangeError` for a negative index; a
   * {@link SymcrysError} of the kind `UnknownSetting` for an index of no setting.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').setting(3).toString(); // => '-3 2/m'
   * ```
   */
  setting(index: number): Setting<CrystalClass> {
    return settingOf(
      this,
      call(() => native.key_setting('CrystalClass', this.#symbol, index)),
    );
  }

  /**
   * The setting a query selects: of the settings its symbol names (all, without one), the only
   * one with the axes and the unique axis it gives, or the default where several have them; the
   * default setting without a query.
   *
   * @throws TypeError where the query is no object of the criteria `symbol`, `axes` and
   * `uniqueAxis`; a {@link SymcrysError} of the kind `InvalidInput` for a criterion that does
   * not apply to the class, `Parse` for a symbol of no setting of it, `Ambiguous` for one of
   * several settings without the default.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * const m = CrystalClass.of('m');
   * m.settingWith({ uniqueAxis: 'C' }).fullSymbol(); // => '1 1 m'
   * CrystalClass.of('-3m').settingWith({ axes: 'Rhombohedral' }).axes(); // => 'Rhombohedral'
   * ```
   */
  settingWith(query?: CrystalClassQuery): Setting<CrystalClass> {
    return settingOf(
      this,
      call(() => native.crystal_class_setting_with(this.#symbol, query)),
    );
  }

  /**
   * The order, the number of operations.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-43m').order(); // => 24
   * ```
   */
  order(): number {
    return call(() => native.key_order('CrystalClass', this.#symbol));
  }

  /**
   * The crystal system (ITA 2016 Table 3.2.2.1, p. 738).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').crystalSystem(); // => 'Trigonal'
   * ```
   */
  crystalSystem(): CrystalSystem {
    return call(() => native.crystal_class_crystal_system(this.#symbol)) as CrystalSystem;
  }

  /**
   * The lattice systems the class belongs to (ITA 2016 § 1.3.4.4.2): a trigonal class to the
   * hexagonal and the rhombohedral one.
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
      call(() => native.crystal_class_lattice_systems(this.#symbol)) as LatticeSystem[],
    );
  }

  /**
   * Whether the class holds the inversion.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3').isCentrosymmetric(); // => true
   * ```
   */
  isCentrosymmetric(): boolean {
    return call(() => native.key_is_centrosymmetric('CrystalClass', this.#symbol));
  }

  /**
   * Whether the class is polar: a direction is fixed by every operation (ITA 2016 Table
   * 3.2.2.1, p. 738).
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
    return call(() => native.key_is_polar('CrystalClass', this.#symbol));
  }

  /**
   * Whether the class is enantiomorphic: it holds rotations only.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('432').isEnantiomorphic(); // => true
   * ```
   */
  isEnantiomorphic(): boolean {
    return call(() => native.key_is_enantiomorphic('CrystalClass', this.#symbol));
  }

  /**
   * The Laue class, the class with the inversion added (ITA 2016 Table 3.2.2.1, p. 738).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-6m2').laueClass().toString(); // => '6/mmm'
   * ```
   */
  laueClass(): CrystalClass {
    return crystalClassOf(call(() => native.key_laue_class('CrystalClass', this.#symbol)));
  }
}

/**
 * A plane point group (ITA 2016 Table 3.2.3.1, p. 743), one of 10 singletons. A key: made by
 * {@link PlanePointGroup.of} from its symbol, compared by `===`, written as its symbol.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/plane_point_groups/enum.PlanePointGroup.html |
 * PlanePointGroup} of the crate.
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

  private constructor(token: typeof GIVEN, symbol: PlanePointGroupSymbol) {
    if (token !== GIVEN) {
      throw new TypeError(
        'PlanePointGroup: the keys are the singletons of PlanePointGroup.of(symbol)',
      );
    }
    this.#symbol = symbol;
    Object.freeze(this);
  }

  /**
   * The 10 plane point groups, in the order of ITA 2016 Table 3.2.3.1 (p. 743).
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.ALL.map(String); // => ['1', '2', 'm', '2mm', '4', '4mm', '3', '3m', '6', '6mm']
   * ```
   */
  static readonly ALL: readonly PlanePointGroup[] = Object.freeze(
    members.PlanePointGroupValues.map((symbol) => new PlanePointGroup(GIVEN, symbol)),
  );

  /**
   * The plane point group that a symbol names, as the crate reads it: its symbol, the symbol of
   * one of its settings (`3m1`, `31m`, `11m`) or its full symbol (`2 m m`).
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
   * Compares two plane point groups in the order of {@link PlanePointGroup.ALL}: -1, 0 or 1.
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
    return call(() => native.key_compare('PlanePointGroup', x.#symbol, y.#symbol));
  }

  /**
   * Reads the JSON form, the symbol, back as the singleton, as {@link PlanePointGroup.of} reads
   * it.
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
   * The symbol, which {@link PlanePointGroup.of} reads.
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
   * Whether the two are the same group, which `===` tells as well.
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
   * The 0-based position in {@link PlanePointGroup.ALL}.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('6mm').ordinal(); // => 9
   * ```
   */
  ordinal(): number {
    return call(() => native.key_ordinal('PlanePointGroup', this.#symbol));
  }

  /**
   * The settings of the group, in their order.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').settings().map((s) => s.symbol()); // => ['3m1', '31m']
   * ```
   */
  settings(): Setting<PlanePointGroup>[] {
    return call(() => native.key_settings('PlanePointGroup', this.#symbol)).map((index) =>
      settingOf(this, index),
    );
  }

  /**
   * The default setting, setting 1.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('m').defaultSetting().symbol(); // => 'm'
   * ```
   */
  defaultSetting(): Setting<PlanePointGroup> {
    return settingOf(
      this,
      call(() => native.key_default_setting('PlanePointGroup', this.#symbol)),
    );
  }

  /**
   * The setting with the 1-based index.
   *
   * @throws TypeError where `index` is no integer; a `RangeError` for a negative index; a
   * {@link SymcrysError} of the kind `UnknownSetting` for an index of no setting.
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').setting(2).symbol(); // => '31m'
   * ```
   */
  setting(index: number): Setting<PlanePointGroup> {
    return settingOf(
      this,
      call(() => native.key_setting('PlanePointGroup', this.#symbol, index)),
    );
  }

  /**
   * The setting a query selects: the one its symbol names, the default without a query.
   *
   * @throws TypeError where the query is no object of the criterion `symbol`; a
   * {@link SymcrysError} of the kind `Parse` for a symbol of no setting of the group.
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').settingWith({ symbol: '31m' }).index(); // => 2
   * ```
   */
  settingWith(query?: SymbolQuery): Setting<PlanePointGroup> {
    return settingOf(
      this,
      call(() => native.key_setting_with('PlanePointGroup', this.#symbol, query)),
    );
  }

  /**
   * The order, the number of operations.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('6mm').order(); // => 12
   * ```
   */
  order(): number {
    return call(() => native.key_order('PlanePointGroup', this.#symbol));
  }

  /**
   * The crystal system of the plane (ITA 2016 Table 2.1.1.1, p. 143).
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
      native.plane_point_group_crystal_system(this.#symbol),
    ) as PlaneCrystalSystem;
  }

  /**
   * Whether the group holds the rotation 2, the inversion of the plane.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').isCentrosymmetric(); // => false
   * ```
   */
  isCentrosymmetric(): boolean {
    return call(() => native.key_is_centrosymmetric('PlanePointGroup', this.#symbol));
  }

  /**
   * Whether the group is polar: a direction of the plane is fixed by every operation.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('m').isPolar(); // => true
   * ```
   */
  isPolar(): boolean {
    return call(() => native.key_is_polar('PlanePointGroup', this.#symbol));
  }

  /**
   * Whether the group is enantiomorphic: it holds rotations only.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('4').isEnantiomorphic(); // => true
   * ```
   */
  isEnantiomorphic(): boolean {
    return call(() => native.key_is_enantiomorphic('PlanePointGroup', this.#symbol));
  }

  /**
   * The Laue class, the group with the rotation 2 added.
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
      call(() => native.key_laue_class('PlanePointGroup', this.#symbol)),
    );
  }
}

/**
 * A point group of the line (D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3-1D), `1` or
 * `m`, the reflection of the line: one of 2 singletons. A key: made by {@link LinePointGroup.of}
 * from its symbol, compared by `===`, written as its symbol.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/line_point_groups/enum.LinePointGroup.html |
 * LinePointGroup} of the crate.
 * @example
 * ```ts
 * import { LinePointGroup } from 'symcrys';
 *
 * LinePointGroup.of('m').order(); // => 2
 * ```
 */
export class LinePointGroup {
  readonly #symbol: LinePointGroupSymbol;

  private constructor(token: typeof GIVEN, symbol: LinePointGroupSymbol) {
    if (token !== GIVEN) {
      throw new TypeError(
        'LinePointGroup: the keys are the singletons of LinePointGroup.of(symbol)',
      );
    }
    this.#symbol = symbol;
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
    members.LinePointGroupValues.map((symbol) => new LinePointGroup(GIVEN, symbol)),
  );

  /**
   * The point group of the line that a symbol names, as the crate reads it.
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
   * Compares two point groups of the line in the order of {@link LinePointGroup.ALL}: -1, 0
   * or 1.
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
    return call(() => native.key_compare('LinePointGroup', x.#symbol, y.#symbol));
  }

  /**
   * Reads the JSON form, the symbol, back as the singleton, as {@link LinePointGroup.of} reads
   * it.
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
   * The symbol, which {@link LinePointGroup.of} reads.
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
   * Whether the two are the same group, which `===` tells as well.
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
   * The 0-based position in {@link LinePointGroup.ALL}.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').ordinal(); // => 1
   * ```
   */
  ordinal(): number {
    return call(() => native.key_ordinal('LinePointGroup', this.#symbol));
  }

  /**
   * The settings of the group, one each.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').settings().length; // => 1
   * ```
   */
  settings(): Setting<LinePointGroup>[] {
    return call(() => native.key_settings('LinePointGroup', this.#symbol)).map((index) =>
      settingOf(this, index),
    );
  }

  /**
   * The default setting, the only one.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').defaultSetting().isDefault(); // => true
   * ```
   */
  defaultSetting(): Setting<LinePointGroup> {
    return settingOf(
      this,
      call(() => native.key_default_setting('LinePointGroup', this.#symbol)),
    );
  }

  /**
   * The setting with the 1-based index.
   *
   * @throws TypeError where `index` is no integer; a `RangeError` for a negative index; a
   * {@link SymcrysError} of the kind `UnknownSetting` for an index of no setting.
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('1').setting(1).symbol(); // => '1'
   * ```
   */
  setting(index: number): Setting<LinePointGroup> {
    return settingOf(
      this,
      call(() => native.key_setting('LinePointGroup', this.#symbol, index)),
    );
  }

  /**
   * The setting a query selects: the one its symbol names, the default without a query.
   *
   * @throws TypeError where the query is no object of the criterion `symbol`; a
   * {@link SymcrysError} of the kind `Parse` for a symbol of no setting of the group.
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').settingWith({ symbol: 'm' }).isDefault(); // => true
   * ```
   */
  settingWith(query?: SymbolQuery): Setting<LinePointGroup> {
    return settingOf(
      this,
      call(() => native.key_setting_with('LinePointGroup', this.#symbol, query)),
    );
  }

  /**
   * The order, the number of operations.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('1').order(); // => 1
   * ```
   */
  order(): number {
    return call(() => native.key_order('LinePointGroup', this.#symbol));
  }

  /**
   * Whether the group holds the inversion of the line, its reflection.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').isCentrosymmetric(); // => true
   * ```
   */
  isCentrosymmetric(): boolean {
    return call(() => native.key_is_centrosymmetric('LinePointGroup', this.#symbol));
  }

  /**
   * Whether the group is polar: the direction of the line is fixed by every operation.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('1').isPolar(); // => true
   * ```
   */
  isPolar(): boolean {
    return call(() => native.key_is_polar('LinePointGroup', this.#symbol));
  }

  /**
   * Whether the group is enantiomorphic: it holds rotations only.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').isEnantiomorphic(); // => false
   * ```
   */
  isEnantiomorphic(): boolean {
    return call(() => native.key_is_enantiomorphic('LinePointGroup', this.#symbol));
  }

  /**
   * The Laue class, the group with the reflection added: `m`.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('1').laueClass().toString(); // => 'm'
   * ```
   */
  laueClass(): LinePointGroup {
    return linePointGroupOf(call(() => native.key_laue_class('LinePointGroup', this.#symbol)));
  }
}

/**
 * The key of a group of a family of the catalogue: one value per group, in the order of its
 * family, a singleton of its class.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/trait.CatalogueKey.html | CatalogueKey} of
 * the crate.
 * @example
 * ```ts
 * import { CrystalClass, PlanePointGroup } from 'symcrys';
 * import type { CatalogueKey } from 'symcrys';
 *
 * const keys: CatalogueKey[] = [CrystalClass.of('m'), PlanePointGroup.of('m')];
 * keys.map((k) => k.ordinal()); // => [3, 2]
 * ```
 */
export type CatalogueKey = CrystalClass | PlanePointGroup | LinePointGroup;

/**
 * The key of a point group of the catalogue, of a family of groups without translations.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/trait.PointGroupKey.html | PointGroupKey}
 * of the crate.
 * @example
 * ```ts
 * import { LinePointGroup } from 'symcrys';
 * import type { PointGroupKey } from 'symcrys';
 *
 * const key: PointGroupKey = LinePointGroup.of('m');
 * key.defaultSetting().operations().length; // => 2
 * ```
 */
export type PointGroupKey = CrystalClass | PlanePointGroup | LinePointGroup;

/** The singletons by their symbols. */
const CRYSTAL_CLASSES = new Map(CrystalClass.ALL.map((k) => [k.toString(), k]));
const PLANE_POINT_GROUPS = new Map(PlanePointGroup.ALL.map((k) => [k.toString(), k]));
const LINE_POINT_GROUPS = new Map(LinePointGroup.ALL.map((k) => [k.toString(), k]));

/** The singleton of a symbol the crate writes. */
function singleton<K>(keys: ReadonlyMap<string, K>, symbol: string, family: Family): K {
  const key = keys.get(symbol);
  if (key === undefined) {
    // The crate writes the symbols that `crates/members.txt` holds, which the test of the
    // mapping holds to the crate.
    throw new RangeError(`${family}: the crate wrote '${symbol}', which names no key of the package`);
  }
  return key;
}

/** The crystal class of a symbol the crate writes. */
export function crystalClassOf(symbol: string): CrystalClass {
  return singleton(CRYSTAL_CLASSES, symbol, 'CrystalClass');
}

/** The plane point group of a symbol the crate writes. */
export function planePointGroupOf(symbol: string): PlanePointGroup {
  return singleton(PLANE_POINT_GROUPS, symbol, 'PlanePointGroup');
}

/** The point group of the line of a symbol the crate writes. */
export function linePointGroupOf(symbol: string): LinePointGroup {
  return singleton(LINE_POINT_GROUPS, symbol, 'LinePointGroup');
}

/** The key of the family of a symbol the crate writes. */
export function keyOf(family: Family, symbol: string): CatalogueKey {
  switch (family) {
    case 'CrystalClass':
      return crystalClassOf(symbol);
    case 'PlanePointGroup':
      return planePointGroupOf(symbol);
    case 'LinePointGroup':
      return linePointGroupOf(symbol);
  }
}

/** The family of a key. */
export function familyOf(key: CatalogueKey): Family {
  if (key instanceof CrystalClass) return 'CrystalClass';
  if (key instanceof PlanePointGroup) return 'PlanePointGroup';
  return 'LinePointGroup';
}

/** The family of the class of keys that a caller passes as `name` to `operation`: a `TypeError`
 * for a value that is no class of keys. */
export function familyOfType(type: unknown, name: string, operation: string): Family {
  if (type === CrystalClass) return 'CrystalClass';
  if (type === PlanePointGroup) return 'PlanePointGroup';
  if (type === LinePointGroup) return 'LinePointGroup';
  throw new TypeError(
    `${operation}: ${name} must be a class of keys, such as CrystalClass, not ${describe(type)}`,
  );
}

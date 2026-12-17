// The groups with translations of a caller (`crates/MAPPING.md`, "Groups of a caller and their
// identification", rule Q, decision 16): `AffineGroup`, closed modulo the lattice once when it is
// made, and `PointGroupMap`, the map of a group onto its point group, which hold the crate's value
// in the WebAssembly module, released by the garbage collector, and write the data they were made
// from as their JSON form; and the group identified, `AffineIdentified`, a result that holds the
// data the crate gave.

import * as native from '../pkg/symcrys_wasm.js';
import type { HeldAffineGroup, HeldPointGroupMap } from '../pkg/symcrys_wasm.js';
import { entriesOf, exactness, instance, jsonObject, options as optionsOf } from './arguments.js';
import { keyAndSetting } from './cartesian.js';
import { CoordinateChange, readChange } from './change.js';
import { affineDescriptionsOf } from './descriptions.js';
import type { AffineOperationDescription } from './descriptions.js';
import { call, within } from './errors.js';
import { Flat } from './flat.js';
import { Hkl, Uvw } from './indices.js';
import type {
  AffineGroupKey,
  CrystalClass,
  Family,
  LineGroup,
  LinePointGroup,
  PlaneGroup,
  PlanePointGroup,
} from './keys.js';
import { AFFINE_FAMILIES, DIMENSIONS, familyOf, familyOfType, keyOf } from './keys.js';
import { SymOp, operationsInput, operationsOf } from './operations.js';
import type { AffineOp, PointOp } from './operations.js';
import type { Rational } from './rational.js';
import { settingOf } from './setting.js';
import type { Setting } from './setting.js';
import { identifiedOf, indicesOf, orbitOf, sameNumbers, siteSymmetryOf } from './sites.js';
import type { Identified, OrbitEntry, Point, SiteSymmetry } from './sites.js';
import { GIVEN, describe, given } from './values.js';
import { vectorInput } from './vectors.js';

/** The operations a caller passes as `name` to `operation`: an array of `SymOp`s, as the native
 * module reads them. */
function operationsArgument(value: unknown, name: string, operation: string): Float64Array {
  if (!Array.isArray(value)) {
    throw new TypeError(`${operation}: ${name} must be an array of SymOps, not ${describe(value)}`);
  }
  const ops = entriesOf(value).map((op, i) => instance(op, SymOp, `operation ${i} of ${name}`, operation) as AffineOp);
  return operationsInput(ops, name, operation);
}

/** The kind of a point a caller passes to `operation`, as the native module reads it. */
function pointKind(x: unknown, operation: string): 'exact' | 'float' {
  if (!Array.isArray(x)) {
    throw new TypeError(
      `${operation}: the point must be an array of Rationals or of numbers, not ${describe(x)}`,
    );
  }
  return exactness(x, 'the point', operation);
}

/**
 * The exact operations of a caller in the basis of a lattice whose translations are ℤᴺ, as a
 * group modulo ℤᴺ, of one, two or three dimensions: in the plane a plane group, for instance the
 * operations of a pattern. The group is closed once, modulo ℤᴺ, when it is made, then asked for
 * its point group and its group of the catalogue, the site symmetry and the orbit of a point and
 * the descriptions of its operations. It holds the crate's group in the WebAssembly module, which
 * the garbage collector releases.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.AffineGroup.html | AffineGroup} of
 * the crate.
 * @example
 * ```ts
 * import { AffineGroup, Rational, SymOp } from 'symcrys';
 *
 * // A glide reflection x+1/2,-y generates pg, two operations modulo ℤ².
 * const group = new AffineGroup([new SymOp([[1, 0], [0, -1]], [new Rational(1, 2), Rational.ZERO])]);
 * group.reducedOperations().map(String); // => ['x,y', 'x+1/2,-y']
 * group.spaceGroup().key().toString(); // => 'pg'
 * ```
 */
export class AffineGroup {
  readonly #held: HeldAffineGroup;

  /**
   * The group the operations generate modulo ℤᴺ: where the list is the whole group already, each
   * element once modulo ℤᴺ, the elements keep its order; otherwise the identity, the operations
   * of the list that are new, then products in the order they are found. The operations are
   * affine, of one dimension, without time reversal. The list gives the dimension, so that an
   * empty list is refused: the group 1, whose generators are none (p1, `generators()` of its
   * setting), is made of the identity, `SymOp.identity(n, { affine: true })`, or of the
   * operations of its setting, `operations()`.
   *
   * @throws TypeError where the operations are no array of affine `SymOp`s without time
   * reversal; a `RangeError` for an empty list, which gives no dimension, or operations of
   * different dimensions; a {@link SymcrysError} of the kind `OrderExceeded` for a group of more
   * elements modulo ℤᴺ than the bound of the crate (an infinite group, a translation of a large
   * denominator), `Overflow` where an entry of a product does not fit.
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup } from 'symcrys';
   *
   * // The operations of p4mm (ITA 2016, p. 187), the whole group.
   * const group = new AffineGroup(PlaneGroup.of('p4mm').defaultSetting().operations());
   * [group.isComplete(), group.reducedOperations().length]; // => [true, 8]
   * ```
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup, SymOp } from 'symcrys';
   *
   * // p1 has no generators: its group is made of the identity.
   * PlaneGroup.of('p1').defaultSetting().generators().length; // => 0
   * new AffineGroup([SymOp.identity(2, { affine: true })]).spaceGroup().key().toString(); // => 'p1'
   * ```
   */
  constructor(operations: readonly AffineOp[]);
  constructor(...args: unknown[]) {
    this.#held =
      args[0] === GIVEN
        ? (args[1] as HeldAffineGroup)
        : call(() => native.affine_group_new(operationsArgument(args[0], 'the operations', 'AffineGroup'), false));
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link AffineGroup.toJSON} writes, `{ operations }`, the operations
   * the group was made from, and makes the group again, as the constructor does.
   *
   * @throws TypeError where `json` is no object of the operations; the errors of
   * {@link SymOp.fromJSON} and of the constructor.
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup } from 'symcrys';
   *
   * const group = new AffineGroup(PlaneGroup.of('p2mg').defaultSetting().generators());
   * AffineGroup.fromJSON(JSON.parse(JSON.stringify(group))).equals(group); // => true
   * ```
   */
  static fromJSON(json: unknown): AffineGroup {
    const operation = 'AffineGroup.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(json, 'AffineGroup', '{ operations }', operation);
      const listed = fields['operations'];
      if (!Array.isArray(listed)) {
        throw new TypeError(`${operation}: operations must be an array, not ${describe(listed)}`);
      }
      const ops = operationsInput(
        entriesOf(listed).map((op) => SymOp.fromJSON(op)),
        'the operations',
        operation,
      );
      return given(AffineGroup, call(() => native.affine_group_new(ops, true)));
    });
  }

  /**
   * The operations as the caller gave them.
   *
   * @example
   * ```ts
   * import { AffineGroup, Rational, SymOp } from 'symcrys';
   *
   * new AffineGroup([new SymOp([[-1]], [new Rational(1, 2)])]).operations().map(String); // => ['-x+1/2']
   * ```
   */
  operations(): AffineOp[] {
    return operationsOf(call(() => this.#held.operations())) as AffineOp[];
  }

  /**
   * The elements of the group, each with its translation reduced modulo ℤᴺ into [0, 1)ᴺ, in the
   * order of the caller's list where it is the whole group, otherwise in the order of the
   * closure; the indices of site symmetries and orbits of points refer to them.
   *
   * @example
   * ```ts
   * import { AffineGroup, Rational, SymOp } from 'symcrys';
   *
   * new AffineGroup([new SymOp([[-1]], [new Rational(3, 2)])]).reducedOperations().map(String); // => ['x', '-x+1/2']
   * ```
   */
  reducedOperations(): AffineOp[] {
    return operationsOf(call(() => this.#held.reduced_operations())) as AffineOp[];
  }

  /**
   * Whether the caller's list is the whole group, each element once modulo ℤᴺ, so that the
   * indices of {@link AffineGroup.reducedOperations} are those of the list.
   *
   * @example
   * ```ts
   * import { AffineGroup, Rational, SymOp } from 'symcrys';
   *
   * new AffineGroup([new SymOp([[-1]], [Rational.ZERO])]).isComplete(); // => false
   * ```
   */
  isComplete(): boolean {
    return this.#held.is_complete();
  }

  /**
   * The descriptions of the elements of the group, in the order of
   * {@link AffineGroup.reducedOperations}, as {@link SymOp.describe} gives them, without a
   * setting.
   *
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup } from 'symcrys';
   *
   * // p2mg: (3) m 1/4,y and (4) a x,0 (ITA 2016, p. 182).
   * const group = new AffineGroup(PlaneGroup.of('p2mg').defaultSetting().operations());
   * group.describeOperations().map((d) => [d.kind, String(d.location)]); // => [['Identity', 'undefined'], ['Rotation', '0,0'], ['Reflection', '1/4,y'], ['GlideReflection', 'x,0']]
   * ```
   */
  describeOperations(): AffineOperationDescription[] {
    return affineDescriptionsOf(call(() => this.#held.describe_operations()));
  }

  /**
   * The point group of the linear parts, identified as a point group of the catalogue of the
   * dimension, with the change of basis (P, 0) that carries its default setting onto them and
   * the correspondence of the operations of the point group (those of
   * {@link AffineGroup.pointGroupMap}).
   *
   * @throws a {@link SymcrysError} of the kind `Overflow` where an entry of the change does not
   * fit.
   * @example
   * ```ts
   * import { AffineGroup, Rational, SymOp } from 'symcrys';
   *
   * // The threefold rotation of the plane in the hexagonal basis: 3.
   * new AffineGroup([new SymOp([[0, -1], [1, -1]], [Rational.ZERO, Rational.ZERO])]).pointGroup().key().toString(); // => '3'
   * ```
   */
  pointGroup(): Identified<CrystalClass> | Identified<PlanePointGroup> | Identified<LinePointGroup> {
    return identifiedOf(call(() => this.#held.point_group())) as
      | Identified<CrystalClass>
      | Identified<PlanePointGroup>
      | Identified<LinePointGroup>;
  }

  /**
   * The group of the catalogue with the lattice of full rank, a plane group or a group of the
   * line, with the change of coordinates (P, p) that carries its default setting onto the
   * operations and the correspondence of the elements.
   *
   * @throws a `RangeError` for a group of space, of which the crate has no family yet; a
   * {@link SymcrysError} of the kind `NotConventional` for operations that no change carries
   * from a group of the catalogue, `Overflow` where a value of the change does not fit.
   * @example
   * ```ts
   * import { AffineGroup, CoordinateChange, PlaneGroup, Rational } from 'symcrys';
   *
   * // p2mg with its origin moved to 3/4,0, on a mirror line; the translation (1/2, 0) maps p2mg
   * // onto itself, so that the least origin is 1/4,0.
   * const change = new CoordinateChange([[Rational.ONE, Rational.ZERO], [Rational.ZERO, Rational.ONE]], [new Rational(3, 4), Rational.ZERO]);
   * const ops = PlaneGroup.of('p2mg').defaultSetting().operations().map((op) => op.transformed(change));
   * const found = new AffineGroup(ops).spaceGroup();
   * [found.key().toString(), found.setting()]; // => ['p2mg', undefined]
   * found.change().originShift().map(String); // => ['1/4', '0']
   * ```
   */
  spaceGroup(): AffineIdentified<PlaneGroup> | AffineIdentified<LineGroup> {
    return affineIdentifiedOf(call(() => this.#held.space_group())) as
      | AffineIdentified<PlaneGroup>
      | AffineIdentified<LineGroup>;
  }

  /**
   * The site symmetry of a point, with indices into {@link AffineGroup.reducedOperations}: of an
   * exact point decided exactly, of a point in floating point within the tolerance, the point set
   * onto its symmetry element. Its group holds each element (W, w) with the lattice translation t
   * that makes it fix the point, (W, w + t).
   *
   * @throws TypeError where the point is no array of `Rational`s or of numbers, or a mix, or a
   * tolerance is given with an exact point; a `RangeError` for a point of another dimension; a
   * {@link SymcrysError} of the kind `NotFinite` for a coordinate that is not finite,
   * `InvalidTolerance` for a tolerance that cannot hold, `Overflow` where a lattice translation
   * does not fit.
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup, Rational } from 'symcrys';
   *
   * // The point 1/2,0 of p4mm: the position c of site symmetry 2mm. (ITA 2016, p. 186.)
   * const group = new AffineGroup(PlaneGroup.of('p4mm').defaultSetting().operations());
   * const site = group.siteSymmetry([new Rational(1, 2), Rational.ZERO]);
   * [site.multiplicity, site.pointGroup().key().toString()]; // => [2, '2mm']
   * ```
   */
  siteSymmetry(x: readonly Rational[]): SiteSymmetry<readonly Rational[], AffineOp>;
  siteSymmetry(x: readonly number[], options?: { readonly tolerance?: number | undefined }): SiteSymmetry<readonly number[], AffineOp>;
  siteSymmetry(x: Point, options?: { readonly tolerance?: number | undefined }): SiteSymmetry<Point, AffineOp> {
    const operation = 'AffineGroup.siteSymmetry';
    const kind = pointKind(x, operation);
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    const point = vectorInput(kind, x, 'the point', operation);
    return siteSymmetryOf(kind, call(() => this.#held.site_symmetry(kind, point, tolerance))) as SiteSymmetry<
      Point,
      AffineOp
    >;
  }

  /**
   * The orbit of a point, with indices into {@link AffineGroup.reducedOperations}: one entry per
   * coset of its site symmetry, each with the image in [0, 1)ᴺ of the point (set onto its
   * element first, for a point in floating point) and the elements of the coset.
   *
   * @throws The errors of {@link AffineGroup.siteSymmetry}, and a {@link SymcrysError} of the kind
   * `Overflow` where an image does not fit.
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup, Rational } from 'symcrys';
   *
   * // The position c of p2mg, 1/4,y; 3/4,-y (ITA 2016, p. 182), at y = 1/3.
   * const group = new AffineGroup(PlaneGroup.of('p2mg').defaultSetting().operations());
   * group.orbit([new Rational(1, 4), new Rational(1, 3)]).map((e) => e.image.map(String).join(',')); // => ['1/4,1/3', '3/4,2/3']
   * ```
   */
  orbit(x: readonly Rational[]): OrbitEntry<readonly Rational[]>[];
  orbit(x: readonly number[], options?: { readonly tolerance?: number | undefined }): OrbitEntry<readonly number[]>[];
  orbit(x: Point, options?: { readonly tolerance?: number | undefined }): OrbitEntry<Point>[] {
    const operation = 'AffineGroup.orbit';
    const kind = pointKind(x, operation);
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    const point = vectorInput(kind, x, 'the point', operation);
    return orbitOf(kind, call(() => this.#held.orbit(kind, point, tolerance))) as OrbitEntry<Point>[];
  }

  /**
   * The point group and the map of the elements onto it, (W, w) ↦ W: the questions of lattice
   * directions and faces are asked of it.
   *
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup } from 'symcrys';
   *
   * // c2mm: four linear parts, each the part of two elements modulo ℤ².
   * const map = new AffineGroup(PlaneGroup.of('c2mm').defaultSetting().operations()).pointGroupMap();
   * map.correspondence(); // => [0, 1, 2, 3, 0, 1, 2, 3]
   * ```
   */
  pointGroupMap(): PointGroupMap {
    return given(PointGroupMap, this.#held.point_group_map(), () => this.reducedOperations());
  }

  /**
   * The JSON form: the operations as the caller gave them, which {@link AffineGroup.fromJSON}
   * reads.
   *
   * @example
   * ```ts
   * import { AffineGroup, Rational, SymOp } from 'symcrys';
   *
   * JSON.stringify(new AffineGroup([new SymOp([[-1]], [Rational.ZERO])])); // => '{"operations":[{"linear":[[-1]],"translation":[{"numerator":0,"denominator":1}]}]}'
   * ```
   */
  toJSON(): { operations: readonly AffineOp[] } {
    return { operations: this.operations() };
  }

  /**
   * Whether the two groups were made from the same operations of the caller; groups of
   * different dimensions never are.
   *
   * @throws TypeError where `other` is no `AffineGroup`.
   * @example
   * ```ts
   * import { AffineGroup, Rational, SymOp } from 'symcrys';
   *
   * const op = new SymOp([[-1]], [Rational.ZERO]);
   * new AffineGroup([op]).equals(new AffineGroup([op])); // => true
   * new AffineGroup([op]).equals(new AffineGroup([SymOp.identity(1, { affine: true }), op])); // => false
   * ```
   */
  equals(other: AffineGroup): boolean {
    const o = instance(other, AffineGroup, 'other', 'AffineGroup.equals');
    return this.#held.equals(o.#held);
  }
}

/** The map the native module holds (`HeldPointGroupMap`), the result of a call of the crate,
 * with the operations of the group whose map it is; taken as `unknown`, so that the declarations
 * name no type of the native module. */
export function pointGroupMapOf(held: unknown, group: () => readonly AffineOp[]): PointGroupMap {
  return given(PointGroupMap, held as HeldPointGroupMap, group);
}

/**
 * The point group of a group with translations and the map of its operations onto it,
 * (W, w) ↦ W: the image of the homomorphism onto the linear parts, with the correspondence of
 * the operations of the group and the cosets of its translations (ITA 2016 § 1.3.3, pp. 28–30).
 * The questions of lattice directions and faces of the group are asked of it. It holds the
 * crate's value in the WebAssembly module, which the garbage collector releases; the map of a
 * setting ({@link Setting.pointGroupMap}) is static data of the crate.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.PointGroupMap.html | PointGroupMap}
 * of the crate.
 * @example
 * ```ts
 * import { PlaneGroup, Uvw } from 'symcrys';
 *
 * // c2mm: the direction [01] lies on the mirror line x = 0, the operation -x,y.
 * const map = PlaneGroup.of('c2mm').defaultSetting().pointGroupMap();
 * map.siteSymmetry(new Uvw(0, 1)).operations; // => [0, 2]
 * ```
 */
export class PointGroupMap {
  readonly #held: HeldPointGroupMap;
  readonly #group: () => readonly AffineOp[];

  private constructor(token: typeof GIVEN, held: HeldPointGroupMap, group: () => readonly AffineOp[]) {
    if (token !== GIVEN) {
      throw new TypeError(
        'PointGroupMap: the map is given by pointGroupMap() of a setting of a group with translations or of an AffineGroup',
      );
    }
    this.#held = held;
    this.#group = group;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link PointGroupMap.toJSON} writes, `{ group }`, the operations of
   * the group whose map it is, and makes the map again of their {@link AffineGroup}.
   *
   * @throws TypeError where `json` is no object of the operations of the group; the errors of
   * {@link SymOp.fromJSON} and of the constructor of {@link AffineGroup}.
   * @example
   * ```ts
   * import { PlaneGroup, PointGroupMap } from 'symcrys';
   *
   * const map = PlaneGroup.of('p4gm').defaultSetting().pointGroupMap();
   * PointGroupMap.fromJSON(JSON.parse(JSON.stringify(map))).equals(map); // => true
   * ```
   */
  static fromJSON(json: unknown): PointGroupMap {
    const operation = 'PointGroupMap.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(json, 'PointGroupMap', '{ group }', operation);
      const listed = fields['group'];
      if (!Array.isArray(listed)) {
        throw new TypeError(`${operation}: group must be an array, not ${describe(listed)}`);
      }
      const ops = operationsInput(
        entriesOf(listed).map((op) => SymOp.fromJSON(op)),
        'the group',
        operation,
      );
      return given(AffineGroup, call(() => native.affine_group_new(ops, true))).pointGroupMap();
    });
  }

  /**
   * The site symmetry of a lattice direction or a face (an edge in the plane) under the point
   * group, exactly, with indices into {@link PointGroupMap.operations}.
   *
   * @throws TypeError where the direction is no `Uvw` or `Hkl`; a `RangeError` for one of
   * another dimension; a {@link SymcrysError} of the kind `ZeroVector` for the zero vector.
   * @example
   * ```ts
   * import { Hkl, PlaneGroup } from 'symcrys';
   *
   * // The edge (10) of p4mm: on the mirror line, two operations of eight, four edges.
   * const site = PlaneGroup.of('p4mm').defaultSetting().pointGroupMap().siteSymmetry(new Hkl(1, 0));
   * [site.operations.length, site.multiplicity]; // => [2, 4]
   * ```
   */
  siteSymmetry(direction: Uvw): SiteSymmetry<Uvw, PointOp>;
  siteSymmetry(direction: Hkl): SiteSymmetry<Hkl, PointOp>;
  siteSymmetry(direction: Uvw | Hkl): SiteSymmetry<Uvw | Hkl, PointOp> {
    const operation = 'PointGroupMap.siteSymmetry';
    const [kind, type] = directionKind(direction, operation);
    const indices = vectorInput('indices', direction.indices, 'the indices of the direction', operation);
    return siteSymmetryOf(type, call(() => this.#held.site_symmetry(kind, indices))) as SiteSymmetry<
      Uvw | Hkl,
      PointOp
    >;
  }

  /**
   * The orbit of a lattice direction or a face under the point group, exactly: the distinct
   * images, the given one first, each with the operations of the point group that map it onto
   * the entry.
   *
   * @throws The errors of {@link PointGroupMap.siteSymmetry}, and a {@link SymcrysError} of the
   * kind `Overflow` where an image does not fit.
   * @example
   * ```ts
   * import { LineGroup, Uvw } from 'symcrys';
   *
   * LineGroup.of('pm').defaultSetting().pointGroupMap().orbit(new Uvw(1)).map((e) => String(e.image)); // => ['[1]', '[-1]']
   * ```
   */
  orbit(direction: Uvw): OrbitEntry<Uvw>[];
  orbit(direction: Hkl): OrbitEntry<Hkl>[];
  orbit(direction: Uvw | Hkl): OrbitEntry<Uvw | Hkl>[] {
    const operation = 'PointGroupMap.orbit';
    const [kind, type] = directionKind(direction, operation);
    const indices = vectorInput('indices', direction.indices, 'the indices of the direction', operation);
    return orbitOf(type, call(() => this.#held.orbit(kind, indices))) as OrbitEntry<Uvw | Hkl>[];
  }

  /**
   * The operations of the point group, the matrices W in the basis of the group, in the order in
   * which the operations of the group first reach them; of a setting of the catalogue those of
   * the setting of its point group.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p2mg').defaultSetting().pointGroupMap().operations().map(String); // => ['x,y', '-x,-y', '-x,y', 'x,-y']
   * ```
   */
  operations(): PointOp[] {
    return operationsOf(call(() => this.#held.operations())) as PointOp[];
  }

  /**
   * For each operation of the group, in its order, the 0-based index into
   * {@link PointGroupMap.operations} of its linear part.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('cm').defaultSetting().pointGroupMap().correspondence(); // => [0, 1, 0, 1]
   * ```
   */
  correspondence(): readonly number[] {
    return Flat.read(call(() => this.#held.correspondence()), (r) => r.numbers());
  }

  /**
   * The coset of the translations that the operation `index` of the point group corresponds to:
   * the 0-based indices of the operations of the group with that linear part, in their order;
   * none for an index that is no operation of the point group.
   *
   * @throws TypeError where `index` is no integer; a `RangeError` for a negative one; a
   * {@link SymcrysError} of the kind `Overflow` beyond 2⁵³ − 1.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('c2mm').defaultSetting().pointGroupMap().coset(2); // => [2, 6]
   * ```
   */
  coset(index: number): readonly number[] {
    return Flat.read(call(() => this.#held.coset(index)), (r) => r.numbers());
  }

  /**
   * The JSON form: the operations of the group whose map it is, its elements, which
   * {@link PointGroupMap.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * JSON.stringify(LineGroup.of('p1').defaultSetting().pointGroupMap()); // => '{"group":[{"linear":[[1]],"translation":[{"numerator":0,"denominator":1}]}]}'
   * ```
   */
  toJSON(): { group: readonly AffineOp[] } {
    return { group: this.#group() };
  }

  /**
   * Whether the two are the same map: the same operations of the point group and the same
   * correspondence; maps of different dimensions never are.
   *
   * @throws TypeError where `other` is no `PointGroupMap`.
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup } from 'symcrys';
   *
   * const setting = PlaneGroup.of('p6mm').defaultSetting();
   * setting.pointGroupMap().equals(new AffineGroup(setting.operations()).pointGroupMap()); // => true
   * ```
   */
  equals(other: PointGroupMap): boolean {
    const o = instance(other, PointGroupMap, 'other', 'PointGroupMap.equals');
    return this.#held.equals(o.#held);
  }
}

/** The kind of a direction a caller passes to `operation`, as the native module reads it, and
 * its class, as the JSON forms name it. */
function directionKind(direction: unknown, operation: string): ['uvw', 'Uvw'] | ['hkl', 'Hkl'] {
  if (direction instanceof Uvw) return ['uvw', 'Uvw'];
  if (direction instanceof Hkl) return ['hkl', 'Hkl'];
  throw new TypeError(`${operation}: the direction must be an instance of Uvw or of Hkl, not ${describe(direction)}`);
}

/** The group identified of a result of the crate: its family, the ordinal of its key, the index
 * of its setting where it has one, the change and the correspondence. */
export function affineIdentifiedOf(data: Float64Array): AffineIdentified<AffineGroupKey> {
  return Flat.read(data, (r) => {
    const key = keyOf(r.text() as Family, r.number()) as AffineGroupKey;
    const setting = r.option((t) => t.number());
    const change = readChange(r);
    return given(
      AffineIdentified,
      key,
      setting === undefined ? undefined : settingOf(key, setting),
      change,
      r.numbers(),
    ) as AffineIdentified<AffineGroupKey>;
  });
}

/**
 * A group with translations of the catalogue identified from a caller's operations in the basis
 * of a lattice: its key, the setting whose operations the group's are modulo the lattice, the
 * change of coordinates (P, p) that carries the default setting onto them, and the
 * correspondence of the elements. `K` is the type of the key. A result that holds the data the
 * crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.AffineIdentified.html |
 * AffineIdentified} of the crate.
 * @example
 * ```ts
 * import { AffineGroup, PlaneGroup } from 'symcrys';
 *
 * const found = new AffineGroup(PlaneGroup.of('p4gm').defaultSetting().operations()).spaceGroup();
 * [found.key().toString(), found.setting()?.isDefault()]; // => ['p4gm', true]
 * ```
 */
export class AffineIdentified<K extends AffineGroupKey> {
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
      throw new TypeError('AffineIdentified: a group is identified by the crate, as spaceGroup() of an AffineGroup');
    }
    this.#key = key;
    this.#setting = setting;
    this.#change = change;
    this.#correspondence = correspondence;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link AffineIdentified.toJSON} writes, `{ key, setting?, change,
   * correspondence }`, in the family `type`: the key and the setting as their JSON forms, the
   * change as that of a `CoordinateChange`.
   *
   * @throws TypeError where `type` is no class of keys of groups with translations or `json` no
   * object of the fields of their types; a `RangeError` for a change of another dimension than
   * the family, a setting of another key, a correspondence that is no list of operations of the
   * default setting; a {@link SymcrysError} of the kind `Overflow` for an index beyond 2⁵³ − 1;
   * the errors of the `fromJSON` of the key, {@link Setting.fromJSON} and
   * {@link CoordinateChange.fromJSON}.
   * @example
   * ```ts
   * import { AffineGroup, AffineIdentified, LineGroup } from 'symcrys';
   *
   * const found = new AffineGroup(LineGroup.of('pm').defaultSetting().operations()).spaceGroup();
   * AffineIdentified.fromJSON(LineGroup, JSON.parse(JSON.stringify(found))).equals(found); // => true
   * ```
   */
  static fromJSON<K extends AffineGroupKey>(type: { readonly prototype: K }, json: unknown): AffineIdentified<K> {
    const operation = 'AffineIdentified.fromJSON';
    return within(operation, () => {
      const family = familyOfType(type, 'the class of keys', operation);
      if (!AFFINE_FAMILIES.includes(family)) {
        throw new TypeError(`${operation}: the class of keys is one of groups with translations, not ${family}`);
      }
      const fields = jsonObject(json, 'AffineIdentified', '{ key, setting?, change, correspondence }', operation);
      const { key, setting } = keyAndSetting<K>(type, family, fields, operation);
      const change = CoordinateChange.fromJSON(fields['change']);
      const dimension = DIMENSIONS[family];
      if (change.linearPart().length !== dimension) {
        throw new RangeError(
          `${operation}: the change is of dimension ${change.linearPart().length}, the groups of ` +
            `the family of dimension ${dimension}`,
        );
      }
      const correspondence = indicesOf(fields['correspondence'], 'correspondence', operation);
      const count = key.defaultSetting().operations().length;
      if (correspondence.length === 0 || correspondence.some((i) => i >= count)) {
        throw new RangeError(
          `${operation}: the correspondence holds, for each element of the group, the index of an ` +
            `operation of the default setting of ${String(key)}, from 0 to ${count - 1}`,
        );
      }
      return given(AffineIdentified, key, setting, change, correspondence) as AffineIdentified<K>;
    });
  }

  /**
   * The group of the catalogue.
   *
   * @example
   * ```ts
   * import { AffineGroup, LineGroup } from 'symcrys';
   *
   * new AffineGroup(LineGroup.of('pm').defaultSetting().operations()).spaceGroup().key().toString(); // => 'pm'
   * ```
   */
  key(): K {
    return this.#key;
  }

  /**
   * The setting whose operations the group's are modulo the lattice; `undefined` for the group
   * with another origin or in another orientation.
   *
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup } from 'symcrys';
   *
   * new AffineGroup(PlaneGroup.of('p31m').defaultSetting().operations()).spaceGroup().setting()?.toString(); // => 'p 3 1 m'
   * ```
   */
  setting(): Setting<K> | undefined {
    return this.#setting;
  }

  /**
   * A change of coordinates (P, p) that carries the default setting onto the caller's
   * operations: each element of the group is, modulo the lattice, an operation of the default
   * setting changed by it. It is unique only up to an element of the affine normaliser of the
   * group.
   *
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup } from 'symcrys';
   *
   * new AffineGroup(PlaneGroup.of('p2').defaultSetting().operations()).spaceGroup().change().originShift().map(String); // => ['0', '0']
   * ```
   */
  change(): CoordinateChange {
    return this.#change;
  }

  /**
   * For each element of the group, in the order of {@link AffineGroup.reducedOperations}, the
   * 0-based index of the operation of the default setting that the change carries onto it.
   *
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup } from 'symcrys';
   *
   * new AffineGroup(PlaneGroup.of('pm').defaultSetting().operations()).spaceGroup().correspondence(); // => [0, 1]
   * ```
   */
  correspondence(): readonly number[] {
    return this.#correspondence;
  }

  /**
   * The JSON form: the key and the setting as their JSON forms, the change as that of a
   * `CoordinateChange`, and the correspondence, which {@link AffineIdentified.fromJSON} reads in
   * the family of the key.
   *
   * @example
   * ```ts
   * import { AffineGroup, LineGroup } from 'symcrys';
   *
   * JSON.stringify(new AffineGroup(LineGroup.of('p1').defaultSetting().operations()).spaceGroup()); // => '{"key":"p1","setting":"p 1","change":{"linear":[[{"numerator":1,"denominator":1}]],"shift":[{"numerator":0,"denominator":1}]},"correspondence":[0]}'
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
   * @throws TypeError where `other` is no `AffineIdentified`.
   * @example
   * ```ts
   * import { AffineGroup, PlaneGroup } from 'symcrys';
   *
   * const a = new AffineGroup(PlaneGroup.of('p2').defaultSetting().operations()).spaceGroup();
   * const b = new AffineGroup(PlaneGroup.of('p4').defaultSetting().operations()).spaceGroup();
   * [a.equals(a), a.equals(b)]; // => [true, false]
   * ```
   */
  equals(other: AffineIdentified<AffineGroupKey>): boolean {
    const o = instance(other, AffineIdentified, 'other', 'AffineIdentified.equals') as AffineIdentified<AffineGroupKey>;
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

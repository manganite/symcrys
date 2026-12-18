// The symmetry elements of a setting and the asymmetric unit of a group with translations
// (`crates/MAPPING.md`, "Symmetry elements and asymmetric units"): `SymmetryElement`, a value of
// fields whose dimension the crate tells, and `AsymmetricUnit` with its inequalities and facets,
// results that hold the data the crate gave, compared field by field, each field as its own type
// compares (decision 22); and the kinds of symmetry element, a union of names.

import * as native from '../pkg/symcrys_wasm.js';
import {
  entriesOf,
  instance,
  jsonAscending,
  jsonIndex,
  jsonInteger,
  jsonIntegers,
  jsonObject,
  numbers,
  rows,
} from './arguments.js';
import { Coordinates, readCoordinates, writeCoordinates } from './coordinates.js';
import { call, within } from './errors.js';
import { Flat, Input } from './flat.js';
import { Uvw } from './indices.js';
import * as members from './members.js';
import { Rational } from './rational.js';
import { GIVEN, describe, frozen, given, sameNumbers, sameRationals } from './values.js';

/**
 * The kind of a symmetry element, named after its defining operation (ITA 2016 Table 1.2.3.1,
 * pp. 20–21), by the name of its variant: a mirror, a glide line or plane, a rotation point or
 * axis, a screw axis, a rotoinversion axis or a centre of inversion.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.SymmetryElementKind.html |
 * SymmetryElementKind} of the crate.
 * @example
 * ```ts
 * import { PlaneGroup } from 'symcrys';
 * import type { SymmetryElementKind } from 'symcrys';
 *
 * const kinds: SymmetryElementKind[] = PlaneGroup.of('p2mg').defaultSetting().symmetryElements().map((e) => e.kind);
 * kinds; // => ['Rotation', 'Rotation', 'Rotation', 'Rotation', 'Mirror', 'Mirror', 'Glide', 'Glide']
 * ```
 */
export type SymmetryElementKind =
  | 'Mirror' | 'Glide' | 'Rotation' | 'Screw' | 'Rotoinversion' | 'Centre';

/** The functions of {@link SymmetryElementKind}, each the crate's. */
export const SymmetryElementKind: {
  /**
   * Compares two kinds in the order of the crate, that of their variants: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `SymmetryElementKind`.
   * @example
   * ```ts
   * import { SymmetryElementKind } from 'symcrys';
   *
   * SymmetryElementKind.compare('Mirror', 'Centre'); // => -1
   * ```
   */
  compare(a: SymmetryElementKind, b: SymmetryElementKind): -1 | 0 | 1;
} = Object.freeze({
  compare: (a: SymmetryElementKind, b: SymmetryElementKind) =>
    call(() => native.symmetry_element_kind_compare(a, b)),
});

/** The fields of a symmetry element, made of the data the crate gave. */
interface ElementFields {
  readonly kind: string;
  readonly n: number;
  readonly location: Coordinates;
  readonly axis: Uvw | undefined;
  readonly intrinsicTranslation: readonly Rational[] | undefined;
  readonly inversionPoint: readonly Rational[] | undefined;
  readonly hasTimeReversal: boolean;
}

/** The symmetry element that the crate wrote next. */
function readElement(r: Flat): SymmetryElement {
  const kind = r.text();
  const n = r.number();
  const location = readCoordinates(r);
  const axis = r.option((t) => given(Uvw, t.numbers()));
  const intrinsicTranslation = r.option((t) => t.rationals());
  const inversionPoint = r.option((t) => t.rationals());
  return given(SymmetryElement, {
    kind,
    n,
    location,
    axis,
    intrinsicTranslation,
    inversionPoint,
    hasTimeReversal: r.boolean(),
  } satisfies ElementFields);
}

/** The symmetry elements of a result of the crate, a list of elements. */
export function elementsOf(data: Float64Array): SymmetryElement[] {
  return Flat.read(data, (r) => r.list(readElement));
}

/** The input of the element `e`, an argument of `operation`, its fields as the native module
 * reads them (`ElementFields` of `src/elements.rs`). */
function elementInput(e: SymmetryElement, operation: string): Float64Array {
  return Input.of(operation, (w) => {
    w.text(e.kind, 'the kind');
    w.integer(e.n, 'n');
    writeCoordinates(w, e.location);
    w.option(e.axis?.indices, (w, a) => w.integers(a, 'the axis'));
    w.option(e.intrinsicTranslation, (w, t) => w.rationals(t, 'the intrinsic translation'));
    w.option(e.inversionPoint, (w, t) => w.rationals(t, 'the inversion point'));
    w.boolean(e.hasTimeReversal, 'hasTimeReversal');
  });
}

/** The n that the crate gives an element of each kind: of a rotation or a screw axis the order of
 * its rotation, 2, 3, 4 or 6; of a rotoinversion axis the n of n̄, 3, 4 or 6 (2̄ is a mirror); 2 of
 * a mirror or a glide, 1 of a centre. */
const ORDERS: Readonly<Record<SymmetryElementKind, readonly number[]>> = Object.freeze({
  Mirror: [2],
  Glide: [2],
  Rotation: [2, 3, 4, 6],
  Screw: [2, 3, 4, 6],
  Rotoinversion: [3, 4, 6],
  Centre: [1],
});

/**
 * A symmetry element of a setting (ITA 2016 § 1.2.3, Table 1.2.3.1, pp. 20–21): its kind and n,
 * its geometric element, the location, with the axis, intrinsic translation and inversion point
 * of its defining operation, and its time reversal. A result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.SymmetryElement.html |
 * SymmetryElement} of the crate.
 * @example
 * ```ts
 * import { FriezeGroup } from 'symcrys';
 *
 * // p2mg: the twofold points 0,0 and 1/2,0, the mirror lines 1/4,y and 3/4,y and the glide line
 * // x,0 (ITC Vol. E, p. 38).
 * FriezeGroup.of('p2mg').defaultSetting().symmetryElements().map((e) => `${e.kind} ${e.location}`); // => ['Rotation 0,0', 'Rotation 1/2,0', 'Mirror 1/4,y', 'Mirror 3/4,y', 'Glide x,0']
 * ```
 */
export class SymmetryElement {
  /**
   * The kind, after the defining operation.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').defaultSetting().symmetryElements()[0]?.kind; // => 'Mirror'
   * ```
   */
  readonly kind: SymmetryElementKind;

  /**
   * The n of the defining operation: of a rotation point or axis the highest n of a rotation about
   * it, of a rotoinversion axis the n of n̄, 2 for a mirror or glide, 1 for a centre.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p6').defaultSetting().symmetryElements().map((e) => e.n); // => [6, 3, 3, 2, 2, 2]
   * ```
   */
  readonly n: number;

  /**
   * The geometric element, a point, a line or a plane, as ITA writes the location of an operation
   * (`1/4,y`, `x,x`, `0,0`); for a rotoinversion its axis.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('pg').defaultSetting().symmetryElements()[0]?.location.toString(); // => '0,y'
   * ```
   */
  readonly location: Coordinates;

  /**
   * The axis of the defining operation as the setting describes it: the normal of a mirror or
   * glide, the axis of a rotation or rotoinversion of space; `undefined` for a rotation of the
   * plane and for a centre.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('pm').defaultSetting().symmetryElements()[0]?.axis?.toString(); // => '[10]'
   * ```
   */
  readonly axis: Uvw | undefined;

  /**
   * For a glide its glide vector, for a screw axis the screw vector of the rotation by +360°/n;
   * `undefined` for the other kinds.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('pg').defaultSetting().symmetryElements()[0]?.intrinsicTranslation?.map(String); // => ['0', '1/2']
   * ```
   */
  readonly intrinsicTranslation: readonly Rational[] | undefined;

  /**
   * For a rotoinversion axis its inversion point; `undefined` otherwise.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-4').defaultSetting().symmetryElements()[0]?.inversionPoint?.map(String); // => ['0', '0', '0']
   * ```
   */
  readonly inversionPoint: readonly Rational[] | undefined;

  /**
   * Whether the defining operation is combined with time reversal; `false` in a family without
   * time reversal.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p4').defaultSetting().symmetryElements()[0]?.hasTimeReversal; // => false
   * ```
   */
  readonly hasTimeReversal: boolean;

  /** The dimension of the space of the element. */
  readonly #dimension: number;

  private constructor(token: typeof GIVEN, parts: ElementFields) {
    if (token !== GIVEN) {
      throw new TypeError(
        'SymmetryElement: the symmetry elements are given by symmetryElements() of a setting',
      );
    }
    this.kind = parts.kind as SymmetryElementKind;
    this.n = parts.n;
    this.location = parts.location;
    this.axis = parts.axis;
    this.intrinsicTranslation = parts.intrinsicTranslation;
    this.inversionPoint = parts.inversionPoint;
    this.hasTimeReversal = parts.hasTimeReversal;
    this.#dimension = this.location.linear.length;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link SymmetryElement.toJSON} writes, `{ kind, n, location, axis?,
   * intrinsicTranslation?, inversionPoint?, hasTimeReversal }`: the location as the JSON form of
   * `Coordinates`, the axis as that of a `Uvw`, the vectors as those of `Rational`s.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for
   * a negative n and parts that the crate never gives together (an intrinsic translation of no
   * glide or screw axis, an inversion point of no rotoinversion, an axis of a centre, parts of
   * different dimensions); a {@link SymcrysError} of the kind `Overflow` for an n beyond
   * 2⁵³ − 1; the errors of the `fromJSON` of `Coordinates`, `Uvw` and `Rational`.
   * @example
   * ```ts
   * import { PlaneGroup, SymmetryElement } from 'symcrys';
   *
   * const [glide] = PlaneGroup.of('pg').defaultSetting().symmetryElements();
   * SymmetryElement.fromJSON(JSON.parse(JSON.stringify(glide))).equals(glide!); // => true
   * ```
   */
  static fromJSON(json: unknown): SymmetryElement {
    const operation = 'SymmetryElement.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(
        json,
        'SymmetryElement',
        '{ kind, n, location, axis?, intrinsicTranslation?, inversionPoint?, hasTimeReversal }',
        operation,
      );
      const { kind, hasTimeReversal } = fields;
      if (typeof kind !== 'string' || !members.SymmetryElementKind.includes(kind as SymmetryElementKind)) {
        throw new TypeError(
          `${operation}: kind must be a member of SymmetryElementKind, one of ` +
            `${members.SymmetryElementKind.join(', ')}, not ${describe(kind)}`,
        );
      }
      const k = kind as SymmetryElementKind;
      const n = jsonInteger(fields['n'], 'n', operation);
      if (!ORDERS[k].includes(n)) {
        throw new RangeError(`${operation}: n of an element of the kind ${k} is ${ORDERS[k].join(', ')}, not ${n}`);
      }
      if (typeof hasTimeReversal !== 'boolean') {
        throw new TypeError(
          `${operation}: hasTimeReversal must be a boolean, not ${describe(hasTimeReversal)}`,
        );
      }
      const location = Coordinates.fromJSON(fields['location']);
      const dimension = location.linear.length;
      const axis = fields['axis'] === undefined ? undefined : Uvw.fromJSON(fields['axis']);
      const vector = (name: string): readonly Rational[] | undefined => {
        const value = fields[name];
        if (value === undefined) return undefined;
        if (!Array.isArray(value)) {
          throw new TypeError(`${operation}: ${name} must be an array, not ${describe(value)}`);
        }
        return Object.freeze(entriesOf(value).map((x) => Rational.fromJSON(x)));
      };
      const intrinsicTranslation = vector('intrinsicTranslation');
      const inversionPoint = vector('inversionPoint');
      if ((intrinsicTranslation !== undefined) !== (k === 'Glide' || k === 'Screw')) {
        throw new RangeError(`${operation}: a glide or a screw axis has an intrinsic translation, and only they`);
      }
      if ((inversionPoint !== undefined) !== (k === 'Rotoinversion')) {
        throw new RangeError(`${operation}: a rotoinversion axis has an inversion point, and only it`);
      }
      if (axis !== undefined && k === 'Centre') {
        throw new RangeError(`${operation}: a centre has no axis`);
      }
      const lengths = [axis?.indices.length, intrinsicTranslation?.length, inversionPoint?.length];
      if (lengths.some((l) => l !== undefined && l !== dimension)) {
        throw new RangeError(`${operation}: the axis and the vectors are of the dimension ${dimension} of the location`);
      }
      return given(SymmetryElement, {
        kind: k,
        n,
        location,
        axis,
        intrinsicTranslation,
        inversionPoint,
        hasTimeReversal,
      } satisfies ElementFields);
    });
  }

  /**
   * The dimension of the geometric element: 0 for a point, 1 for a line, 2 for a plane; for a
   * rotoinversion that of its axis.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p2mm').defaultSetting().symmetryElements().map((e) => e.dimension()); // => [0, 0, 0, 0, 1, 1, 1, 1]
   * ```
   */
  dimension(): number {
    return call(() =>
      native.symmetry_element_dimension(elementInput(this, 'SymmetryElement.dimension'), this.#dimension),
    );
  }

  /**
   * The JSON form: the fields, the location as the JSON form of `Coordinates`, the axis as that of
   * a `Uvw`, which {@link SymmetryElement.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * JSON.stringify(LineGroup.of('pm').defaultSetting().symmetryElements()[0]); // => '{"kind":"Mirror","n":2,"location":{"linear":[[0]],"constant":[{"numerator":0,"denominator":1}]},"axis":{"indices":[1]},"hasTimeReversal":false}'
   * ```
   */
  toJSON(): {
    kind: SymmetryElementKind;
    n: number;
    location: Coordinates;
    axis?: Uvw;
    intrinsicTranslation?: readonly Rational[];
    inversionPoint?: readonly Rational[];
    hasTimeReversal: boolean;
  } {
    return {
      kind: this.kind,
      n: this.n,
      location: this.location,
      ...(this.axis === undefined ? {} : { axis: this.axis }),
      ...(this.intrinsicTranslation === undefined ? {} : { intrinsicTranslation: this.intrinsicTranslation }),
      ...(this.inversionPoint === undefined ? {} : { inversionPoint: this.inversionPoint }),
      hasTimeReversal: this.hasTimeReversal,
    };
  }

  /**
   * Whether the two are the same element, field by field; elements of different dimensions never
   * are.
   *
   * @throws TypeError where `other` is no `SymmetryElement`.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * const [a, b] = PlaneGroup.of('p2mm').defaultSetting().symmetryElements();
   * a?.equals(a); // => true
   * a?.equals(b!); // => false
   * ```
   */
  equals(other: SymmetryElement): boolean {
    const o = instance(other, SymmetryElement, 'other', 'SymmetryElement.equals');
    const sameAxis =
      this.axis === undefined || o.axis === undefined ? this.axis === o.axis : this.axis.equals(o.axis);
    return (
      o.kind === this.kind &&
      o.n === this.n &&
      o.#dimension === this.#dimension &&
      o.location.equals(this.location) &&
      sameAxis &&
      sameRationals(o.intrinsicTranslation, this.intrinsicTranslation) &&
      sameRationals(o.inversionPoint, this.inversionPoint) &&
      o.hasTimeReversal === this.hasTimeReversal
    );
  }
}

/**
 * An inequality a·x ≤ c of an asymmetric unit in the basis of the conventional cell: its
 * coefficients a and its bound c, integers without a common factor.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.Inequality.html | Inequality} of the
 * crate.
 * @example
 * ```ts
 * import { FriezeGroup } from 'symcrys';
 * import type { Inequality } from 'symcrys';
 *
 * // 0 ≤ x ≤ 1/2 of p2mm: −x ≤ 0 and 2x ≤ 1.
 * const inequalities: readonly Inequality[] = FriezeGroup.of('p2mm').defaultSetting().asymmetricUnit().inequalities();
 * inequalities.slice(0, 2); // => [{ coefficients: [-1, 0], bound: 0 }, { coefficients: [2, 0], bound: 1 }]
 * ```
 */
export interface Inequality {
  /** The coefficients a of the coordinates x, y (in space x, y, z). */
  readonly coefficients: readonly number[];
  /** The bound c. */
  readonly bound: number;
}

/**
 * A facet of an asymmetric unit, a face of one dimension less than the space: the index of the
 * first inequality that holds it with equality, and the indices of its vertices, ascending.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.Facet.html | Facet} of the crate.
 * @example
 * ```ts
 * import { LineGroup } from 'symcrys';
 * import type { Facet } from 'symcrys';
 *
 * // The end points 0 and 1/2 of the asymmetric unit of pm.
 * const facets: readonly Facet[] = LineGroup.of('pm').defaultSetting().asymmetricUnit().facets();
 * facets; // => [{ inequality: 0, vertices: [0] }, { inequality: 1, vertices: [1] }]
 * ```
 */
export interface Facet {
  /** The index of the first inequality that holds the facet with equality. */
  readonly inequality: number;
  /** The indices of the vertices of the facet, ascending. */
  readonly vertices: readonly number[];
}

/** The asymmetric unit of a result of the crate: its inequalities, vertices, facets, directions
 * and, in the plane, edges. */
export function unitOf(data: Float64Array): AsymmetricUnit {
  return Flat.read(data, (r) => {
    const inequalities = r.frozenList((t) => {
      const coefficients = t.numbers();
      return Object.freeze({ coefficients, bound: t.number() });
    });
    const vertices = r.rationalRows();
    const facets = r.frozenList((t) => {
      const inequality = t.number();
      return Object.freeze({ inequality, vertices: t.numbers() });
    });
    const directions = r.rows();
    return given(AsymmetricUnit, inequalities, vertices, facets, directions, r.option((t) => t.numbers()));
  });
}

/**
 * The asymmetric unit of a group with translations as its family prints it: its inequalities,
 * and the convex region they bound, given by its vertices, its facets and the directions in which
 * it is unbounded; in the plane its edges. A result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.AsymmetricUnit.html |
 * AsymmetricUnit} of the crate.
 * @example
 * ```ts
 * import { PlaneGroup } from 'symcrys';
 *
 * // p4mm: 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; x ≤ y (ITA 2016, p. 186), the triangle 0,0; 1/2,1/2; 0,1/2.
 * const unit = PlaneGroup.of('p4mm').defaultSetting().asymmetricUnit();
 * unit.vertices().map((v) => v.map(String).join(',')); // => ['0,0', '1/2,1/2', '0,1/2']
 * ```
 */
export class AsymmetricUnit {
  readonly #inequalities: readonly Inequality[];
  readonly #vertices: readonly (readonly Rational[])[];
  readonly #facets: readonly Facet[];
  readonly #directions: readonly (readonly number[])[];
  readonly #edges: readonly number[] | undefined;

  private constructor(
    token: typeof GIVEN,
    inequalities: readonly Inequality[],
    vertices: readonly (readonly Rational[])[],
    facets: readonly Facet[],
    directions: readonly (readonly number[])[],
    edges: readonly number[] | undefined,
  ) {
    if (token !== GIVEN) {
      throw new TypeError('AsymmetricUnit: an asymmetric unit is given by asymmetricUnit() of a setting');
    }
    this.#inequalities = inequalities;
    this.#vertices = vertices;
    this.#facets = facets;
    this.#directions = directions;
    this.#edges = edges;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link AsymmetricUnit.toJSON} writes, `{ inequalities, vertices,
   * facets, directions, edges? }`, the vertices as JSON forms of `Rational`s, the edges in the
   * plane only.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for
   * a negative index and parts that the crate never gives together (parts of different
   * dimensions, an index of no inequality or vertex, edges of a unit not of the plane); a
   * {@link SymcrysError} of the kind `Overflow` for an integer beyond ±(2⁵³ − 1); the errors of
   * {@link Rational.fromJSON}.
   * @example
   * ```ts
   * import { AsymmetricUnit, PlaneGroup } from 'symcrys';
   *
   * const unit = PlaneGroup.of('p3m1').defaultSetting().asymmetricUnit();
   * AsymmetricUnit.fromJSON(JSON.parse(JSON.stringify(unit))).equals(unit); // => true
   * ```
   */
  static fromJSON(json: unknown): AsymmetricUnit {
    const operation = 'AsymmetricUnit.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(
        json,
        'AsymmetricUnit',
        '{ inequalities, vertices, facets, directions, edges? }',
        operation,
      );
      const array = (name: string): unknown[] => {
        const value = fields[name];
        if (!Array.isArray(value)) {
          throw new TypeError(`${operation}: ${name} must be an array, not ${describe(value)}`);
        }
        return entriesOf(value);
      };
      const integers = (value: unknown, name: string): number[] => [...jsonIntegers(value, name, operation)];
      const index = (value: unknown, name: string, count: number): number =>
        jsonIndex(value, name, count, operation);
      const inequalities = array('inequalities').map((e, i) => {
        const f = jsonObject(e, 'Inequality', '{ coefficients, bound }', operation);
        return {
          coefficients: integers(f['coefficients'], `the coefficients of inequality ${i}`),
          bound: jsonInteger(f['bound'], `the bound of inequality ${i}`, operation),
        };
      });
      const dimension = inequalities[0]?.coefficients.length;
      if (dimension === undefined || dimension < 1 || dimension > 3) {
        throw new RangeError(`${operation}: the inequalities are at least one, of 1 to 3 coefficients`);
      }
      const vertices = array('vertices').map((v) => {
        if (!Array.isArray(v)) {
          throw new TypeError(`${operation}: a vertex must be an array, not ${describe(v)}`);
        }
        return Object.freeze(entriesOf(v).map((x) => Rational.fromJSON(x)));
      });
      const directions = array('directions').map((d) => integers(d, 'a direction'));
      if (
        inequalities.some((e) => e.coefficients.length !== dimension) ||
        vertices.some((v) => v.length !== dimension) ||
        directions.some((d) => d.length !== dimension)
      ) {
        throw new RangeError(`${operation}: the inequalities, vertices and directions are of one dimension`);
      }
      const facets = array('facets').map((x) => {
        const f = jsonObject(x, 'Facet', '{ inequality, vertices }', operation);
        return {
          inequality: index(f['inequality'], 'the inequality of a facet', inequalities.length),
          vertices: jsonAscending(f['vertices'], 'the vertices of a facet', operation).map((v) =>
            index(v, 'a vertex of a facet', vertices.length),
          ),
        };
      });
      const edges = fields['edges'];
      if ((edges !== undefined) !== (dimension === 2)) {
        throw new RangeError(`${operation}: an asymmetric unit of the plane has edges, and only it`);
      }
      return given(
        AsymmetricUnit,
        frozen(inequalities),
        Object.freeze(vertices),
        frozen(facets),
        rows(directions),
        edges === undefined
          ? undefined
          : numbers(integers(edges, 'edges').map((e) => index(e, 'an edge', inequalities.length))),
      );
    });
  }

  /**
   * Per edge between consecutive vertices, the index of the first inequality that holds both of
   * its ends with equality. Of the plane only.
   *
   * @throws RangeError for a unit not of the plane.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p4mm').defaultSetting().asymmetricUnit().edges(); // => [4, 3, 0]
   * ```
   */
  edges(): readonly number[] {
    if (this.#edges === undefined) {
      throw new RangeError(
        `AsymmetricUnit.edges: is asked of a unit of the plane, not of dimension ${this.#dimension()}`,
      );
    }
    return this.#edges;
  }

  /**
   * The printed inequalities, all of them in their printed order: a double inequality gives one
   * per bound.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * // 0 ≤ x ≤ 1/2 of pm (Litvin 2007, Table 3-1D).
   * LineGroup.of('pm').defaultSetting().asymmetricUnit().inequalities(); // => [{ coefficients: [-1], bound: 0 }, { coefficients: [2], bound: 1 }]
   * ```
   */
  inequalities(): readonly Inequality[] {
    return this.#inequalities;
  }

  /**
   * The vertices, exactly, in the basis of the conventional cell; in the plane in the order of
   * the boundary, counter-clockwise.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').defaultSetting().asymmetricUnit().vertices().map((v) => v.map(String)); // => [['0'], ['1/2']]
   * ```
   */
  vertices(): readonly (readonly Rational[])[] {
    return this.#vertices;
  }

  /**
   * The facets, in the order of their inequalities: on the line the end points, in the plane the
   * edges.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p4mm').defaultSetting().asymmetricUnit().facets().length; // => 3
   * ```
   */
  facets(): readonly Facet[] {
    return this.#facets;
  }

  /**
   * The directions in which the unit is unbounded, each the shortest integer vector along it;
   * empty for a bounded unit.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * // The half-strip 0 ≤ x ≤ 1/2, 0 ≤ y of p2mm.
   * FriezeGroup.of('p2mm').defaultSetting().asymmetricUnit().directions(); // => [[0, 1]]
   * ```
   */
  directions(): readonly (readonly number[])[] {
    return this.#directions;
  }

  /**
   * The JSON form: the inequalities, the vertices as JSON forms of `Rational`s, the facets, the
   * directions and, in the plane, the edges, which {@link AsymmetricUnit.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * JSON.stringify(LineGroup.of('p1').defaultSetting().asymmetricUnit()); // => '{"inequalities":[{"coefficients":[-1],"bound":0},{"coefficients":[1],"bound":1}],"vertices":[[{"numerator":0,"denominator":1}],[{"numerator":1,"denominator":1}]],"facets":[{"inequality":0,"vertices":[0]},{"inequality":1,"vertices":[1]}],"directions":[]}'
   * ```
   */
  toJSON(): {
    inequalities: readonly Inequality[];
    vertices: readonly (readonly Rational[])[];
    facets: readonly Facet[];
    directions: readonly (readonly number[])[];
    edges?: readonly number[];
  } {
    return {
      inequalities: this.#inequalities,
      vertices: this.#vertices,
      facets: this.#facets,
      directions: this.#directions,
      ...(this.#edges === undefined ? {} : { edges: this.#edges }),
    };
  }

  /**
   * Whether the two are the same asymmetric unit, field by field.
   *
   * @throws TypeError where `other` is no `AsymmetricUnit`.
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * const unit = (symbol: string) => FriezeGroup.of(symbol).defaultSetting().asymmetricUnit();
   * unit('p11m').equals(unit('p11g')); // => true
   * unit('p11m').equals(unit('p1')); // => false
   * ```
   */
  equals(other: AsymmetricUnit): boolean {
    const o = instance(other, AsymmetricUnit, 'other', 'AsymmetricUnit.equals');
    return (
      sameNumbers(
        this.#inequalities.map((e) => [...e.coefficients, e.bound]),
        o.#inequalities.map((e) => [...e.coefficients, e.bound]),
      ) &&
      this.#vertices.length === o.#vertices.length &&
      this.#vertices.every((v, i) => sameRationals(v, o.#vertices[i])) &&
      sameNumbers(
        this.#facets.map((f) => [f.inequality, ...f.vertices]),
        o.#facets.map((f) => [f.inequality, ...f.vertices]),
      ) &&
      sameNumbers(this.#directions, o.#directions) &&
      (this.#edges === undefined ? o.#edges === undefined : o.#edges !== undefined && sameNumbers(this.#edges, o.#edges))
    );
  }

  /** The dimension of the unit. */
  #dimension(): number {
    return this.#inequalities[0]?.coefficients.length ?? 0;
  }
}

// The symmetry elements of a setting and the asymmetric unit of a group with translations
// (`crates/MAPPING.md`, "Symmetry elements and asymmetric units"): `SymmetryElement`, a value of
// fields whose dimension the crate tells, and `AsymmetricUnit` with its inequalities and facets,
// results that hold the data the crate gave, compared field by field, each field as its own type
// compares (decision 22); and the kinds of symmetry element, a union of names.

import * as native from '../pkg/symcrys_wasm.js';
import {
  jsonAscending,
  jsonByte,
  jsonDimension,
  jsonDirection,
  jsonFieldsOfKind,
  jsonFilled,
  jsonIndex,
  jsonIndices,
  jsonInteger,
  jsonIntegers,
  jsonList,
  jsonOfDimension,
  jsonOptional,
  jsonPart,
  jsonParts,
  jsonVector,
} from './arguments.js';
import { Coordinates, readCoordinates, writeCoordinates } from './coordinates.js';
import { call, within } from './errors.js';
import { Flat, Input } from './flat.js';
import { Uvw } from './indices.js';
import * as members from './members.js';
import type { Rational } from './rational.js';
import { GIVEN, given, instance, jsonObject, onlyOf, optional, sameNumbers, sameOptional, sameRationals, typed } from './values.js';

/**
 * The kind of a symmetry element: a mirror, a glide plane or line, a rotation axis or point, a
 * screw axis, a rotoinversion axis or an inversion centre.
 *
 * A mirror is a plane in space, a line in the plane and a point on the line. Given by
 * {@link SymmetryElement.kind}. A string, `'Mirror'`, `'Glide'`, `'Rotation'`, `'Screw'`,
 * `'Rotoinversion'` or `'Centre'`; `SymmetryElementKind.parse` makes it from its name, `mirror`, or
 * a fuller one (`mirror plane`, `rotation axis`, `centre of symmetry`).
 *
 * Guide: {@link https://manganite.github.io/symcrys/groups-with-translations.html#symmetry-elements | Symmetry elements}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#symmetry-elements | Symmetry elements}.
 *
 * @example
 * ```ts
 * import { PlaneGroup } from 'symcrys';
 * import type { SymmetryElementKind } from 'symcrys';
 *
 * const kinds: SymmetryElementKind[] = PlaneGroup.of('p2mg').standardSetting().symmetryElements().map((e) => e.kind);
 * kinds; // => ['Rotation', 'Rotation', 'Rotation', 'Rotation', 'Mirror', 'Mirror', 'Glide', 'Glide']
 * ```
 */
export type SymmetryElementKind =
  | 'Mirror' | 'Glide' | 'Rotation' | 'Screw' | 'Rotoinversion' | 'Centre';

/** The functions of {@link SymmetryElementKind}. */
export const SymmetryElementKind: {
  /**
   * The six kinds, from the mirror to the inversion centre. {@link SymmetryElementKind.compare}
   * compares them in this order.
   *
   * @example
   * ```ts
   * import { SymmetryElementKind } from 'symcrys';
   *
   * SymmetryElementKind.ALL; // => ['Mirror', 'Glide', 'Rotation', 'Screw', 'Rotoinversion', 'Centre']
   * ```
   */
  readonly ALL: readonly SymmetryElementKind[];
  /**
   * Compares two kinds in the order of {@link SymmetryElementKind.ALL}: -1, 0 or 1.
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
  /**
   * The text of the kind, the same in every dimension: `mirror`, `glide`, `rotation`, `screw`,
   * `rotoinversion` or `inversion centre`.
   *
   * @throws TypeError where `x` is no `SymmetryElementKind`.
   * @example
   * ```ts
   * import { SymmetryElementKind } from 'symcrys';
   *
   * SymmetryElementKind.format('Centre'); // => 'inversion centre'
   * ```
   */
  format(x: SymmetryElementKind): string;
  /**
   * Reads the name of a kind, `mirror` or `inversion centre`, or a fuller one: `mirror plane`,
   * `mirror line`, `mirror point` and the same with `reflection`, `glide plane`, `glide line`,
   * `rotation axis`, `rotation point`, `screw axis`, `rotoinversion axis`, `centre` and
   * `centre of symmetry`.
   *
   * It is read in any case and with white space around it, its words also joined by `-`. A name
   * does not tell the kind of a glide plane or the order of an axis.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text that is none of the names.
   * @example
   * ```ts
   * import { SymmetryElementKind } from 'symcrys';
   *
   * SymmetryElementKind.parse('Mirror Line'); // => 'Mirror'
   * ```
   */
  parse(text: string): SymmetryElementKind;
} = Object.freeze({
  ALL: members.SymmetryElementKind,
  format: (x: SymmetryElementKind) => call(() => native.symmetry_element_kind_format(x)),
  parse: (text: string) =>
    call(() => native.symmetry_element_kind_parse(text)) as SymmetryElementKind,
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
export function elementsOf(data: Float64Array): readonly SymmetryElement[] {
  return Flat.read(data, (r) => r.list(readElement));
}

/** The input of the element `e`, an argument of `operation`, its fields as the native module
 * reads them (`ElementFields` of `src/elements.rs`). */
function elementInput(e: SymmetryElement, operation: string): Float64Array {
  return Input.of(operation, (w) => {
    w.text(e.kind, 'kind');
    w.integer(e.n, 'n');
    writeCoordinates(w, e.location);
    w.option(e.axis?.indices, (w, a) => w.integers(a, 'the axis'));
    w.option(e.intrinsicTranslation, (w, t) => w.rationals(t, 'the intrinsic translation'));
    w.option(e.inversionPoint, (w, t) => w.rationals(t, 'the inversion point'));
    w.boolean(e.hasTimeReversal, 'hasTimeReversal');
  });
}

/**
 * A symmetry element of a group: a point, a line or a plane about which operations of the group
 * rotate, invert or reflect.
 *
 * One element stands for all rotations about it, a fourfold axis for those by 90°, 180° and 270°,
 * and is named after the one of highest order. A rotoinversion axis is an element of its own beside
 * the rotation axis on the same line: `-4` has 4̄ and 2 along 0,0,z. In a grey magnetic point group
 * each element is there twice, once without and once with time reversal. Given by
 * {@link Setting.symmetryElements} and {@link Setting.symmetryElementsIn}.
 *
 * Guide: {@link https://manganite.github.io/symcrys/groups-with-translations.html#symmetry-elements | Symmetry elements}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#symmetry-elements | Symmetry elements}.
 *
 * @example
 * ```ts
 * import { FriezeGroup } from 'symcrys';
 *
 * // p2mg: the twofold points 0,0 and 1/2,0, the mirror lines 1/4,y and 3/4,y and the glide line
 * // x,0.
 * FriezeGroup.of('p2mg').standardSetting().symmetryElements().map((e) => `${e.kind} ${e.location}`); // => ['Rotation 0,0', 'Rotation 1/2,0', 'Mirror 1/4,y', 'Mirror 3/4,y', 'Glide x,0']
 * ```
 */
export class SymmetryElement {
  /**
   * What the element is: a mirror, a rotation axis and so on.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').standardSetting().symmetryElements()[0]?.kind; // => 'Mirror'
   * ```
   */
  readonly kind: SymmetryElementKind;

  /**
   * The order of an axis or a rotation point, 4 for a fourfold one and for 4̄, 3 for 3̄; 2 for a
   * mirror or a glide, 1 for an inversion centre.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p6').standardSetting().symmetryElements().map((e) => e.n); // => [6, 3, 3, 2, 2, 2]
   * ```
   */
  readonly n: number;

  /**
   * Where the element lies: the coordinates of its points, such as `0,0` for a point, `1/4,y` for a
   * line and `x,y,0` for a plane.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('pg').standardSetting().symmetryElements()[0]?.location.toString(); // => '0,y'
   * ```
   */
  readonly location: Coordinates;

  /**
   * The direction of an axis, or that of the normal of a mirror or a glide; `undefined` for a
   * rotation point of the plane and for an inversion centre.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('pm').standardSetting().symmetryElements()[0]?.axis?.toString(); // => '[10]'
   * ```
   */
  readonly axis: Uvw | undefined;

  /**
   * The glide vector of a glide, or the screw vector of a screw axis for the rotation by +360°/n
   * about its direction; `undefined` for the other kinds.
   *
   * Adding a lattice translation along the element gives the vectors of the other glides in it, or
   * of the other screw rotations by the same angle; the one given is reduced into the first period
   * of these translations.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('pg').standardSetting().symmetryElements()[0]?.intrinsicTranslation?.map(String); // => ['0', '1/2']
   * ```
   */
  readonly intrinsicTranslation: readonly Rational[] | undefined;

  /**
   * The inversion point of a rotoinversion axis; `undefined` for the other kinds.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-4').standardSetting().symmetryElements()[0]?.inversionPoint?.map(String); // => ['0', '0', '0']
   * ```
   */
  readonly inversionPoint: readonly Rational[] | undefined;

  /**
   * Whether the element is one with time reversal, such as `m'` or `4'`; `false` in a group without
   * time reversal.
   *
   * The operation of highest order decides: the axis of `4'mm'` is `4'`, although its rotation by
   * 180° does not reverse time.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p4').standardSetting().symmetryElements()[0]?.hasTimeReversal; // => false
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
   * fields that cannot be those of an element, such as an n that is negative or above 255, the zero
   * vector as the axis, a mirror with a screw or glide vector, a glide without one, or fields of
   * different dimensions; a {@link SymcrysError} of the kind `Overflow` for an n beyond ±(2⁵³ − 1);
   * the errors of the `fromJSON` of `Coordinates`, `Uvw` and `Rational`.
   * @example
   * ```ts
   * import { PlaneGroup, SymmetryElement } from 'symcrys';
   *
   * const [glide] = PlaneGroup.of('pg').standardSetting().symmetryElements();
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
      const k = call(() => native.symmetry_element_kind_from_json(fields['kind'])) as SymmetryElementKind;
      const n = jsonByte(fields['n'], 'n', operation);
      const hasTimeReversal = typed(fields['hasTimeReversal'], 'boolean', 'hasTimeReversal', operation);
      const location = jsonPart(fields['location'], 'location', operation, Coordinates.fromJSON);
      const dimension = location.linear.length;
      const axis = jsonOptional(fields['axis'], (a) => jsonPart(a, 'axis', operation, Uvw.fromJSON));
      if (axis !== undefined) {
        jsonDirection(axis.indices, 'axis', operation);
        jsonOfDimension(axis.indices.length, 'axis', dimension, 'location', operation);
      }
      const vector = (name: string) =>
        jsonOptional(fields[name], (v) => jsonVector(v, name, dimension, 'location', operation));
      const intrinsicTranslation = vector('intrinsicTranslation');
      const inversionPoint = vector('inversionPoint');
      // The axis as the crate's `SymmetryElement::axis` has it: the normal of a mirror or glide,
      // the axis of a rotation or rotoinversion of space, none for a rotation of the plane and for
      // a centre.
      jsonFieldsOfKind(
        [
          ['axis', axis, k !== 'Centre' && (k !== 'Rotation' || dimension === 3)],
          ['intrinsicTranslation', intrinsicTranslation, k === 'Glide' || k === 'Screw'],
          ['inversionPoint', inversionPoint, k === 'Rotoinversion'],
        ],
        `an element of the kind ${k} of dimension ${dimension}`,
        operation,
      );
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
   * The dimension of the element: 0 for a point, 1 for a line or an axis, 2 for a plane.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p2mm').standardSetting().symmetryElements().map((e) => e.dimension()); // => [0, 0, 0, 0, 1, 1, 1, 1]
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
   * JSON.stringify(LineGroup.of('pm').standardSetting().symmetryElements()[0]); // => '{"kind":"Mirror","n":2,"location":{"linear":[[0]],"constant":[{"numerator":0,"denominator":1}]},"axis":{"indices":[1]},"hasTimeReversal":false}'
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
      ...optional('axis', this.axis),
      ...optional('intrinsicTranslation', this.intrinsicTranslation),
      ...optional('inversionPoint', this.inversionPoint),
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
   * const [a, b] = PlaneGroup.of('p2mm').standardSetting().symmetryElements();
   * a?.equals(a); // => true
   * a?.equals(b!); // => false
   * ```
   */
  equals(other: SymmetryElement): boolean {
    const o = instance(other, SymmetryElement, 'other', 'SymmetryElement.equals');
    return (
      o.kind === this.kind &&
      o.n === this.n &&
      o.#dimension === this.#dimension &&
      o.location.equals(this.location) &&
      sameOptional(this.axis, o.axis, (a, b) => a.equals(b)) &&
      sameRationals(o.intrinsicTranslation, this.intrinsicTranslation) &&
      sameRationals(o.inversionPoint, this.inversionPoint) &&
      o.hasTimeReversal === this.hasTimeReversal
    );
  }
}

/**
 * An inequality a·x ≤ c that bounds an asymmetric unit, in the coordinates of the conventional
 * cell: in the plane a₁x + a₂y ≤ c.
 *
 * The numbers are integers without a common factor, so that x ≤ 1/2 is 2x ≤ 1. Given by
 * {@link AsymmetricUnit.inequalities}.
 *
 * Guide: {@link https://manganite.github.io/symcrys/groups-with-translations.html#asymmetric-units | Asymmetric units}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#asymmetric-units | Asymmetric units}.
 *
 * @example
 * ```ts
 * import { FriezeGroup } from 'symcrys';
 * import type { Inequality } from 'symcrys';
 *
 * // 0 ≤ x ≤ 1/2 of p2mm: −x ≤ 0 and 2x ≤ 1.
 * const inequalities: readonly Inequality[] = FriezeGroup.of('p2mm').standardSetting().asymmetricUnit().inequalities();
 * inequalities.slice(0, 2); // => [{ coefficients: [-1, 0], bound: 0 }, { coefficients: [2, 0], bound: 1 }]
 * ```
 */
export interface Inequality {
  /** The factors a of the coordinates x, y, z, as many as the dimension. */
  readonly coefficients: readonly number[];
  /** The bound c. */
  readonly bound: number;
}

/**
 * A side of an asymmetric unit: in the plane an edge, on the line an end point.
 *
 * Given by {@link AsymmetricUnit.facets}.
 *
 * Guide: {@link https://manganite.github.io/symcrys/groups-with-translations.html#asymmetric-units | Asymmetric units}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#asymmetric-units | Asymmetric units}.
 *
 * @example
 * ```ts
 * import { LineGroup } from 'symcrys';
 * import type { Facet } from 'symcrys';
 *
 * // The end points 0 and 1/2 of the asymmetric unit of pm.
 * const facets: readonly Facet[] = LineGroup.of('pm').standardSetting().asymmetricUnit().facets();
 * facets; // => [{ inequality: 0, vertices: [0] }, { inequality: 1, vertices: [1] }]
 * ```
 */
export interface Facet {
  /**
   * The index of the inequality on whose limit the side lies, in
   * {@link AsymmetricUnit.inequalities}, counted from 0; of several the first.
   */
  readonly inequality: number;
  /**
   * The indices of the corners on the side, in {@link AsymmetricUnit.vertices}, counted from 0 and
   * ascending.
   *
   * An edge that runs to infinity has one, and so has each line of a strip.
   */
  readonly vertices: readonly number[];
}

/** The inequality of its JSON form, a part of that of an asymmetric unit. */
function inequalityOf(json: unknown): Inequality {
  const operation = 'AsymmetricUnit.fromJSON';
  const fields = jsonObject(json, 'Inequality', '{ coefficients, bound }', operation);
  return Object.freeze({
    coefficients: jsonIntegers(fields['coefficients'], 'coefficients', operation),
    bound: jsonInteger(fields['bound'], 'bound', operation),
  });
}

/** The facet of its JSON form, a part of that of an asymmetric unit of so many `inequalities` and
 * `vertices`, which it indexes. */
function facetOf(json: unknown, inequalities: number, vertices: number): Facet {
  const operation = 'AsymmetricUnit.fromJSON';
  const fields = jsonObject(json, 'Facet', '{ inequality, vertices }', operation);
  return Object.freeze({
    inequality: jsonIndex(fields['inequality'], 'inequality', inequalities, operation),
    vertices: jsonAscending(fields['vertices'], 'vertices', operation, vertices),
  });
}

/** The asymmetric unit of a result of the crate: its inequalities, vertices, facets, directions
 * and, in the plane, edges. */
export function unitOf(data: Float64Array): AsymmetricUnit {
  return Flat.read(data, (r) => {
    const inequalities = r.list((t) => {
      const coefficients = t.numbers();
      return Object.freeze({ coefficients, bound: t.number() });
    });
    const vertices = r.rationalRows();
    const facets = r.list((t) => {
      const inequality = t.number();
      return Object.freeze({ inequality, vertices: t.numbers() });
    });
    const directions = r.rows();
    return given(AsymmetricUnit, inequalities, vertices, facets, directions, r.option((t) => t.numbers()));
  });
}

/**
 * The asymmetric unit of a group with translations: a region that holds a point of every orbit, and
 * two points of one orbit only on its boundary.
 *
 * It is given by its inequalities and by the region they bound: its vertices, its sides (facets)
 * and the directions in which it extends to infinity, all exact, in the coordinates of the
 * conventional cell. Another region would serve as well; this is the one that the International
 * Tables give for a plane or frieze group, and the tables of Litvin for a line group. Given by
 * {@link Setting.asymmetricUnit}.
 *
 * Guide: {@link https://manganite.github.io/symcrys/groups-with-translations.html#asymmetric-units | Asymmetric units}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#asymmetric-units | Asymmetric units}.
 *
 * @example
 * ```ts
 * import { PlaneGroup } from 'symcrys';
 *
 * // p4mm: 0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; x ≤ y, the triangle 0,0; 1/2,1/2; 0,1/2.
 * const unit = PlaneGroup.of('p4mm').standardSetting().asymmetricUnit();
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
   * fields that cannot be those of a unit, such as no inequalities, vertices of different
   * dimensions, an index of no inequality or vertex, or a unit of the plane without its edges; a
   * {@link SymcrysError} of the kind `Overflow` for an integer beyond ±(2⁵³ − 1); the errors of
   * {@link Rational.fromJSON}.
   * @example
   * ```ts
   * import { AsymmetricUnit, PlaneGroup } from 'symcrys';
   *
   * const unit = PlaneGroup.of('p3m1').standardSetting().asymmetricUnit();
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
      const inequalities = jsonFilled(
        jsonParts(fields['inequalities'], 'inequalities', operation, inequalityOf),
        'inequalities',
        operation,
      );
      // The dimension is that of the coefficients of the first inequality.
      const first = 'coefficients of entry 0 of inequalities';
      const dimension = jsonDimension((inequalities[0] as Inequality).coefficients.length, first, operation);
      inequalities.forEach((e, i) =>
        jsonOfDimension(e.coefficients.length, `coefficients of entry ${i} of inequalities`, dimension, first, operation),
      );
      const vertices = jsonList(fields['vertices'], 'vertices', operation, (v, name) =>
        jsonVector(v, name, dimension, first, operation),
      );
      const directions = jsonList(fields['directions'], 'directions', operation, (d, name) => {
        const direction = jsonIntegers(d, name, operation);
        jsonOfDimension(direction.length, name, dimension, first, operation);
        return direction;
      });
      const facets = jsonParts(fields['facets'], 'facets', operation, (x) =>
        facetOf(x, inequalities.length, vertices.length),
      );
      const edges = jsonOptional(fields['edges'], (e) => jsonIndices(e, 'edges', inequalities.length, operation));
      if ((edges !== undefined) !== (dimension === 2)) {
        throw new RangeError(`${operation}: an asymmetric unit of the plane has edges, and only it`);
      }
      return given(AsymmetricUnit, inequalities, vertices, facets, directions, edges);
    });
  }

  /**
   * For each edge of a unit of the plane between two successive {@link AsymmetricUnit.vertices},
   * the index of its inequality, counted from 0.
   *
   * Edge i runs from vertex i to vertex i + 1, in a bounded unit the last one back to the first. A
   * strip has no edge between vertices, and the list is empty.
   *
   * @throws RangeError for a unit not of the plane.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p4mm').standardSetting().asymmetricUnit().edges(); // => [4, 3, 0]
   * ```
   */
  edges(): readonly number[] {
    if (this.#edges === undefined) throw onlyOf('units of dimension 2', this.#dimension(), 'AsymmetricUnit.edges');
    return this.#edges;
  }

  /**
   * The inequalities that bound the unit, two for a condition such as 0 ≤ x ≤ 1/2: −x ≤ 0 and
   * 2x ≤ 1.
   *
   * They are those printed for the group, also where one touches no side, such as x ≤ 2/3 of `p3`.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * // 0 ≤ x ≤ 1/2 of pm.
   * LineGroup.of('pm').standardSetting().asymmetricUnit().inequalities(); // => [{ coefficients: [-1], bound: 0 }, { coefficients: [2], bound: 1 }]
   * ```
   */
  inequalities(): readonly Inequality[] {
    return this.#inequalities;
  }

  /**
   * The corners of the unit, in the plane counter-clockwise (from a towards b), on the line its end
   * points.
   *
   * In the plane they begin with the lowest corner, the smallest y and then the smallest x; in a
   * half-strip with the corner where the boundary comes in from infinity. A strip has no corners:
   * given is the point with y = 0 on each of its two lines, 0,0 and 1,0 for 0 ≤ x ≤ 1.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').standardSetting().asymmetricUnit().vertices().map((v) => v.map(String)); // => [['0'], ['1/2']]
   * ```
   */
  vertices(): readonly (readonly Rational[])[] {
    return this.#vertices;
  }

  /**
   * The sides of the unit, in the order of their inequalities: in the plane its edges, those that
   * run to infinity included, on the line its end points.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p4mm').standardSetting().asymmetricUnit().facets().length; // => 3
   * ```
   */
  facets(): readonly Facet[] {
    return this.#facets;
  }

  /**
   * The directions in which the unit extends to infinity, each the shortest integer vector along
   * it; empty for a bounded unit.
   *
   * A half-strip of a frieze group has one, 0,1; a strip has both senses, 0,−1 and 0,1.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * // The half-strip 0 ≤ x ≤ 1/2, 0 ≤ y of p2mm.
   * FriezeGroup.of('p2mm').standardSetting().asymmetricUnit().directions(); // => [[0, 1]]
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
   * JSON.stringify(LineGroup.of('p1').standardSetting().asymmetricUnit()); // => '{"inequalities":[{"coefficients":[-1],"bound":0},{"coefficients":[1],"bound":1}],"vertices":[[{"numerator":0,"denominator":1}],[{"numerator":1,"denominator":1}]],"facets":[{"inequality":0,"vertices":[0]},{"inequality":1,"vertices":[1]}],"directions":[]}'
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
      ...optional('edges', this.#edges),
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
   * const unit = (symbol: string) => FriezeGroup.of(symbol).standardSetting().asymmetricUnit();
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
      sameOptional(this.#edges, o.#edges, sameNumbers)
    );
  }

  /** The dimension of the unit. */
  #dimension(): number {
    return this.#inequalities[0]?.coefficients.length ?? 0;
  }
}

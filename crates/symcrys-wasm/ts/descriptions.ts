// The descriptions of operations and the symmetry directions of a setting (`crates/MAPPING.md`,
// "Descriptions of operations", "Symmetry elements and asymmetric units"): `OperationDescription`,
// a value of the fields of a Seitz symbol with its text form, which the crate makes, reads, writes
// and compares; `AffineOperationDescription`, `SymbolPosition` and `DirectionElements`, results
// that hold the data the crate gave. A result that the crate makes only itself is compared field by field, each field as its
// own type compares (decision 22).
//
// The examples show printed values: of pg ITA 2016, p. 179, of p2gg p. 183, of p4mm p. 186, and of the
// frieze group p2mg ITC Vol. E, p. 38.

import * as native from '../pkg/symcrys_wasm.js';
import {
  jsonByte,
  jsonDirection,
  jsonFieldsOfKind,
  jsonInteger,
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
import { Rational } from './rational.js';
import { GIVEN, given, instance, jsonObject, onlyOf, optional, sameOptional, sameRationals, typed } from './values.js';

/**
 * The kind of a point operation: the identity, the inversion, a rotation, a rotoinversion or a
 * reflection.
 *
 * The inversion of the plane is a rotation, by 180°, that of the line a reflection. Given by
 * {@link OperationDescription.kind}. A string, `'Identity'`, `'Inversion'`, `'Rotation'`,
 * `'Rotoinversion'` or `'Reflection'`; {@link OperationKind.parse} makes it from its name.
 *
 * Guide: {@link https://manganite.github.io/symcrys/operations.html#point-operations | Point operations}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#operations | Operations}.
 *
 * @example
 * ```ts
 * import { OperationDescription } from 'symcrys';
 * import type { OperationKind } from 'symcrys';
 *
 * const kind: OperationKind = OperationDescription.parse('-4+_001', 3).kind;
 * kind; // => 'Rotoinversion'
 * ```
 */
export type OperationKind = 'Identity' | 'Inversion' | 'Rotation' | 'Rotoinversion' | 'Reflection';

/** The functions of {@link OperationKind}. */
export const OperationKind: {
  /**
   * The five kinds: identity, inversion, rotation, rotoinversion, reflection.
   *
   * @example
   * ```ts
   * import { OperationKind } from 'symcrys';
   *
   * OperationKind.ALL; // => ['Identity', 'Inversion', 'Rotation', 'Rotoinversion', 'Reflection']
   * ```
   */
  readonly ALL: readonly OperationKind[];
  /**
   * Writes the name in lower case: `identity`, `inversion`, `rotation`, `rotoinversion` or
   * `reflection`, which {@link OperationKind.parse} reads.
   *
   * @throws TypeError where `x` is no `OperationKind`.
   * @example
   * ```ts
   * import { OperationKind } from 'symcrys';
   *
   * OperationKind.format('Rotoinversion'); // => 'rotoinversion'
   * ```
   */
  format(x: OperationKind): string;
  /**
   * Reads the name, such as `rotation`, and the longer names `identity operation` and
   * `reflection through a plane`, in any case, with white space around it and with white space or
   * `-` between its words.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for any
   * other text.
   * @example
   * ```ts
   * import { OperationKind } from 'symcrys';
   *
   * OperationKind.parse('Reflection'); // => 'Reflection'
   * ```
   */
  parse(text: string): OperationKind;
} = Object.freeze({
  ALL: members.OperationKind,
  format: (x: OperationKind) => call(() => native.operation_kind_format(x)),
  parse: (text: string) => call(() => native.operation_kind_parse(text)) as OperationKind,
});

/**
 * The sense of a rotation n or a rotoinversion n̄ with n = 3, 4 or 6 about its axis: `+` or `-`.
 *
 * `+` is counter-clockwise, seen from the tip of the axis towards the origin; for a rotoinversion
 * it is the sense of its rotation. In the plane `+` turns a towards b, in Cartesian coordinates x
 * towards y. Given by {@link OperationDescription.sense}. A string, `'Plus'` or `'Minus'`;
 * {@link Sense.parse} makes it from its name, `positive` or `negative`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/operations.html#point-operations | Point operations}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#operations | Operations}.
 *
 * @example
 * ```ts
 * import { OperationDescription } from 'symcrys';
 * import type { Sense } from 'symcrys';
 *
 * const sense: Sense | undefined = OperationDescription.parse('3-_111', 3).sense;
 * sense; // => 'Minus'
 * ```
 */
export type Sense = 'Plus' | 'Minus';

/** The functions of {@link Sense}. */
export const Sense: {
  /**
   * The two senses: positive, negative.
   *
   * @example
   * ```ts
   * import { Sense } from 'symcrys';
   *
   * Sense.ALL; // => ['Plus', 'Minus']
   * ```
   */
  readonly ALL: readonly Sense[];
  /**
   * Writes the name, `positive` or `negative`, which {@link Sense.parse} reads. In a Seitz symbol
   * the sense is `+` or `-`, as in `3+_111`.
   *
   * @throws TypeError where `x` is no `Sense`.
   * @example
   * ```ts
   * import { Sense } from 'symcrys';
   *
   * Sense.format('Plus'); // => 'positive'
   * ```
   */
  format(x: Sense): string;
  /**
   * Reads the name, `positive` or `negative`, in any case and with white space around it.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for any
   * other text, `+` and `-` among them.
   * @example
   * ```ts
   * import { Sense } from 'symcrys';
   *
   * Sense.parse('Negative'); // => 'Minus'
   * ```
   */
  parse(text: string): Sense;
} = Object.freeze({
  ALL: members.Sense,
  format: (x: Sense) => call(() => native.sense_format(x)),
  parse: (text: string) => call(() => native.sense_parse(text)) as Sense,
});

/** The fields of a description of an operation as the native module gives them. */
interface DescriptionParts {
  readonly kind: string;
  readonly n: number;
  readonly axis: readonly number[] | undefined;
  readonly sense: string | undefined;
  readonly hasTimeReversal: boolean;
  readonly dimension: number;
}

/** The description of an operation that the crate wrote next. */
function readDescription(r: Flat): OperationDescription {
  const kind = r.text();
  const n = r.number();
  const axis = r.option((t) => t.numbers());
  const sense = r.option((t) => t.text());
  const hasTimeReversal = r.boolean();
  return given(OperationDescription, {
    kind,
    n,
    axis,
    sense,
    hasTimeReversal,
    dimension: r.number(),
  } satisfies DescriptionParts);
}

/** The descriptions of a result of the crate, a list of descriptions. */
export function descriptionsOf(data: Float64Array): readonly OperationDescription[] {
  return Flat.read(data, (r) => r.list(readDescription));
}

/** The fields of a description, its axis by its indices. */
function fieldsOf(d: OperationDescription): Readonly<Record<string, unknown>> {
  return {
    kind: d.kind,
    n: d.n,
    axis: d.axis?.indices,
    sense: d.sense,
    hasTimeReversal: d.hasTimeReversal,
  };
}

/** Writes the fields of a description of a point operation as the native module reads them
 * (`GivenDescription` of `src/analyses.rs`): its kind, n, its axis, its sense and its time
 * reversal, the axis and the sense options. */
function writeDescription(w: Input, d: Readonly<Record<string, unknown>>): void {
  w.text(d['kind'], 'kind');
  w.integer(d['n'], 'n');
  w.option(d['axis'], (w, a) => w.integers(a, 'axis'));
  w.option(d['sense'], (w, s) => w.text(s, 'sense'));
  w.boolean(d['hasTimeReversal'], 'hasTimeReversal');
}

/** The input of the description `d`, an argument of `operation`. */
function descriptionInput(d: OperationDescription, operation: string): Float64Array {
  return Input.of(operation, (w) => writeDescription(w, fieldsOf(d)));
}

/**
 * What a point operation is, by the data of its Seitz symbol: its kind, its number n, its axis and
 * its sense.
 *
 * It is written and read as the Seitz symbol, `3+_111` or `m_1-10` in space, `4+` or `m_10` in the
 * plane, `m_1` on a line, with a prime for time reversal, `2'_001`. Given by
 * {@link Setting.describeOperations}, or made from its symbol by
 * {@link OperationDescription.parse}. Immutable.
 *
 * Guide: {@link https://manganite.github.io/symcrys/operations.html#point-operations | Point operations}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#operations | Operations}.
 *
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * const d = CrystalClass.of('m-3m').standardSetting().describeOperations()[4];
 * d?.toString(); // => '3+_111'
 * d?.axis?.toString(); // => '[111]'
 * ```
 */
export class OperationDescription {
  /**
   * The kind of the operation.
   *
   * @example
   * ```ts
   * import { OperationDescription } from 'symcrys';
   *
   * OperationDescription.parse('m_10', 2).kind; // => 'Reflection'
   * ```
   */
  readonly kind: OperationKind;

  /**
   * The n of a rotation n or a rotoinversion n̄; 2 for a reflection, which is the rotoinversion 2̄,
   * and 1 for the identity and the inversion.
   *
   * @example
   * ```ts
   * import { OperationDescription } from 'symcrys';
   *
   * OperationDescription.parse('6-', 2).n; // => 6
   * ```
   */
  readonly n: number;

  /**
   * The axis of a rotation or a rotoinversion, or the normal of a reflection, as a lattice
   * direction; `undefined` for the identity and the inversion.
   *
   * For an operation of a setting it is the symmetry direction along it, with the sign it has in
   * the printed Seitz symbol, so that at least one index is positive: `3+_-11-1` in the crystal
   * class `m-3m`. An operation described by itself ({@link SymOp.describe}) belongs to no setting;
   * its axis is the shortest lattice vector along it whose first non-zero index is positive. In
   * space this is at times the opposite axis, about which the sense is the opposite too: the same
   * operation, `z,-x,-y`, is then `3-_1-11`.
   *
   * In the plane a rotation has a point and no axis. The normal of a reflection is a lattice vector
   * perpendicular to its line, in hexagonal axes [12] for the line along [10].
   *
   * @example
   * ```ts
   * import { OperationDescription } from 'symcrys';
   *
   * OperationDescription.parse('m_1-10', 3).axis?.indices; // => [1, -1, 0]
   * OperationDescription.parse('-1', 3).axis; // => undefined
   * ```
   */
  readonly axis: Uvw | undefined;

  /**
   * The sense of a rotation or a rotoinversion with n = 3, 4 or 6, which refers to the sign of
   * {@link OperationDescription.axis}; `undefined` for the others.
   *
   * @example
   * ```ts
   * import { OperationDescription } from 'symcrys';
   *
   * OperationDescription.parse('4+', 2).sense; // => 'Plus'
   * ```
   */
  readonly sense: Sense | undefined;

  /**
   * Whether the operation is combined with time reversal; `false` for an operation of a group
   * without time reversal.
   *
   * @example
   * ```ts
   * import { OperationDescription } from 'symcrys';
   *
   * OperationDescription.parse("2'_001", 3).hasTimeReversal; // => true
   * ```
   */
  readonly hasTimeReversal: boolean;

  /** The dimension of the operation described. */
  readonly #dimension: number;

  private constructor(token: typeof GIVEN, parts: DescriptionParts) {
    if (token !== GIVEN) {
      throw new TypeError(
        'OperationDescription: a description is made by symcrys: OperationDescription.parse(' +
          'text, dimension), or describeOperations() of a setting',
      );
    }
    this.kind = parts.kind as OperationKind;
    this.n = parts.n;
    this.axis = parts.axis === undefined ? undefined : given(Uvw, parts.axis);
    this.sense = parts.sense as Sense | undefined;
    this.hasTimeReversal = parts.hasTimeReversal;
    this.#dimension = parts.dimension;
    Object.freeze(this);
  }

  /**
   * Reads a Seitz symbol of a point operation of the dimension, 1, 2 or 3, as
   * {@link OperationDescription.toString} writes it, with white space around it.
   *
   * @throws TypeError where `text` is no string or `dimension` no integer; a `RangeError` for a
   * dimension other than 1, 2 and 3; a {@link SymcrysError} of the kind `Parse` for a text that is
   * no Seitz symbol of a point operation of the dimension.
   * @example
   * ```ts
   * import { OperationDescription } from 'symcrys';
   *
   * const d = OperationDescription.parse('3+_111', 3);
   * [d.kind, d.n, d.sense]; // => ['Rotation', 3, 'Plus']
   * ```
   */
  static parse(text: string, dimension: number): OperationDescription {
    return Flat.read(call(() => native.operation_description_parse(text, dimension)), readDescription);
  }

  /**
   * Reads the JSON form that {@link OperationDescription.toJSON} writes,
   * `{ kind, n, axis?, sense?, hasTimeReversal, dimension }`.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for a
   * dimension other than 1, 2 and 3, for an axis of another dimension, and for fields that describe
   * no point operation of the dimension or not as they are written: a reflection without an axis,
   * an identity with one, another n than that of the kind, an axis whose indices are not coprime or
   * none of them positive; a {@link SymcrysError} of the kind `Overflow` for an integer beyond
   * ±(2⁵³ − 1); the errors of {@link Uvw.fromJSON}.
   * @example
   * ```ts
   * import { OperationDescription } from 'symcrys';
   *
   * const json = JSON.stringify(OperationDescription.parse('4-_001', 3));
   * OperationDescription.fromJSON(JSON.parse(json)).toString(); // => '4-_001'
   * ```
   */
  static fromJSON(json: unknown): OperationDescription {
    const operation = 'OperationDescription.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(
        json,
        'OperationDescription',
        '{ kind, n, axis?, sense?, hasTimeReversal, dimension }',
        operation,
      );
      const axis = jsonOptional(fields['axis'], (a) => jsonPart(a, 'axis', operation, Uvw.fromJSON).indices);
      return Flat.read(
        call(() =>
          native.operation_description_from_json(
            Input.of(operation, (w) => writeDescription(w, { ...fields, axis })),
            fields['dimension'],
          ),
        ),
        readDescription,
      );
    });
  }

  /**
   * The JSON form, the fields and the dimension, which {@link OperationDescription.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { OperationDescription } from 'symcrys';
   *
   * JSON.stringify(OperationDescription.parse('2', 2)); // => '{"kind":"Rotation","n":2,"hasTimeReversal":false,"dimension":2}'
   * ```
   */
  toJSON(): {
    kind: OperationKind;
    n: number;
    axis?: Uvw;
    sense?: Sense;
    hasTimeReversal: boolean;
    dimension: number;
  } {
    return {
      kind: this.kind,
      n: this.n,
      ...optional('axis', this.axis),
      ...optional('sense', this.sense),
      hasTimeReversal: this.hasTimeReversal,
      dimension: this.#dimension,
    };
  }

  /**
   * The Seitz symbol, written in one line: the sense as `+` or `-`, a prime for time reversal, the
   * axis after `_`, and a minus sign for the overbar.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('4mm').standardSetting().describeOperations().map(String); // => ['1', '2', '4+', '4-', 'm_10', 'm_01', 'm_1-1', 'm_11']
   * ```
   */
  toString(): string {
    return call(() =>
      native.operation_description_to_string(descriptionInput(this, 'OperationDescription.toString'), this.#dimension),
    );
  }

  /**
   * Whether the two are the same description; descriptions of different dimensions never are.
   *
   * @throws TypeError where `other` is no `OperationDescription`.
   * @example
   * ```ts
   * import { OperationDescription } from 'symcrys';
   *
   * OperationDescription.parse('1', 3).equals(OperationDescription.parse(' 1 ', 3)); // => true
   * OperationDescription.parse('1', 3).equals(OperationDescription.parse('1', 2)); // => false
   * ```
   */
  equals(other: OperationDescription): boolean {
    const operation = 'OperationDescription.equals';
    const o = instance(other, OperationDescription, 'other', operation);
    return call(() =>
      native.operation_description_equals(
        descriptionInput(this, operation),
        this.#dimension,
        descriptionInput(o, operation),
        o.#dimension,
      ),
    );
  }
}

/** The fields of the elements along a symmetry direction as the native module gives them. */
interface ElementsParts {
  readonly direction: readonly number[];
  readonly hasMirror: boolean;
  readonly rotation: number | undefined;
  readonly rotoinversion: number | undefined;
}

/** The elements along a direction that the crate wrote next. */
function readElements(r: Flat): DirectionElements {
  const direction = r.numbers();
  const hasMirror = r.boolean();
  const rotation = r.option((t) => t.number());
  const rotoinversion = r.option((t) => t.number());
  return given(DirectionElements, {
    direction,
    hasMirror,
    rotation,
    rotoinversion,
  } satisfies ElementsParts);
}

/**
 * The symmetry elements along one symmetry direction of a point group: whether a mirror is normal
 * to it and, in space, the highest rotation and the highest rotoinversion about it.
 *
 * In the plane a rotation has a point and not an axis, so that only a mirror line is asked for; on
 * a line the mirror is the point of the reflection. Given by {@link Setting.symbolPositions}.
 * Immutable.
 *
 * Guide: {@link https://manganite.github.io/symcrys/settings.html#the-positions-of-a-symbol | The positions of a symbol}.
 *
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * const [first] = CrystalClass.of('4/mmm').standardSetting().symbolPositions();
 * const along = first?.directions[0];
 * along?.direction().toString(); // => '[001]'
 * [along?.rotation(), along?.hasMirror()]; // => [4, true]
 * ```
 */
export class DirectionElements {
  readonly #direction: Uvw;
  readonly #hasMirror: boolean;
  readonly #rotation: number | undefined;
  readonly #rotoinversion: number | undefined;

  private constructor(token: typeof GIVEN, parts: ElementsParts) {
    if (token !== GIVEN) {
      throw new TypeError('DirectionElements: the elements are given by symbolPositions()');
    }
    this.#direction = given(Uvw, parts.direction);
    this.#hasMirror = parts.hasMirror;
    this.#rotation = parts.rotation;
    this.#rotoinversion = parts.rotoinversion;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link DirectionElements.toJSON} writes,
   * `{ direction, hasMirror, rotation?, rotoinversion? }`, the rotations only for a direction of
   * space.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for
   * the zero direction, a rotation for a direction of the plane or of a line, or an order beyond 0
   * to 255; a {@link SymcrysError} of the kind `Overflow` for an order beyond ±(2⁵³ − 1); the
   * errors of {@link Uvw.fromJSON}.
   * @example
   * ```ts
   * import { DirectionElements } from 'symcrys';
   *
   * const e = DirectionElements.fromJSON({ direction: { indices: [0, 0, 1] }, hasMirror: true, rotation: 4 });
   * [e.rotation(), e.rotoinversion()]; // => [4, undefined]
   * ```
   */
  static fromJSON(json: unknown): DirectionElements {
    const operation = 'DirectionElements.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(
        json,
        'DirectionElements',
        '{ direction, hasMirror, rotation?, rotoinversion? }',
        operation,
      );
      const direction = jsonPart(fields['direction'], 'direction', operation, Uvw.fromJSON);
      jsonDirection(direction.indices, 'direction', operation);
      const hasMirror = typed(fields['hasMirror'], 'boolean', 'hasMirror', operation);
      // An order of the crate's type, of 8 bits, of space only; no value of the domain is checked.
      const order = (name: string): number | undefined =>
        jsonOptional(fields[name], (value) => {
          const n = jsonByte(value, name, operation);
          if (direction.indices.length !== 3) {
            throw new RangeError(
              `${operation}: ${name} is given in space only, not of a direction of dimension ` +
                `${direction.indices.length}`,
            );
          }
          return n;
        });
      return given(DirectionElements, {
        direction: direction.indices,
        hasMirror,
        rotation: order('rotation'),
        rotoinversion: order('rotoinversion'),
      } satisfies ElementsParts);
    });
  }

  /**
   * The symmetry direction, such as [001]. Its sign has no meaning: the elements along [-1-10] are
   * those along [110].
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').standardSetting().symbolPositions()[0]?.directions.map((e) => String(e.direction())); // => ['[10]', '[01]', '[-1-1]']
   * ```
   */
  direction(): Uvw {
    return this.#direction;
  }

  /**
   * Whether a mirror is normal to the direction: a mirror plane, in the plane a mirror line, on a
   * line the point of the reflection.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').standardSetting().symbolPositions()[0]?.directions[0]?.hasMirror(); // => true
   * ```
   */
  hasMirror(): boolean {
    return this.#hasMirror;
  }

  /**
   * The highest n of a rotation about the direction, 2, 3, 4 or 6; `undefined` where there is none.
   *
   * @throws RangeError for a direction of the plane or of a line, about which there is no rotation.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').standardSetting().symbolPositions()[0]?.directions[0]?.rotation(); // => 3
   * ```
   */
  rotation(): number | undefined {
    this.#space('DirectionElements.rotation');
    return this.#rotation;
  }

  /**
   * The highest n of a rotoinversion n̄ about the direction, 3, 4 or 6; `undefined` where there is
   * none. The rotoinversion 2̄ is the mirror normal to it ({@link DirectionElements.hasMirror}).
   *
   * @throws RangeError for a direction of the plane or of a line, about which there is no rotation.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').standardSetting().symbolPositions()[0]?.directions[0]?.rotoinversion(); // => 3
   * ```
   */
  rotoinversion(): number | undefined {
    this.#space('DirectionElements.rotoinversion');
    return this.#rotoinversion;
  }

  /**
   * The JSON form, which {@link DirectionElements.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * JSON.stringify(LinePointGroup.of('m').standardSetting().symbolPositions()[0]?.directions[0]); // => '{"direction":{"indices":[1]},"hasMirror":true}'
   * ```
   */
  toJSON(): { direction: Uvw; hasMirror: boolean; rotation?: number; rotoinversion?: number } {
    return {
      direction: this.#direction,
      hasMirror: this.#hasMirror,
      ...optional('rotation', this.#rotation),
      ...optional('rotoinversion', this.#rotoinversion),
    };
  }

  /**
   * Whether the two are the same elements along the same direction.
   *
   * @throws TypeError where `other` is no `DirectionElements`.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * const [a, b] = CrystalClass.of('mmm').standardSetting().symbolPositions();
   * a?.directions[0]?.equals(a.directions[0]); // => true
   * a?.directions[0]?.equals(b!.directions[0]!); // => false
   * ```
   */
  equals(other: DirectionElements): boolean {
    const o = instance(other, DirectionElements, 'other', 'DirectionElements.equals');
    return (
      o.#direction.equals(this.#direction) &&
      o.#hasMirror === this.#hasMirror &&
      o.#rotation === this.#rotation &&
      o.#rotoinversion === this.#rotoinversion
    );
  }

  /** Refuses a call of `operation` of space only for a direction of another dimension. */
  #space(operation: string): void {
    const n = this.#direction.indices.length;
    if (n !== 3) throw onlyOf('directions of dimension 3', n, operation);
  }
}

/**
 * One position of the Hermann–Mauguin symbol of a point group: its entry, and the symmetry
 * directions to which it refers, each with the elements along it.
 *
 * The full symbol `4/m 2/m 2/m` has the positions of [001], of [100] and [010], and of [1-10] and
 * [110]. Given by {@link Setting.symbolPositions}. Immutable.
 *
 * The symmetry directions follow the International Tables; those of a monoclinic symbol are a, b and
 * c, one for each position.
 *
 * Guide: {@link https://manganite.github.io/symcrys/settings.html#the-positions-of-a-symbol | The positions of a symbol}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#groups-and-symbols | Groups and symbols}.
 *
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * const positions = CrystalClass.of('4/mmm').standardSetting().symbolPositions();
 * positions.map((p) => p.symbol); // => ['4/m', '2/m', '2/m']
 * ```
 */
export class SymbolPosition {
  /**
   * The number of the position, from 1; in the plane it counts the positions after the rotation
   * point.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('m-3m').standardSetting().symbolPositions().map((p) => p.position); // => [1, 2, 3]
   * ```
   */
  readonly position: number;

  /**
   * The entry of the full symbol at the position, such as `4/m`, `-3` or `1`, with the primes of
   * time reversal, `4'/m`; `undefined` where the symbol ends before it, as at the positions 2 and 3
   * of the class `4`.
   *
   * An entry `1` says that the group has no symmetry along the directions, as the last one of
   * `3 2 1`.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4').standardSetting().symbolPositions().map((p) => p.symbol); // => ['4', undefined, undefined]
   * ```
   */
  readonly symbol: string | undefined;

  /**
   * The symmetry directions of the position, each with the elements along it: [100], [010] and
   * [001] for the first position of a cubic class.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('m-3m').standardSetting().symbolPositions()[1]?.directions.length; // => 4
   * ```
   */
  readonly directions: readonly DirectionElements[];

  private constructor(
    token: typeof GIVEN,
    position: number,
    symbol: string | undefined,
    directions: readonly DirectionElements[],
  ) {
    if (token !== GIVEN) {
      throw new TypeError('SymbolPosition: the positions are given by symbolPositions()');
    }
    this.position = position;
    this.symbol = symbol;
    this.directions = Object.freeze([...directions]);
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link SymbolPosition.toJSON} writes,
   * `{ position, symbol?, directions }`.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for a
   * position below 1 or directions of different dimensions; a {@link SymcrysError} of the kind
   * `Overflow` for a position beyond ±(2⁵³ − 1); the errors of {@link DirectionElements.fromJSON}.
   * @example
   * ```ts
   * import { CrystalClass, SymbolPosition } from 'symcrys';
   *
   * const [p] = CrystalClass.of('6/mmm').standardSetting().symbolPositions();
   * SymbolPosition.fromJSON(JSON.parse(JSON.stringify(p))).equals(p!); // => true
   * ```
   */
  static fromJSON(json: unknown): SymbolPosition {
    const operation = 'SymbolPosition.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(
        json,
        'SymbolPosition',
        '{ position, symbol?, directions }',
        operation,
      );
      const position = jsonInteger(fields['position'], 'position', operation, 1);
      const symbol = jsonOptional(fields['symbol'], (s) => typed(s, 'string', 'symbol', operation));
      const elements = jsonParts(fields['directions'], 'directions', operation, DirectionElements.fromJSON);
      const dimension = elements[0]?.direction().indices.length;
      if (dimension !== undefined) {
        elements.forEach((e, i) =>
          jsonOfDimension(
            e.direction().indices.length,
            `entry ${i} of directions`,
            dimension,
            'entry 0 of directions',
            operation,
          ),
        );
      }
      return given(SymbolPosition, position, symbol, elements);
    });
  }

  /**
   * The JSON form, which {@link SymbolPosition.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * JSON.stringify(LinePointGroup.of('1').standardSetting().symbolPositions()); // => '[{"position":1,"symbol":"1","directions":[{"direction":{"indices":[1]},"hasMirror":false}]}]'
   * ```
   */
  toJSON(): { position: number; symbol?: string; directions: readonly DirectionElements[] } {
    return {
      position: this.position,
      ...optional('symbol', this.symbol),
      directions: this.directions,
    };
  }

  /**
   * Whether the two are the same position, with the same entry and the same elements.
   *
   * @throws TypeError where `other` is no `SymbolPosition`.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * const [a, b] = CrystalClass.of('mmm').standardSetting().symbolPositions();
   * a?.equals(b!); // => false
   * ```
   */
  equals(other: SymbolPosition): boolean {
    const o = instance(other, SymbolPosition, 'other', 'SymbolPosition.equals');
    return (
      o.position === this.position &&
      o.symbol === this.symbol &&
      o.directions.length === this.directions.length &&
      o.directions.every((d, i) => d.equals(this.directions[i] as DirectionElements))
    );
  }
}

/** The positions of a result of the crate, a list of the positions of the symmetry directions. */
export function positionsOf(data: Float64Array): readonly SymbolPosition[] {
  return Flat.read(data, (r) =>
    r.list((t) => {
      const position = t.number();
      const symbol = t.option((u) => u.text());
      return given(SymbolPosition, position, symbol, t.list(readElements));
    }),
  );
}

/**
 * The kind of a symmetry operation of a group with translations: the identity, a translation, a
 * rotation, a screw rotation, the inversion, a rotoinversion, a reflection or a glide reflection.
 *
 * The inversion of the plane is a rotation, by 180°, that of the line a reflection. Given by
 * {@link AffineOperationDescription.kind}. A string, such as `'ScrewRotation'`;
 * {@link AffineOperationKind.parse} makes it from its name.
 *
 * Guide: {@link https://manganite.github.io/symcrys/operations.html#operations-with-a-translation-part | Operations with a translation part}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#operations | Operations}.
 *
 * @example
 * ```ts
 * import { PlaneGroup } from 'symcrys';
 * import type { AffineOperationKind } from 'symcrys';
 *
 * // The glide reflection -x,y+1/2 of pg.
 * const kind: AffineOperationKind | undefined = PlaneGroup.of('pg').standardSetting().operations()[1]?.describe().kind;
 * kind; // => 'GlideReflection'
 * ```
 */
export type AffineOperationKind =
  | 'Identity' | 'Translation' | 'Rotation' | 'ScrewRotation' | 'Inversion' | 'Rotoinversion'
  | 'Reflection' | 'GlideReflection';

/** The functions of {@link AffineOperationKind}. */
export const AffineOperationKind: {
  /**
   * The eight kinds: identity, translation, rotation, screw rotation, inversion, rotoinversion,
   * reflection, glide reflection.
   *
   * @example
   * ```ts
   * import { AffineOperationKind } from 'symcrys';
   *
   * AffineOperationKind.ALL.length; // => 8
   * ```
   */
  readonly ALL: readonly AffineOperationKind[];
  /**
   * Writes the name in lower case: `identity`, `translation`, `rotation`, `screw rotation`,
   * `inversion`, `rotoinversion`, `reflection` or `glide reflection`, which
   * {@link AffineOperationKind.parse} reads.
   *
   * @throws TypeError where `x` is no `AffineOperationKind`.
   * @example
   * ```ts
   * import { AffineOperationKind } from 'symcrys';
   *
   * AffineOperationKind.format('GlideReflection'); // => 'glide reflection'
   * ```
   */
  format(x: AffineOperationKind): string;
  /**
   * Reads the name, such as `screw rotation`, and the longer names `identity operation` and
   * `reflection through a plane`, in any case, with white space around it and with white space or
   * `-` between its words.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for any
   * other text.
   * @example
   * ```ts
   * import { AffineOperationKind } from 'symcrys';
   *
   * AffineOperationKind.parse(' Screw  Rotation '); // => 'ScrewRotation'
   * ```
   */
  parse(text: string): AffineOperationKind;
} = Object.freeze({
  ALL: members.AffineOperationKind,
  format: (x: AffineOperationKind) => call(() => native.affine_operation_kind_format(x)),
  parse: (text: string) =>
    call(() => native.affine_operation_kind_parse(text)) as AffineOperationKind,
});

/** The description of an affine operation that the crate wrote next. */
function readAffineDescription(r: Flat): AffineOperationDescription {
  const kind = r.text();
  const linear = readDescription(r);
  const translation = r.option((t) => t.rationals());
  const location = r.option(readCoordinates);
  const intrinsicTranslation = r.option((t) => t.rationals());
  return given(
    AffineOperationDescription,
    kind,
    linear,
    translation,
    location,
    intrinsicTranslation,
    r.option((t) => t.rationals()),
  );
}

/** The description of an affine operation of a result of the crate. */
export function affineDescriptionOf(data: Float64Array): AffineOperationDescription {
  return Flat.read(data, readAffineDescription);
}

/** The descriptions of affine operations of a result of the crate, a list of descriptions. */
export function affineDescriptionsOf(data: Float64Array): readonly AffineOperationDescription[] {
  return Flat.read(data, (r) => r.list(readAffineDescription));
}

/** The fields of `d` as the native module reads them (`Fields` of `src/affine.rs`), for
 * `operation`. */
function affineInput(d: AffineOperationDescription, operation: string): Float64Array {
  return Input.of(operation, (w) => {
    w.text(d.kind, 'kind');
    writeDescription(w, fieldsOf(d.linear));
    w.option(d.translation, (w, t) => w.rationals(t, 'the translation'));
    w.option(d.location, writeCoordinates);
    w.option(d.intrinsicTranslation, (w, t) => w.rationals(t, 'the intrinsic translation'));
    w.option(d.inversionPoint, (w, t) => w.rationals(t, 'the inversion point'));
  });
}

/**
 * What an operation (W, w) is: its kind, its linear part, the location of its symmetry element, and
 * its screw or glide vector.
 *
 * The operation is described as it is given, not modulo the lattice: `-x,-y` is the rotation about
 * 0,0, `-x+1,-y` the one about 1/2,0. Every field is exact and in the basis of the operation. Given
 * by {@link Setting.describeOperations}, {@link SymOp.describe} and
 * {@link AffineGroup.describeOperations}. Immutable.
 *
 * Guide: {@link https://manganite.github.io/symcrys/operations.html#operations-with-a-translation-part | Operations with a translation part}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#operations | Operations}.
 *
 * @example
 * ```ts
 * import { FriezeGroup } from 'symcrys';
 *
 * // p2mg: the mirror line 1/4,y and the glide line x,0.
 * const [, , m, g] = FriezeGroup.of('p2mg').standardSetting().describeOperations();
 * [m?.kind, String(m?.location)]; // => ['Reflection', '1/4,y']
 * [g?.kind, String(g?.location), g?.intrinsicTranslation?.map(String)]; // => ['GlideReflection', 'x,0', ['1/2', '0']]
 * ```
 */
export class AffineOperationDescription {
  /**
   * The kind of the operation.
   *
   * An operation whose screw or glide vector is a lattice vector is a screw rotation or a glide
   * reflection as well, such as `-x,-y,z+1`, although its axis is one of the rotation `-x,-y,z`.
   *
   * @example
   * ```ts
   * import { Rational, SymOp } from 'symcrys';
   *
   * // -x+1/2,-y: the rotation 2 about 1/4,0.
   * new SymOp([[-1, 0], [0, -1]], [new Rational(1, 2), Rational.ZERO]).describe().kind; // => 'Rotation'
   * ```
   */
  readonly kind: AffineOperationKind;

  /**
   * The linear part W described as a point operation, the R of the Seitz symbol {R|w}.
   *
   * For an operation of a setting, its axis has the sign it has in the printed Seitz symbol; for
   * one described by itself, the axis is the one whose first non-zero index is positive, in space
   * at times the opposite one ({@link OperationDescription.axis}).
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p4mm').standardSetting().describeOperations().map((d) => String(d.linear)); // => ['1', '2', '4+', '4-', 'm_10', 'm_01', 'm_1-1', 'm_11']
   * ```
   */
  readonly linear: OperationDescription;

  /**
   * The vector w of a translation; `undefined` for the other kinds.
   *
   * @example
   * ```ts
   * import { Rational, SymOp } from 'symcrys';
   *
   * const half = new Rational(1, 2);
   * new SymOp([[1, 0], [0, 1]], [half, half]).describe().translation?.map(String); // => ['1/2', '1/2']
   * ```
   */
  readonly translation: readonly Rational[] | undefined;

  /**
   * The symmetry element, by the coordinates of its points: `1/4,1/4` for a point, `1/4,y` or
   * `x+1/2,-x` for a line, `x,1/4,z` for a plane; `undefined` for the identity and a translation.
   *
   * It is the point or axis of a rotation, the axis of a screw rotation, the plane or line of a
   * reflection or a glide reflection, the axis of a rotoinversion and the point of an inversion. On
   * a line and in the plane the text is the printed one. In space print at times writes the same
   * element otherwise, `x,x-1/4,1/8` for `x+1/4,x,1/8`.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // p2gg: the rotation point 0,0 and the glide lines 1/4,y and x,1/4.
   * PlaneGroup.of('p2gg').standardSetting().describeOperations().map((d) => d.location?.toString()); // => [undefined, '0,0', '1/4,y', 'x,1/4']
   * ```
   */
  readonly location: Coordinates | undefined;

  /**
   * The screw vector of a screw rotation, along its axis, or the glide vector of a glide
   * reflection, along its plane or line; `undefined` for the other kinds.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('pg').standardSetting().describeOperations()[1]?.intrinsicTranslation?.map(String); // => ['0', '1/2']
   * ```
   */
  readonly intrinsicTranslation: readonly Rational[] | undefined;

  /**
   * The inversion point of a rotoinversion, the one point it leaves fixed; `undefined` for the
   * other kinds. The inversion has its point as its {@link AffineOperationDescription.location}.
   *
   * @example
   * ```ts
   * import { Rational, SymOp } from 'symcrys';
   *
   * // y,-x,-z+1/2: the rotoinversion -4 with its inversion point 0,0,1/4.
   * const op = new SymOp([[0, 1, 0], [-1, 0, 0], [0, 0, -1]], [Rational.ZERO, Rational.ZERO, new Rational(1, 2)]);
   * op.describe().inversionPoint?.map(String); // => ['0', '0', '1/4']
   * ```
   */
  readonly inversionPoint: readonly Rational[] | undefined;

  private constructor(
    token: typeof GIVEN,
    kind: AffineOperationKind,
    linear: OperationDescription,
    translation: readonly Rational[] | undefined,
    location: Coordinates | undefined,
    intrinsicTranslation: readonly Rational[] | undefined,
    inversionPoint: readonly Rational[] | undefined,
  ) {
    if (token !== GIVEN) {
      throw new TypeError(
        'AffineOperationDescription: a description is given by describe() of an affine ' +
          'operation or describeOperations() of a setting',
      );
    }
    this.kind = kind;
    this.linear = linear;
    this.translation = translation;
    this.location = location;
    this.intrinsicTranslation = intrinsicTranslation;
    this.inversionPoint = inversionPoint;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link AffineOperationDescription.toJSON} writes, `{ kind, linear,
   * translation?, location?, intrinsicTranslation?, inversionPoint? }`.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for a
   * linear part with time reversal, for a field that the kind does not have or one of its fields
   * that is missing, and for fields of different dimensions; the errors of the `fromJSON` of
   * `OperationDescription`, `Coordinates` and `Rational`.
   * @example
   * ```ts
   * import { AffineOperationDescription, PlaneGroup } from 'symcrys';
   *
   * const [, , b] = PlaneGroup.of('p2gg').standardSetting().describeOperations();
   * AffineOperationDescription.fromJSON(JSON.parse(JSON.stringify(b))).equals(b!); // => true
   * ```
   */
  static fromJSON(json: unknown): AffineOperationDescription {
    const operation = 'AffineOperationDescription.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(
        json,
        'AffineOperationDescription',
        '{ kind, linear, translation?, location?, intrinsicTranslation?, inversionPoint? }',
        operation,
      );
      const k = call(() => native.affine_operation_kind_from_json(fields['kind'])) as AffineOperationKind;
      const linear = jsonPart(fields['linear'], 'linear', operation, OperationDescription.fromJSON);
      // Of an affine operation without time reversal, the only one that is described.
      if (linear.hasTimeReversal) {
        throw new RangeError(
          `${operation}: hasTimeReversal of linear must be false: an affine operation is described without time reversal`,
        );
      }
      const dimension = linear.toJSON().dimension;
      const vector = (name: string) =>
        jsonOptional(fields[name], (v) => jsonVector(v, name, dimension, 'linear', operation));
      const translation = vector('translation');
      const intrinsicTranslation = vector('intrinsicTranslation');
      const inversionPoint = vector('inversionPoint');
      const location = jsonOptional(fields['location'], (c) => jsonPart(c, 'location', operation, Coordinates.fromJSON));
      if (location !== undefined) {
        jsonOfDimension(location.linear.length, 'location', dimension, 'linear', operation);
      }
      jsonFieldsOfKind(
        [
          ['translation', translation, k === 'Translation'],
          ['location', location, k !== 'Identity' && k !== 'Translation'],
          ['intrinsicTranslation', intrinsicTranslation, k === 'ScrewRotation' || k === 'GlideReflection'],
          ['inversionPoint', inversionPoint, k === 'Rotoinversion'],
        ],
        `an operation of the kind ${k}`,
        operation,
      );
      return given(
        AffineOperationDescription,
        k,
        linear,
        translation,
        location,
        intrinsicTranslation,
        inversionPoint,
      );
    });
  }

  /**
   * The direction of the line of a reflection or a glide reflection of the plane, the shortest
   * lattice vector along it whose first non-zero index is positive; `undefined` for the other kinds
   * and for an operation of space or of a line.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // p4mm: the mirror lines 0,y, x,0, x,x and x,-x.
   * PlaneGroup.of('p4mm').standardSetting().describeOperations().slice(4).map((d) => String(d.lineDirection())); // => ['[01]', '[10]', '[11]', '[1-1]']
   * ```
   */
  lineDirection(): Uvw | undefined {
    const data = call(() =>
      native.affine_operation_description_line_direction(
        affineInput(this, 'AffineOperationDescription.lineDirection'),
        this.linear.toJSON().dimension,
      ),
    );
    const indices = Flat.read(data, (r) => r.option((t) => t.numbers()));
    return indices === undefined ? undefined : given(Uvw, indices);
  }

  /**
   * The symbol of the operation of the plane or the line, as the International Tables write it for
   * a plane group: the kind with the glide or translation vector, then the location of the element,
   * such as `4+ 0,0`, `m 1/4,y`, `a x,1/4`, `g(1/2,1/2) x,x`, `t(1/2,1/2)` or `1`; on a line `m 0`.
   *
   * The letters `a` and `b` stand for the glides by exactly half of that basis vector; every other
   * glide is `g` with its vector, `g(3/2,0) x,0`, so that no two operations of a group have the
   * same symbol. An operation of a frieze group is written alike, `a x,0`, where the tables of
   * these groups print `g x,0`. The symbol is made of the fields as they are, those of a JSON form
   * included, which have to belong to one operation.
   *
   * @throws RangeError for an operation of space.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p4gm').standardSetting().describeOperations().map((d) => d.symbol()); // => ['1', '2 0,0', '4+ 0,0', '4- 0,0', 'b 1/4,y', 'a x,1/4', 'g(1/2,1/2) x,x', 'm x+1/2,-x']
   * ```
   */
  symbol(): string {
    const operation = 'AffineOperationDescription.symbol';
    return call(() =>
      native.affine_operation_description_symbol(affineInput(this, operation), this.linear.toJSON().dimension),
    );
  }

  /**
   * The JSON form, the fields that the kind has, which {@link AffineOperationDescription.fromJSON}
   * reads.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * JSON.stringify(LineGroup.of('pm').standardSetting().describeOperations()[1]); // => '{"kind":"Reflection","linear":{"kind":"Reflection","n":2,"axis":{"indices":[1]},"hasTimeReversal":false,"dimension":1},"location":{"linear":[[0]],"constant":[{"numerator":0,"denominator":1}]}}'
   * ```
   */
  toJSON(): {
    kind: AffineOperationKind;
    linear: OperationDescription;
    translation?: readonly Rational[];
    location?: Coordinates;
    intrinsicTranslation?: readonly Rational[];
    inversionPoint?: readonly Rational[];
  } {
    return {
      kind: this.kind,
      linear: this.linear,
      ...optional('translation', this.translation),
      ...optional('location', this.location),
      ...optional('intrinsicTranslation', this.intrinsicTranslation),
      ...optional('inversionPoint', this.inversionPoint),
    };
  }

  /**
   * Whether the two are the same description; descriptions of different dimensions never are.
   *
   * @throws TypeError where `other` is no `AffineOperationDescription`.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * const [a, b] = PlaneGroup.of('p2').standardSetting().describeOperations();
   * a?.equals(PlaneGroup.of('p2').standardSetting().describeOperations()[0]!); // => true
   * a?.equals(b!); // => false
   * ```
   */
  equals(other: AffineOperationDescription): boolean {
    const o = instance(other, AffineOperationDescription, 'other', 'AffineOperationDescription.equals');
    return (
      o.kind === this.kind &&
      o.linear.equals(this.linear) &&
      sameRationals(o.translation, this.translation) &&
      sameOptional(this.location, o.location, (a, b) => a.equals(b)) &&
      sameRationals(o.intrinsicTranslation, this.intrinsicTranslation) &&
      sameRationals(o.inversionPoint, this.inversionPoint)
    );
  }
}

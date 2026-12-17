// The descriptions of operations and the symmetry directions of a setting (`crates/MAPPING.md`,
// "Descriptions of operations", "Symmetry elements and asymmetric units"): `OperationDescription`,
// a value of the fields of a Seitz symbol with its text form, which the crate makes, reads, writes
// and compares; `AffineOperationDescription`, `SymmetryPosition` and `DirectionElements`, results
// that hold the data the crate gave. A result that the crate makes only itself is compared field by field, each field as its
// own type compares (decision 22).

import * as native from '../pkg/symcrys_wasm.js';
import { entriesOf, instance, jsonInteger, jsonObject } from './arguments.js';
import { Coordinates, readCoordinates, writeCoordinates } from './coordinates.js';
import { call, within } from './errors.js';
import { Flat, Input } from './flat.js';
import { Uvw } from './indices.js';
import * as members from './members.js';
import { Rational } from './rational.js';
import { GIVEN, describe, given } from './values.js';

/**
 * The kind of a point operation, by the name of its variant: the identity 1, the inversion 1̄, a
 * rotation n, a rotoinversion n̄ (n = 3, 4, 6) and a reflection m, the rotoinversion 2̄.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.OperationKind.html | OperationKind} of
 * the crate.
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

/**
 * The sense of a rotation or rotoinversion of order 3, 4 or 6 about its axis, by the name of its
 * variant: `Plus`, counter-clockwise, or `Minus`, clockwise.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.Sense.html | Sense} of the crate.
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
export function descriptionsOf(data: Float64Array): OperationDescription[] {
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
  w.text(d['kind'], 'the kind');
  w.integer(d['n'], 'n');
  w.option(d['axis'], (w, a) => w.integers(a, 'the axis'));
  w.option(d['sense'], (w, s) => w.text(s, 'the sense'));
  w.boolean(d['hasTimeReversal'], 'hasTimeReversal');
}

/** The input of the description `d`, an argument of `operation`. */
function descriptionInput(d: OperationDescription, operation: string): Float64Array {
  return Input.of(operation, (w) => writeDescription(w, fieldsOf(d)));
}

/**
 * A point operation described as ITA names it: its kind, n, axis and sense, the data of its
 * Seitz symbol (ITA 2016 § 1.4.2.2, pp. 51–53), and whether it is combined with time reversal.
 * Immutable; written as the Seitz symbol plainly, `3+_111`, `m_1-10`, `2'_001`, in the plane `4+`,
 * `m_10`, on a line `m_1`. Its dimension is that of the operation it describes.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.OperationDescription.html |
 * OperationDescription} of the crate.
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * const d = CrystalClass.of('m-3m').defaultSetting().describeOperations()[4];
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
   * The n of n or n̄: 1 for the identity and the inversion, 2 for a reflection (m = 2̄).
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
   * The axis of a rotation or rotoinversion, the normal of a reflection: the lattice symmetry
   * direction along it (ITA 2016 Table 2.1.3.1, p. 151), reversed where none of its components
   * is positive; `undefined` for the identity, the inversion and a rotation of the plane.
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
   * The sense, for n = 3, 4, 6, about the sign of {@link OperationDescription.axis};
   * `undefined` otherwise.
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
   * Whether the operation is combined with time reversal; `false` in a crystal class.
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
        'OperationDescription: a description is made by the crate: OperationDescription.parse(' +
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
   * The description that a Seitz symbol writes, as {@link OperationDescription.toString} writes
   * it, of a point operation of the dimension given (ITA 2016 Tables 1.4.2.1–1.4.2.5,
   * pp. 52–53).
   *
   * @throws TypeError where `text` is no string or `dimension` no integer; a `RangeError` for a
   * dimension other than 1, 2 or 3; a {@link SymcrysError} of the kind `Parse` for a symbol of no
   * point operation of the dimension.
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
   * Reads the JSON form that {@link OperationDescription.toJSON} writes, `{ kind, n, axis?,
   * sense?, hasTimeReversal, dimension }`, the axis as the JSON form of a `Uvw`.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for
   * a dimension other than 1, 2 or 3, or an axis of another dimension.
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
      const axis = fields['axis'] === undefined ? undefined : Uvw.fromJSON(fields['axis']).indices;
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
   * The JSON form: the fields, the axis as the JSON form of a `Uvw`, and the dimension, which
   * {@link OperationDescription.fromJSON} reads.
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
      ...(this.axis === undefined ? {} : { axis: this.axis }),
      ...(this.sense === undefined ? {} : { sense: this.sense }),
      hasTimeReversal: this.hasTimeReversal,
      dimension: this.#dimension,
    };
  }

  /**
   * The text form, the Seitz symbol written plainly: the symbol, the sense as `+` or `-`, a prime
   * for time reversal, the axis after `_` with a minus sign for the overbar.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('4mm').defaultSetting().describeOperations().map(String); // => ['1', '2', '4+', '4-', 'm_10', 'm_01', 'm_1-1', 'm_11']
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
 * The elements along one symmetry direction of a setting: the direction, whether a mirror is
 * normal to it and, in space, the highest rotation n and the highest rotoinversion n̄ about it. A
 * result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.DirectionElements.html |
 * DirectionElements} of the crate.
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * const [first] = CrystalClass.of('4/mmm').defaultSetting().symmetryDirections();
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
      throw new TypeError('DirectionElements: the elements are given by symmetryDirections()');
    }
    this.#direction = given(Uvw, parts.direction);
    this.#hasMirror = parts.hasMirror;
    this.#rotation = parts.rotation;
    this.#rotoinversion = parts.rotoinversion;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link DirectionElements.toJSON} writes, `{ direction, hasMirror,
   * rotation?, rotoinversion? }`, the direction as the JSON form of a `Uvw`, the rotations of
   * space only.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for
   * a rotation of a direction not of space or an order no rotation has; a {@link SymcrysError} of
   * the kind `Overflow` for an order beyond ±(2⁵³ − 1).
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
      const direction = Uvw.fromJSON(fields['direction']);
      if (direction.indices.every((u) => u === 0)) {
        throw new RangeError(`${operation}: the direction is the zero vector, which is no direction`);
      }
      const hasMirror = fields['hasMirror'];
      if (typeof hasMirror !== 'boolean') {
        throw new TypeError(`${operation}: hasMirror must be a boolean, not ${describe(hasMirror)}`);
      }
      // The orders the crate gives: of a rotation n = 2, 3, 4, 6, of a rotoinversion n = 3, 4, 6
      // (the rotoinversion 2̄ is the mirror).
      const order = (name: string, orders: readonly number[]): number | undefined => {
        const value = fields[name];
        if (value === undefined) return undefined;
        const n = jsonInteger(value, name, operation);
        if (direction.indices.length !== 3) {
          throw new RangeError(
            `${operation}: ${name} is given in space only, not of a direction of dimension ` +
              `${direction.indices.length}`,
          );
        }
        if (!orders.includes(n)) {
          throw new RangeError(`${operation}: ${name} is ${orders.join(', ')}, not ${n}`);
        }
        return n;
      };
      return given(DirectionElements, {
        direction: direction.indices,
        hasMirror,
        rotation: order('rotation', [2, 3, 4, 6]),
        rotoinversion: order('rotoinversion', [3, 4, 6]),
      } satisfies ElementsParts);
    });
  }

  /**
   * The direction, in printed order and with printed sign.
   *
   * @example
   * ```ts
   * import { PlanePointGroup } from 'symcrys';
   *
   * PlanePointGroup.of('3m').defaultSetting().symmetryDirections()[0]?.directions.map((e) => String(e.direction())); // => ['[10]', '[01]', '[-1-1]']
   * ```
   */
  direction(): Uvw {
    return this.#direction;
  }

  /**
   * Whether a mirror (in the plane a mirror line, on the line the reflection) is normal to it.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').defaultSetting().symmetryDirections()[0]?.directions[0]?.hasMirror(); // => true
   * ```
   */
  hasMirror(): boolean {
    return this.#hasMirror;
  }

  /**
   * The highest order n of a rotation about the direction (n = 2, 3, 4, 6); `undefined` where no
   * rotation has it as its axis. Of space only.
   *
   * @throws RangeError for a direction not of space.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').defaultSetting().symmetryDirections()[0]?.directions[0]?.rotation(); // => 3
   * ```
   */
  rotation(): number | undefined {
    this.#space('DirectionElements.rotation');
    return this.#rotation;
  }

  /**
   * The highest n of a rotoinversion n̄ about the direction (n = 3, 4, 6); `undefined` where
   * there is none. Of space only.
   *
   * @throws RangeError for a direction not of space.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('-3m').defaultSetting().symmetryDirections()[0]?.directions[0]?.rotoinversion(); // => 3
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
   * JSON.stringify(LinePointGroup.of('m').defaultSetting().symmetryDirections()[0]?.directions[0]); // => '{"direction":{"indices":[1]},"hasMirror":true}'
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
   * Whether the two are the same elements along the same direction, field by field.
   *
   * @throws TypeError where `other` is no `DirectionElements`.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * const [a, b] = CrystalClass.of('mmm').defaultSetting().symmetryDirections();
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
    if (n !== 3) {
      throw new RangeError(
        `${operation}: asked of a direction of space, not of one of dimension ${n}`,
      );
    }
  }
}

/** A property `name` of the value, or none where it is `undefined`. */
function optional<K extends string, V>(name: K, value: V | undefined): { [P in K]?: V } {
  return (value === undefined ? {} : { [name]: value }) as { [P in K]?: V };
}

/**
 * One position of the full Hermann–Mauguin symbol of a setting along its symmetry directions
 * (ITA 2016 Table 2.1.3.1, p. 151), with the entry of the symbol at it and the elements along
 * each of its directions. A result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.SymmetryPosition.html |
 * SymmetryPosition} of the crate.
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * const positions = CrystalClass.of('4/mmm').defaultSetting().symmetryDirections();
 * positions.map((p) => p.symbol); // => ['4/m', '2/m', '2/m']
 * ```
 */
export class SymmetryPosition {
  /**
   * The 1-based position among the sets of symmetry directions; in the plane the position after
   * the rotation point.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('m-3m').defaultSetting().symmetryDirections().map((p) => p.position); // => [1, 2, 3]
   * ```
   */
  readonly position: number;

  /**
   * The entry of the Hermann–Mauguin symbol at the position; `undefined` where the symbol leaves
   * the position out (positions 2 and 3 of the class 4).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4').defaultSetting().symmetryDirections().map((p) => p.symbol); // => ['4', undefined, undefined]
   * ```
   */
  readonly symbol: string | undefined;

  /**
   * The directions of the position, in printed order and with printed signs, each with its
   * elements.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('m-3m').defaultSetting().symmetryDirections()[1]?.directions.length; // => 4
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
      throw new TypeError('SymmetryPosition: the positions are given by symmetryDirections()');
    }
    this.position = position;
    this.symbol = symbol;
    this.directions = Object.freeze([...directions]);
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link SymmetryPosition.toJSON} writes, `{ position, symbol?,
   * directions }`, each direction as the JSON form of its `DirectionElements`.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for
   * a position below 1; a {@link SymcrysError} of the kind `Overflow` for one beyond 2⁵³ − 1; the
   * errors of {@link DirectionElements.fromJSON}.
   * @example
   * ```ts
   * import { CrystalClass, SymmetryPosition } from 'symcrys';
   *
   * const [p] = CrystalClass.of('6/mmm').defaultSetting().symmetryDirections();
   * SymmetryPosition.fromJSON(JSON.parse(JSON.stringify(p))).equals(p!); // => true
   * ```
   */
  static fromJSON(json: unknown): SymmetryPosition {
    const operation = 'SymmetryPosition.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(
        json,
        'SymmetryPosition',
        '{ position, symbol?, directions }',
        operation,
      );
      const { symbol, directions } = fields;
      const position = jsonInteger(fields['position'], 'position', operation, 1);
      if (symbol !== undefined && typeof symbol !== 'string') {
        throw new TypeError(`${operation}: symbol must be a string, not ${describe(symbol)}`);
      }
      if (!Array.isArray(directions)) {
        throw new TypeError(
          `${operation}: directions must be an array, not ${describe(directions)}`,
        );
      }
      const elements = entriesOf(directions).map((d) => DirectionElements.fromJSON(d));
      const dimensions = new Set(elements.map((e) => e.direction().indices.length));
      if (dimensions.size > 1) {
        throw new RangeError(`${operation}: the directions are of different dimensions`);
      }
      return given(SymmetryPosition, position, symbol, elements);
    });
  }

  /**
   * The JSON form, which {@link SymmetryPosition.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * JSON.stringify(LinePointGroup.of('1').defaultSetting().symmetryDirections()); // => '[{"position":1,"symbol":"1","directions":[{"direction":{"indices":[1]},"hasMirror":false}]}]'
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
   * Whether the two are the same position, field by field.
   *
   * @throws TypeError where `other` is no `SymmetryPosition`.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * const [a, b] = CrystalClass.of('mmm').defaultSetting().symmetryDirections();
   * a?.equals(b!); // => false
   * ```
   */
  equals(other: SymmetryPosition): boolean {
    const o = instance(other, SymmetryPosition, 'other', 'SymmetryPosition.equals');
    return (
      o.position === this.position &&
      o.symbol === this.symbol &&
      o.directions.length === this.directions.length &&
      o.directions.every((d, i) => d.equals(this.directions[i] as DirectionElements))
    );
  }
}

/** The positions of a result of the crate, a list of the positions of the symmetry directions. */
export function positionsOf(data: Float64Array): SymmetryPosition[] {
  return Flat.read(data, (r) =>
    r.list((t) => {
      const position = t.number();
      const symbol = t.option((u) => u.text());
      return given(SymmetryPosition, position, symbol, t.list(readElements));
    }),
  );
}

/**
 * The kind of an operation with a translation part, as ITA names the symmetry operations (ITA
 * 2016 Table 2.1.2.1, p. 145), by the name of its variant: the identity, a translation, a
 * rotation, a screw rotation, the inversion, a rotoinversion, a reflection or a glide reflection.
 * On a line the reflection through a point is a reflection; in the plane the inversion is the
 * rotation 2.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.AffineOperationKind.html |
 * AffineOperationKind} of the crate.
 * @example
 * ```ts
 * import { PlaneGroup } from 'symcrys';
 * import type { AffineOperationKind } from 'symcrys';
 *
 * // The glide reflection -x,y+1/2 of pg (ITA 2016, p. 179).
 * const kind: AffineOperationKind | undefined = PlaneGroup.of('pg').defaultSetting().operations()[1]?.describe().kind;
 * kind; // => 'GlideReflection'
 * ```
 */
export type AffineOperationKind =
  | 'Identity' | 'Translation' | 'Rotation' | 'ScrewRotation' | 'Inversion' | 'Rotoinversion'
  | 'Reflection' | 'GlideReflection';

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
export function affineDescriptionsOf(data: Float64Array): AffineOperationDescription[] {
  return Flat.read(data, (r) => r.list(readAffineDescription));
}

/** Whether two optional arrays of rationals are equal. */
function sameVector(a: readonly Rational[] | undefined, b: readonly Rational[] | undefined): boolean {
  return a === undefined || b === undefined
    ? a === b
    : a.length === b.length && a.every((x, i) => x.equals(b[i] as Rational));
}

/**
 * An operation (W, w) described as ITA describes it under "Symmetry operations" (ITA 2016
 * § 2.1.3.9, pp. 160–161): its kind, the description of its linear part, the translation of a
 * translation, the location of its symmetry element, its intrinsic translation and the inversion
 * point of a rotoinversion, exact and in the basis of its setting. A result that holds the data the
 * crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.AffineOperationDescription.html |
 * AffineOperationDescription} of the crate.
 * @example
 * ```ts
 * import { FriezeGroup } from 'symcrys';
 *
 * // p2mg: (3) m 1/4,y and (4) g x,0 (ITC Vol. E, p. 38).
 * const [, , m, g] = FriezeGroup.of('p2mg').defaultSetting().describeOperations();
 * [m?.kind, String(m?.location)]; // => ['Reflection', '1/4,y']
 * [g?.kind, String(g?.location), g?.intrinsicTranslation?.map(String)]; // => ['GlideReflection', 'x,0', ['1/2', '0']]
 * ```
 */
export class AffineOperationDescription {
  /**
   * The kind. An operation whose intrinsic translation is a non-zero lattice vector is a screw
   * rotation or a glide reflection, as it is geometrically.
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
   * The linear part W described as a point operation: the R of the Seitz symbol {R|w}; of an
   * operation of a setting along the symmetry directions of the setting of its point group.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p4mm').defaultSetting().describeOperations().map((d) => String(d.linear)); // => ['1', '2', '4+', '4-', 'm_10', 'm_01', 'm_1-1', 'm_11']
   * ```
   */
  readonly linear: OperationDescription;

  /**
   * For a translation, the translation vector w; `undefined` otherwise.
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
   * The location of the symmetry element, as ITA writes it after the symbol (`2 1/4,1/4`,
   * `b 1/4,y`, `m x+1/2,-x`); for a rotoinversion its axis; `undefined` for the identity and a
   * translation.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // p2gg: (2) 2 0,0, (3) b 1/4,y, (4) a x,1/4 (ITA 2016, p. 183).
   * PlaneGroup.of('p2gg').defaultSetting().describeOperations().map((d) => d.location?.toString()); // => [undefined, '0,0', '1/4,y', 'x,1/4']
   * ```
   */
  readonly location: Coordinates | undefined;

  /**
   * For a screw rotation or a glide reflection, the intrinsic translation, the screw part along
   * its axis or the glide vector along its line or plane; `undefined` otherwise.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('pg').defaultSetting().describeOperations()[1]?.intrinsicTranslation?.map(String); // => ['0', '1/2']
   * ```
   */
  readonly intrinsicTranslation: readonly Rational[] | undefined;

  /**
   * For a rotoinversion, the inversion point, the one point it fixes; `undefined` otherwise.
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
   * translation?, location?, intrinsicTranslation?, inversionPoint? }`: the linear part as the
   * JSON form of an `OperationDescription`, the location as that of `Coordinates`, the vectors as
   * those of `Rational`s.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for
   * parts that the crate never gives together (a translation of no translation, a location of the
   * identity or a translation, an intrinsic translation of no screw rotation or glide reflection,
   * an inversion point of no rotoinversion, parts of different dimensions); the errors of the
   * `fromJSON` of `OperationDescription`, `Coordinates` and `Rational`.
   * @example
   * ```ts
   * import { AffineOperationDescription, PlaneGroup } from 'symcrys';
   *
   * const [, , b] = PlaneGroup.of('p2gg').defaultSetting().describeOperations();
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
      const kind = fields['kind'];
      if (typeof kind !== 'string' || !members.AffineOperationKind.includes(kind as AffineOperationKind)) {
        throw new TypeError(
          `${operation}: kind must be a member of AffineOperationKind, one of ` +
            `${members.AffineOperationKind.join(', ')}, not ${describe(kind)}`,
        );
      }
      const k = kind as AffineOperationKind;
      const linear = OperationDescription.fromJSON(fields['linear']);
      const dimension = linear.toJSON().dimension;
      const vector = (name: string): readonly Rational[] | undefined => {
        const value = fields[name];
        if (value === undefined) return undefined;
        if (!Array.isArray(value)) {
          throw new TypeError(`${operation}: ${name} must be an array, not ${describe(value)}`);
        }
        if (value.length !== dimension) {
          throw new RangeError(`${operation}: ${name} is not of the dimension ${dimension} of the linear part`);
        }
        return Object.freeze(entriesOf(value).map((x) => Rational.fromJSON(x)));
      };
      const translation = vector('translation');
      const intrinsicTranslation = vector('intrinsicTranslation');
      const inversionPoint = vector('inversionPoint');
      const location = fields['location'] === undefined ? undefined : Coordinates.fromJSON(fields['location']);
      if (location !== undefined && location.linear.length !== dimension) {
        throw new RangeError(`${operation}: the location is not of the dimension ${dimension} of the linear part`);
      }
      const present: readonly [string, unknown, boolean][] = [
        ['translation', translation, k === 'Translation'],
        ['location', location, k !== 'Identity' && k !== 'Translation'],
        ['intrinsicTranslation', intrinsicTranslation, k === 'ScrewRotation' || k === 'GlideReflection'],
        ['inversionPoint', inversionPoint, k === 'Rotoinversion'],
      ];
      for (const [name, value, expected] of present) {
        if ((value !== undefined) !== expected) {
          throw new RangeError(
            `${operation}: ${name} is ${expected ? 'given' : 'not given'} for an operation of the kind ${k}`,
          );
        }
      }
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
   * The direction of the line of a reflection or glide reflection of the plane: the shortest
   * integer vector along it, its first non-zero component positive; `undefined` for the other
   * kinds.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // p4mm: the mirror lines (5) 0,y, (6) x,0, (7) x,x and (8) x,-x (ITA 2016, p. 186).
   * PlaneGroup.of('p4mm').defaultSetting().describeOperations().slice(4).map((d) => String(d.lineDirection())); // => ['[01]', '[10]', '[11]', '[1-1]']
   * ```
   */
  lineDirection(): Uvw | undefined {
    const description = Input.of('AffineOperationDescription.lineDirection', (w) => {
      w.text(this.kind, 'the kind');
      writeDescription(w, fieldsOf(this.linear));
      w.option(this.translation, (w, t) => w.rationals(t, 'the translation'));
      w.option(this.location, writeCoordinates);
      w.option(this.intrinsicTranslation, (w, t) => w.rationals(t, 'the intrinsic translation'));
      w.option(this.inversionPoint, (w, t) => w.rationals(t, 'the inversion point'));
    });
    const data = call(() =>
      native.affine_operation_description_line_direction(description, this.linear.toJSON().dimension),
    );
    const indices = Flat.read(data, (r) => r.option((t) => t.numbers()));
    return indices === undefined ? undefined : given(Uvw, indices);
  }

  /**
   * The JSON form: the kind, the linear part as the JSON form of an `OperationDescription`, the
   * location as that of `Coordinates`, the vectors as those of `Rational`s, which
   * {@link AffineOperationDescription.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * JSON.stringify(LineGroup.of('pm').defaultSetting().describeOperations()[1]); // => '{"kind":"Reflection","linear":{"kind":"Reflection","n":2,"axis":{"indices":[1]},"hasTimeReversal":false,"dimension":1},"location":{"linear":[[0]],"constant":[{"numerator":0,"denominator":1}]}}'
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
   * Whether the two are the same description, field by field; descriptions of different
   * dimensions never are.
   *
   * @throws TypeError where `other` is no `AffineOperationDescription`.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * const [a, b] = PlaneGroup.of('p2').defaultSetting().describeOperations();
   * a?.equals(PlaneGroup.of('p2').defaultSetting().describeOperations()[0]!); // => true
   * a?.equals(b!); // => false
   * ```
   */
  equals(other: AffineOperationDescription): boolean {
    const o = instance(other, AffineOperationDescription, 'other', 'AffineOperationDescription.equals');
    const sameLocation =
      this.location === undefined || o.location === undefined
        ? this.location === o.location
        : this.location.equals(o.location);
    return (
      o.kind === this.kind &&
      o.linear.equals(this.linear) &&
      sameVector(o.translation, this.translation) &&
      sameLocation &&
      sameVector(o.intrinsicTranslation, this.intrinsicTranslation) &&
      sameVector(o.inversionPoint, this.inversionPoint)
    );
  }
}

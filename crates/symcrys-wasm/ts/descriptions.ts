// The descriptions of operations and the symmetry directions of a setting (`crates/MAPPING.md`,
// "Descriptions of operations", "Symmetry elements and asymmetric units"): `OperationDescription`,
// a value of the fields of a Seitz symbol with its text form, which the crate makes, reads, writes
// and compares; `SymmetryPosition` and `DirectionElements`, results that hold the data the crate
// gave. A result that the crate makes only itself is compared field by field, each field as its
// own type compares (decision 22).

import * as native from '../pkg/symcrys_wasm.js';
import type { DescriptionParts, ElementsParts, PositionParts } from '../pkg/symcrys_wasm.js';
import { instance, jsonObject } from './arguments.js';
import { call, within } from './errors.js';
import { Uvw } from './indices.js';
import * as members from './members.js';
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
export type OperationKind = (typeof members.OperationKind)[number];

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
export type Sense = (typeof members.Sense)[number];

/** The descriptions of the parts the crate gave (`DescriptionParts[]`), taken as `unknown` so
 * that the declarations name no type of the native module. */
export function descriptionsOf(parts: unknown): OperationDescription[] {
  return (parts as readonly DescriptionParts[]).map((p) => given(OperationDescription, p));
}

/** The fields of a description, its axis by its indices, as the native module reads them. */
function fieldsOf(d: OperationDescription): object {
  return {
    kind: d.kind,
    n: d.n,
    axis: d.axis?.indices,
    sense: d.sense,
    hasTimeReversal: d.hasTimeReversal,
  };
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
    return given(OperationDescription, call(() => native.operation_description_parse(text, dimension)));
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
      return given(
        OperationDescription,
        call(() =>
          native.operation_description_from_json({ ...fields, axis }, fields['dimension']),
        ),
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
    return call(() => native.operation_description_to_string(fieldsOf(this), this.#dimension));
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
    const o = instance(other, OperationDescription, 'other', 'OperationDescription.equals');
    return call(() =>
      native.operation_description_equals(
        fieldsOf(this),
        this.#dimension,
        fieldsOf(o),
        o.#dimension,
      ),
    );
  }
}

/** The elements along a direction of the parts the crate gave. */
function elementsOf(parts: ElementsParts): DirectionElements {
  return given(DirectionElements, parts);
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
   * a rotation of a direction not of space.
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
        if (!Number.isSafeInteger(value)) {
          throw new TypeError(`${operation}: ${name} must be an integer, not ${describe(value)}`);
        }
        if (direction.indices.length !== 3) {
          throw new RangeError(
            `${operation}: ${name} is given in space only, not of a direction of dimension ` +
              `${direction.indices.length}`,
          );
        }
        if (!orders.includes(value as number)) {
          throw new RangeError(`${operation}: ${name} is ${orders.join(', ')}, not ${value}`);
        }
        return value as number;
      };
      return elementsOf({
        direction: [...direction.indices],
        hasMirror,
        ...optional('rotation', order('rotation', [2, 3, 4, 6])),
        ...optional('rotoinversion', order('rotoinversion', [3, 4, 6])),
      });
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
   * @throws TypeError where `json` is no object of the fields of their types; the errors of
   * {@link DirectionElements.fromJSON}.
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
      const { position, symbol, directions } = fields;
      if (!Number.isSafeInteger(position) || (position as number) < 1) {
        throw new TypeError(
          `${operation}: position must be an integer from 1, not ${describe(position)}`,
        );
      }
      if (symbol !== undefined && typeof symbol !== 'string') {
        throw new TypeError(`${operation}: symbol must be a string, not ${describe(symbol)}`);
      }
      if (!Array.isArray(directions)) {
        throw new TypeError(
          `${operation}: directions must be an array, not ${describe(directions)}`,
        );
      }
      const elements = directions.map((d: unknown) => DirectionElements.fromJSON(d));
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

/** The positions of the parts the crate gave. */
export function positionsOf(parts: unknown): SymmetryPosition[] {
  return (parts as readonly PositionParts[]).map((p) =>
    given(SymmetryPosition, p.position, p.symbol, p.directions.map(elementsOf)),
  );
}

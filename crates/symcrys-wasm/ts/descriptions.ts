// The descriptions of operations and the symmetry directions of a setting (`crates/MAPPING.md`,
// "Descriptions of operations", "Symmetry elements and asymmetric units"): `OperationDescription`,
// a value of the fields of a Seitz symbol with its text form, which the crate makes, reads, writes
// and compares; `AffineOperationDescription`, `SymbolPosition` and `DirectionElements`, results
// that hold the data the crate gave. A result that the crate makes only itself is compared field by field, each field as its
// own type compares (decision 22).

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

/** The functions of {@link OperationKind}, each the crate's. */
export const OperationKind: {
  /**
   * The five kinds of a point operation, in the order of the variants.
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
   * The text form, `identity`, `inversion`, `rotation`, `rotoinversion` or `reflection`, the name
   * that ITA 2016 § 1.2.1 (pp. 12–13) gives the type of isometry, in lower case, which {@link
   * OperationKind.parse} reads.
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
   * The member whose text form {@link OperationKind.format} writes, read in any case and with any
   * spaces between and around its words, and the other terms that ITA 2016 § 1.2.1 (pp. 12–13)
   * prints for the type: `identity operation` and `reflection through a plane`.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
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

/** The functions of {@link Sense}, each the crate's. */
export const Sense: {
  /**
   * The two senses, `+` and `-`.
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
   * The text form, `positive` or `negative`, as ITA 2016 § 1.2.1 (p. 12) names the senses of
   * rotation, which {@link Sense.parse} reads.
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
   * The sense whose text form {@link Sense.format} writes, read in any case, spaces around it
   * allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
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
   * The axis of a rotation or rotoinversion, the normal of a reflection: the symmetry direction
   * along it (ITA 2016 Table 2.1.3.1, p. 151), reversed where none of its components is
   * positive; `undefined` for the identity, the inversion and a rotation of the plane.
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
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for a
   * dimension other than 1, 2 or 3, an n beyond 0 to 255, an axis of another dimension, or fields
   * of no point operation of the dimension, which the crate does not read back from the Seitz
   * symbol it writes of them (a reflection without an axis, an identity with one, the zero
   * direction, another n than that of the kind); a {@link SymcrysError} of the kind `Overflow` for
   * an integer beyond ±(2⁵³ − 1); the errors of {@link Uvw.fromJSON}.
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
      ...optional('axis', this.axis),
      ...optional('sense', this.sense),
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
   * Reads the JSON form that {@link DirectionElements.toJSON} writes, `{ direction, hasMirror,
   * rotation?, rotoinversion? }`, the direction as the JSON form of a `Uvw`, the rotations of
   * space only.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for
   * the zero direction, a rotation of a direction not of space or an order beyond 0 to 255; a
   * {@link SymcrysError} of the kind `Overflow` for an order beyond ±(2⁵³ − 1); the errors of
   * {@link Uvw.fromJSON}.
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
   * The direction, in printed order and with printed sign.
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
   * Whether a mirror (in the plane a mirror line, on the line the reflection) is normal to it.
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
   * The highest order n of a rotation about the direction (n = 2, 3, 4, 6); `undefined` where no
   * rotation has it as its axis. Of space only.
   *
   * @throws RangeError for a direction not of space.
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
   * The highest n of a rotoinversion n̄ about the direction (n = 3, 4, 6); `undefined` where
   * there is none. Of space only.
   *
   * @throws RangeError for a direction not of space.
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
   * Whether the two are the same elements along the same direction, field by field.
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
 * One position of the full Hermann–Mauguin symbol of a setting along its symmetry directions
 * (ITA 2016 Table 2.1.3.1, p. 151), with the entry of the symbol at it and the elements along
 * each of its directions. A result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.SymbolPosition.html |
 * SymbolPosition} of the crate.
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
   * The 1-based position among the sets of symmetry directions; in the plane the position after
   * the rotation point.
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
   * The entry of the Hermann–Mauguin symbol at the position; `undefined` where the symbol leaves
   * the position out (positions 2 and 3 of the class 4).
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
   * The directions of the position, in printed order and with printed signs, each with its
   * elements.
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
   * Reads the JSON form that {@link SymbolPosition.toJSON} writes, `{ position, symbol?,
   * directions }`, each direction as the JSON form of its `DirectionElements`.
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
   * Whether the two are the same position, field by field.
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
 * const kind: AffineOperationKind | undefined = PlaneGroup.of('pg').standardSetting().operations()[1]?.describe().kind;
 * kind; // => 'GlideReflection'
 * ```
 */
export type AffineOperationKind =
  | 'Identity' | 'Translation' | 'Rotation' | 'ScrewRotation' | 'Inversion' | 'Rotoinversion'
  | 'Reflection' | 'GlideReflection';

/** The functions of {@link AffineOperationKind}, each the crate's. */
export const AffineOperationKind: {
  /**
   * The eight kinds of an operation with a translation part, in the order of the
   * variants.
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
   * The text form, the name that ITA 2016 § 1.2.1 (pp. 12–13) gives the type of isometry, in lower
   * case and with its words separated by a space (`screw rotation`, `glide reflection`), which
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
   * The member whose text form {@link AffineOperationKind.format} writes, read in any case and with
   * any spaces between and around its words, and the other terms that ITA 2016 § 1.2.1 (pp. 12–13)
   * prints for the type: `identity operation` and `reflection through a plane`.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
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

// `crates/MAPPING.md`, decision 22.
/** The kind of the linear part of an operation of each kind, which has the kind of the operation
 * without its translation part. */
const LINEAR_KINDS: { readonly [K in AffineOperationKind]: OperationKind } = {
  Identity: 'Identity',
  Translation: 'Identity',
  Rotation: 'Rotation',
  ScrewRotation: 'Rotation',
  Inversion: 'Inversion',
  Rotoinversion: 'Rotoinversion',
  Reflection: 'Reflection',
  GlideReflection: 'Reflection',
};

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
 * const [, , m, g] = FriezeGroup.of('p2mg').standardSetting().describeOperations();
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
   * PlaneGroup.of('p4mm').standardSetting().describeOperations().map((d) => String(d.linear)); // => ['1', '2', '4+', '4-', 'm_10', 'm_01', 'm_1-1', 'm_11']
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
   * PlaneGroup.of('p2gg').standardSetting().describeOperations().map((d) => d.location?.toString()); // => [undefined, '0,0', '1/4,y', 'x,1/4']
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
   * PlaneGroup.of('pg').standardSetting().describeOperations()[1]?.intrinsicTranslation?.map(String); // => ['0', '1/2']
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
   * parts that the crate never gives together: a linear part of another kind than the operation (a
   * rotation of a glide reflection), a translation of no translation, a location of the identity or
   * a translation, an intrinsic translation of no screw rotation or glide reflection, an inversion
   * point of no rotoinversion, the absence of one of them that the kind has, parts of different
   * dimensions; the errors of the `fromJSON` of `OperationDescription`, `Coordinates` and
   * `Rational`.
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
      const of = LINEAR_KINDS[k];
      if (linear.kind !== of) {
        throw new RangeError(
          `${operation}: linear is of the kind ${linear.kind}, and that of an operation of the kind ${k} is of the kind ${of}`,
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
   * The direction of the line of a reflection or glide reflection of the plane: the shortest
   * integer vector along it, its first non-zero component positive; `undefined` for the other
   * kinds.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // p4mm: the mirror lines (5) 0,y, (6) x,0, (7) x,x and (8) x,-x (ITA 2016, p. 186).
   * PlaneGroup.of('p4mm').standardSetting().describeOperations().slice(4).map((d) => String(d.lineDirection())); // => ['[01]', '[10]', '[11]', '[1-1]']
   * ```
   */
  lineDirection(): Uvw | undefined {
    const description = Input.of('AffineOperationDescription.lineDirection', (w) => {
      w.text(this.kind, 'kind');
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
   * Whether the two are the same description, field by field; descriptions of different
   * dimensions never are.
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

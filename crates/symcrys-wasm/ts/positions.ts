// The Wyckoff positions of a setting and the distances of a point to them (`crates/MAPPING.md`,
// "Site symmetry, orbits and Wyckoff positions"): `WyckoffPosition`, `MagneticWyckoffPosition`
// and `WyckoffDistance`,
// results that hold the data the crate gave, compared field by field, each field as its own type
// compares (decision 22).

import { entriesOf, instance, jsonInteger, jsonIntegers, jsonLetter, jsonObject, numbers } from './arguments.js';
import { sameNumbers } from './sites.js';
import { Coordinates, readCoordinates } from './coordinates.js';
import { within } from './errors.js';
import { Flat } from './flat.js';
import { Rational } from './rational.js';
import { GIVEN, describe, given } from './values.js';

/** The Wyckoff position that the crate wrote next: its letter, multiplicity, oriented symbol,
 * coordinates and the operations of the site symmetry of its first coordinates. */
function readPosition(r: Flat): WyckoffPosition {
  const letter = r.text();
  const multiplicity = r.number();
  const siteSymmetrySymbol = r.text();
  const coordinates = r.frozenList(readCoordinates);
  return given(WyckoffPosition, letter, multiplicity, siteSymmetrySymbol, coordinates, r.numbers());
}

/** The Wyckoff position of a result of the crate. */
export function wyckoffPositionOf(data: Float64Array): WyckoffPosition {
  return Flat.read(data, readPosition);
}

/** The Wyckoff positions of a result of the crate, a list of positions. */
export function wyckoffPositionsOf(data: Float64Array): WyckoffPosition[] {
  return Flat.read(data, (r) => r.list(readPosition));
}

/** The array `name` of `operation` of indices, ascending and distinct: a `RangeError` for one
 * not ascending. */
function ascending(value: unknown, name: string, operation: string): readonly number[] {
  const indices = jsonIntegers(value, name, operation, 0);
  if (indices.some((i, k) => k > 0 && i <= (indices[k - 1] as number))) {
    throw new RangeError(`${operation}: ${name} are ascending, each once`);
  }
  return indices;
}

/**
 * A Wyckoff position of a setting: its letter, its multiplicity, its oriented site-symmetry
 * symbol, its coordinates as ITA writes them (of a group with translations those of the
 * (0,…,0)+ set) and the operations that fix its first coordinates (ITA 2016 § 2.1.3.11,
 * pp. 162–163). A result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.WyckoffPosition.html |
 * WyckoffPosition} of the crate.
 * @example
 * ```ts
 * import { PlaneGroup } from 'symcrys';
 *
 * // The position c of p4gm (ITA 2016, p. 187).
 * const c = PlaneGroup.of('p4gm').defaultSetting().wyckoffPositions()[1];
 * [c?.letter(), c?.multiplicity(), c?.siteSymmetrySymbol()]; // => ['c', 4, '..m']
 * c?.coordinates().map(String); // => ['x,x+1/2', '-x,-x+1/2', '-x+1/2,x', 'x+1/2,-x']
 * ```
 */
export class WyckoffPosition {
  readonly #letter: string;
  readonly #multiplicity: number;
  readonly #siteSymmetrySymbol: string;
  readonly #coordinates: readonly Coordinates[];
  readonly #siteSymmetryOperations: readonly number[];

  private constructor(
    token: typeof GIVEN,
    letter: string,
    multiplicity: number,
    siteSymmetrySymbol: string,
    coordinates: readonly Coordinates[],
    siteSymmetryOperations: readonly number[],
  ) {
    if (token !== GIVEN) {
      throw new TypeError(
        'WyckoffPosition: the Wyckoff positions are given by wyckoffPositions() and ' +
          'wyckoffPosition(x) of a setting',
      );
    }
    this.#letter = letter;
    this.#multiplicity = multiplicity;
    this.#siteSymmetrySymbol = siteSymmetrySymbol;
    this.#coordinates = coordinates;
    this.#siteSymmetryOperations = siteSymmetryOperations;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link WyckoffPosition.toJSON} writes, `{ letter, multiplicity,
   * siteSymmetrySymbol, coordinates, siteSymmetryOperations }`, the coordinates as the JSON forms
   * of `Coordinates`.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for
   * a letter of more than one character, a multiplicity below 1, a negative index, and parts that
   * the crate never gives together (no coordinates, coordinates of different dimensions, no
   * operations, operations not ascending); a {@link SymcrysError} of the kind `Overflow` for an
   * integer beyond ±(2⁵³ − 1); the errors of {@link Coordinates.fromJSON}.
   * @example
   * ```ts
   * import { FriezeGroup, WyckoffPosition } from 'symcrys';
   *
   * const b = FriezeGroup.of('p2mg').defaultSetting().wyckoffPositions()[1];
   * WyckoffPosition.fromJSON(JSON.parse(JSON.stringify(b))).equals(b!); // => true
   * ```
   */
  static fromJSON(json: unknown): WyckoffPosition {
    const operation = 'WyckoffPosition.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(
        json,
        'WyckoffPosition',
        '{ letter, multiplicity, siteSymmetrySymbol, coordinates, siteSymmetryOperations }',
        operation,
      );
      const { siteSymmetrySymbol, coordinates } = fields;
      const letter = jsonLetter(fields['letter'], 'letter', operation);
      const multiplicity = jsonInteger(fields['multiplicity'], 'multiplicity', operation, 1);
      if (typeof siteSymmetrySymbol !== 'string') {
        throw new TypeError(`${operation}: siteSymmetrySymbol must be a string, not ${describe(siteSymmetrySymbol)}`);
      }
      if (!Array.isArray(coordinates)) {
        throw new TypeError(`${operation}: coordinates must be an array, not ${describe(coordinates)}`);
      }
      const read = Object.freeze(entriesOf(coordinates).map((c) => Coordinates.fromJSON(c)));
      const dimension = read[0]?.linear.length;
      if (dimension === undefined || read.some((c) => c.linear.length !== dimension)) {
        throw new RangeError(`${operation}: the coordinates are at least one, all of one dimension`);
      }
      const operations = ascending(fields['siteSymmetryOperations'], 'siteSymmetryOperations', operation);
      if (operations.length === 0) {
        throw new RangeError(`${operation}: the site symmetry holds at least one operation`);
      }
      return given(WyckoffPosition, letter, multiplicity, siteSymmetrySymbol, read, operations);
    });
  }

  /**
   * ITA's Wyckoff letter: `a`, `b`, … from the most special position; `o` for the origin of a
   * point group where it is a position of its own.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').defaultSetting().wyckoffPositions().map((p) => p.letter()); // => ['c', 'b', 'a']
   * ```
   */
  letter(): string {
    return this.#letter;
  }

  /**
   * The number of equivalent points: of a point group the points of the orbit; of a group with
   * translations those in the conventional cell, the centring included, for a frieze group per
   * period a.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // The general position of c2mm, with the centring (1/2,1/2)+ (ITA 2016, p. 184).
   * PlaneGroup.of('c2mm').defaultSetting().wyckoffPositions()[0]?.multiplicity(); // => 8
   * ```
   */
  multiplicity(): number {
    return this.#multiplicity;
  }

  /**
   * The oriented site-symmetry symbol (ITA 2016 § 2.1.3.12, p. 163): `1` for the general
   * position.
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * // p2mm (ITC Vol. E, p. 37).
   * FriezeGroup.of('p2mm').defaultSetting().wyckoffPositions().map((p) => p.siteSymmetrySymbol()); // => ['1', '.m.', '.m.', '..m', '2mm', '2mm']
   * ```
   */
  siteSymmetrySymbol(): string {
    return this.#siteSymmetrySymbol;
  }

  /**
   * The coordinates as ITA writes them, the first the representative.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p2').defaultSetting().wyckoffPositions()[0]?.coordinates().map(String); // => ['x,y', '-x,-y']
   * ```
   */
  coordinates(): readonly Coordinates[] {
    return this.#coordinates;
  }

  /**
   * The 0-based indices of the operations of the setting that fix the first coordinates for every
   * value of their parameters, modulo the lattice, ascending: the site symmetry of the position.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // 1/2,1/2 of p2 is fixed by 1 and by 2 with the translation (1, 1).
   * PlaneGroup.of('p2').defaultSetting().wyckoffPositions()[1]?.siteSymmetryOperations(); // => [0, 1]
   * ```
   */
  siteSymmetryOperations(): readonly number[] {
    return this.#siteSymmetryOperations;
  }

  /**
   * The JSON form: the fields, the coordinates as the JSON forms of `Coordinates`, which
   * {@link WyckoffPosition.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * JSON.stringify(LineGroup.of('pm').defaultSetting().wyckoffPositions()[2]); // => '{"letter":"a","multiplicity":1,"siteSymmetrySymbol":"m","coordinates":[{"linear":[[0]],"constant":[{"numerator":0,"denominator":1}]}],"siteSymmetryOperations":[0,1]}'
   * ```
   */
  toJSON(): {
    letter: string;
    multiplicity: number;
    siteSymmetrySymbol: string;
    coordinates: readonly Coordinates[];
    siteSymmetryOperations: readonly number[];
  } {
    return {
      letter: this.#letter,
      multiplicity: this.#multiplicity,
      siteSymmetrySymbol: this.#siteSymmetrySymbol,
      coordinates: this.#coordinates,
      siteSymmetryOperations: this.#siteSymmetryOperations,
    };
  }

  /**
   * Whether the two are the same position, field by field.
   *
   * @throws TypeError where `other` is no `WyckoffPosition`.
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * const [d, c] = PlaneGroup.of('p2mm').defaultSetting().wyckoffPositions().slice(-2);
   * c?.equals(c); // => true
   * c?.equals(d!); // => false
   * ```
   */
  equals(other: WyckoffPosition): boolean {
    const o = instance(other, WyckoffPosition, 'other', 'WyckoffPosition.equals');
    return (
      o.#letter === this.#letter &&
      o.#multiplicity === this.#multiplicity &&
      o.#siteSymmetrySymbol === this.#siteSymmetrySymbol &&
      o.#coordinates.length === this.#coordinates.length &&
      o.#coordinates.every((c, i) => c.equals(this.#coordinates[i] as Coordinates)) &&
      o.#siteSymmetryOperations.length === this.#siteSymmetryOperations.length &&
      o.#siteSymmetryOperations.every((k, i) => k === this.#siteSymmetryOperations[i])
    );
  }
}

/** The Wyckoff position of a magnetic point group that the crate wrote next: the fields of a
 * Wyckoff position, then the moment at each coordinate. */
function readMagneticPosition(r: Flat): MagneticWyckoffPosition {
  const letter = r.text();
  const multiplicity = r.number();
  const siteSymmetrySymbol = r.text();
  const coordinates = r.frozenList(readCoordinates);
  const operations = r.numbers();
  return given(
    MagneticWyckoffPosition,
    letter,
    multiplicity,
    siteSymmetrySymbol,
    coordinates,
    operations,
    r.frozenList((t) => t.rows()),
  );
}

/** The Wyckoff position of a magnetic point group of a result of the crate. */
export function magneticWyckoffPositionOf(data: Float64Array): MagneticWyckoffPosition {
  return Flat.read(data, readMagneticPosition);
}

/** The Wyckoff positions of a magnetic point group of a result of the crate. */
export function magneticWyckoffPositionsOf(data: Float64Array): MagneticWyckoffPosition[] {
  return Flat.read(data, (r) => r.list(readMagneticPosition));
}

/**
 * A Wyckoff position of a setting of a magnetic point group: that of its family group F, with the
 * oriented site-symmetry symbol and the operations of the site symmetry of the magnetic group,
 * and at each coordinate the magnetic moment allowed there, its components along the basis
 * vectors (ITA 2016 § 3.6.3.9, p. 862). A result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.MagneticWyckoffPosition.html |
 * MagneticWyckoffPosition} of the crate.
 * @example
 * ```ts
 * import { MagneticPointGroup, Setting } from 'symcrys';
 *
 * // 6'm'm: the mirror m through x,0,z keeps a moment normal to it, [u,2u,0] along the hexagonal
 * // axes (Litvin 2007, P6'm'm, No. 183.3.1417).
 * const d = Setting.parse(MagneticPointGroup, "6'm'm").wyckoffPositions().find((p) => String(p.coordinates()[0]) === 'x,0,z');
 * [d?.siteSymmetrySymbol(), d?.moments()[0]]; // => ['..m', [[1, 0, 0], [2, 0, 0], [0, 0, 0]]]
 * ```
 */
export class MagneticWyckoffPosition {
  readonly #letter: string;
  readonly #multiplicity: number;
  readonly #siteSymmetrySymbol: string;
  readonly #coordinates: readonly Coordinates[];
  readonly #siteSymmetryOperations: readonly number[];
  readonly #moments: readonly (readonly (readonly number[])[])[];

  private constructor(
    token: typeof GIVEN,
    letter: string,
    multiplicity: number,
    siteSymmetrySymbol: string,
    coordinates: readonly Coordinates[],
    siteSymmetryOperations: readonly number[],
    moments: readonly (readonly (readonly number[])[])[],
  ) {
    if (token !== GIVEN) {
      throw new TypeError(
        'MagneticWyckoffPosition: the Wyckoff positions are given by wyckoffPositions() and ' +
          'wyckoffPosition(x) of a setting of a magnetic point group',
      );
    }
    this.#letter = letter;
    this.#multiplicity = multiplicity;
    this.#siteSymmetrySymbol = siteSymmetrySymbol;
    this.#coordinates = coordinates;
    this.#siteSymmetryOperations = siteSymmetryOperations;
    this.#moments = moments;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link MagneticWyckoffPosition.toJSON} writes, `{ letter,
   * multiplicity, siteSymmetrySymbol, coordinates, siteSymmetryOperations, moments }`, the
   * coordinates as the JSON forms of `Coordinates`, the moments as integer matrices.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for
   * a letter of more than one character, a multiplicity below 1, a negative index, and parts that
   * the crate never gives together (no coordinates, coordinates of different dimensions, no
   * operations, operations not ascending, another number of moments than of coordinates, a moment
   * that is no square matrix of the dimension of the coordinates); a {@link SymcrysError} of the
   * kind `Overflow` for an integer beyond ±(2⁵³ − 1); the errors of {@link Coordinates.fromJSON}.
   * @example
   * ```ts
   * import { MagneticPointGroup, MagneticWyckoffPosition } from 'symcrys';
   *
   * const a = MagneticPointGroup.of("4/mm'm'").defaultSetting().wyckoffPositions().at(-1);
   * MagneticWyckoffPosition.fromJSON(JSON.parse(JSON.stringify(a))).equals(a!); // => true
   * ```
   */
  static fromJSON(json: unknown): MagneticWyckoffPosition {
    const operation = 'MagneticWyckoffPosition.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(
        json,
        'MagneticWyckoffPosition',
        '{ letter, multiplicity, siteSymmetrySymbol, coordinates, siteSymmetryOperations, moments }',
        operation,
      );
      const { siteSymmetrySymbol, coordinates, moments } = fields;
      const letter = jsonLetter(fields['letter'], 'letter', operation);
      const multiplicity = jsonInteger(fields['multiplicity'], 'multiplicity', operation, 1);
      if (typeof siteSymmetrySymbol !== 'string') {
        throw new TypeError(`${operation}: siteSymmetrySymbol must be a string, not ${describe(siteSymmetrySymbol)}`);
      }
      if (!Array.isArray(coordinates)) {
        throw new TypeError(`${operation}: coordinates must be an array, not ${describe(coordinates)}`);
      }
      const read = Object.freeze(entriesOf(coordinates).map((c) => Coordinates.fromJSON(c)));
      const dimension = read[0]?.linear.length;
      if (dimension === undefined || read.some((c) => c.linear.length !== dimension)) {
        throw new RangeError(`${operation}: the coordinates are at least one, all of one dimension`);
      }
      const operations = ascending(fields['siteSymmetryOperations'], 'siteSymmetryOperations', operation);
      if (operations.length === 0) {
        throw new RangeError(`${operation}: the site symmetry holds at least one operation`);
      }
      if (!Array.isArray(moments) || !entriesOf(moments).every((m) => Array.isArray(m))) {
        throw new TypeError(`${operation}: moments must be an array of integer matrices, not ${describe(moments)}`);
      }
      const matrices = Object.freeze(
        entriesOf(moments).map((m, k) =>
          Object.freeze(
            entriesOf(m as readonly unknown[]).map((row, i) => jsonIntegers(row, `row ${i} of moment ${k}`, operation)),
          ),
        ),
      );
      if (
        matrices.length !== read.length ||
        matrices.some((m) => m.length !== dimension || m.some((row) => row.length !== dimension))
      ) {
        throw new RangeError(
          `${operation}: there is one moment per coordinate, a square matrix of the dimension ${dimension} of the coordinates`,
        );
      }
      return given(MagneticWyckoffPosition, letter, multiplicity, siteSymmetrySymbol, read, operations, matrices);
    });
  }

  /**
   * The Wyckoff letter, that of the position of the family group F.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("4/mm'm'").defaultSetting().wyckoffPositions().map((p) => p.letter()); // => ['g', 'f', 'e', 'd', 'c', 'b', 'a', 'o']
   * ```
   */
  letter(): string {
    return this.#letter;
  }

  /**
   * The number of equivalent points, that of the position of F.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("4/mm'm'").defaultSetting().wyckoffPositions()[0]?.multiplicity(); // => 16
   * ```
   */
  multiplicity(): number {
    return this.#multiplicity;
  }

  /**
   * The oriented site-symmetry symbol: that of the position of F with a prime on each entry whose
   * operation carries time reversal; a grey site group written as the symbol of F with `1'`
   * appended.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup, Setting } from 'symcrys';
   *
   * // 6'm'm: the axis 0,0,z is fixed by the whole group (Litvin 2007, P6'm'm, No. 183.3.1417).
   * Setting.parse(MagneticPointGroup, "6'm'm").wyckoffPositions().find((p) => String(p.coordinates()[0]) === '0,0,z')?.siteSymmetrySymbol(); // => "6'm'm"
   * ```
   */
  siteSymmetrySymbol(): string {
    return this.#siteSymmetrySymbol;
  }

  /**
   * The coordinates, those of the position of F, the first the representative.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("2'").defaultSetting().wyckoffPositions()[1]?.coordinates().map(String); // => ['0,y,0']
   * ```
   */
  coordinates(): readonly Coordinates[] {
    return this.#coordinates;
  }

  /**
   * The 0-based indices of the operations of the setting that fix the first coordinates for every
   * value of their parameters, with or without time reversal, ascending.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // The axis of 2' is fixed by the identity and by 2'.
   * MagneticPointGroup.of("2'").defaultSetting().wyckoffPositions()[1]?.siteSymmetryOperations(); // => [0, 1]
   * ```
   */
  siteSymmetryOperations(): readonly number[] {
    return this.#siteSymmetryOperations;
  }

  /**
   * The magnetic moments at the coordinates, one per coordinate in their order: the integer
   * matrix M of the moment M·(u, v, w), its rows the components along the basis vectors of the
   * setting, its columns the coefficients of the parameters u, v, w (`[u,2u,0]`); the zero matrix
   * where the moment vanishes.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // 4/mm'm': the fourfold axis keeps a moment along it, 0,0,w.
   * MagneticPointGroup.of("4/mm'm'").defaultSetting().wyckoffPosition([0, 0, 1]).moments()[0]; // => [[0, 0, 0], [0, 0, 0], [0, 0, 1]]
   * ```
   */
  moments(): readonly (readonly (readonly number[])[])[] {
    return this.#moments;
  }

  /**
   * The JSON form: the fields, the coordinates as the JSON forms of `Coordinates`, which
   * {@link MagneticWyckoffPosition.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * JSON.parse(JSON.stringify(MagneticPointGroup.of("2'").defaultSetting().wyckoffPositions()[1])).moments; // => [[[1, 0, 0], [0, 0, 0], [0, 0, 1]]]
   * ```
   */
  toJSON(): {
    letter: string;
    multiplicity: number;
    siteSymmetrySymbol: string;
    coordinates: readonly Coordinates[];
    siteSymmetryOperations: readonly number[];
    moments: readonly (readonly (readonly number[])[])[];
  } {
    return {
      letter: this.#letter,
      multiplicity: this.#multiplicity,
      siteSymmetrySymbol: this.#siteSymmetrySymbol,
      coordinates: this.#coordinates,
      siteSymmetryOperations: this.#siteSymmetryOperations,
      moments: this.#moments,
    };
  }

  /**
   * Whether the two are the same position, field by field.
   *
   * @throws TypeError where `other` is no `MagneticWyckoffPosition`.
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * const [b, a] = MagneticPointGroup.of("2'").defaultSetting().wyckoffPositions().slice(-2);
   * b?.equals(b); // => true
   * b?.equals(a!); // => false
   * ```
   */
  equals(other: MagneticWyckoffPosition): boolean {
    const o = instance(other, MagneticWyckoffPosition, 'other', 'MagneticWyckoffPosition.equals');
    return (
      o.#letter === this.#letter &&
      o.#multiplicity === this.#multiplicity &&
      o.#siteSymmetrySymbol === this.#siteSymmetrySymbol &&
      o.#coordinates.length === this.#coordinates.length &&
      o.#coordinates.every((c, i) => c.equals(this.#coordinates[i] as Coordinates)) &&
      sameNumbers(o.#siteSymmetryOperations, this.#siteSymmetryOperations) &&
      sameNumbers(o.#moments, this.#moments)
    );
  }
}

/** The distances of a result of the crate, a list of distances, of a point exact or in floating
 * point. */
export function distancesOf(
  exact: boolean,
  data: Float64Array,
): WyckoffDistance<readonly Rational[] | readonly number[]>[] {
  return Flat.read(data, (r) =>
    r.list((t) => {
      const position = readPosition(t);
      const point = exact ? t.rationals() : t.numbers();
      const distance = exact ? t.rational() : t.number();
      return given(WyckoffDistance, position, point, distance) as WyckoffDistance<
        readonly Rational[] | readonly number[]
      >;
    }),
  );
}

/**
 * The distance of a point to one Wyckoff position of a setting, with the point of the position
 * nearest to it, measured per coordinate modulo the lattice or, with a basis, in its metric. `P`
 * is the kind of point, `readonly Rational[]` or `readonly number[]`; the distance is a
 * `Rational` for an exact point and a number for one in floating point. A result that holds the
 * data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.WyckoffDistance.html |
 * WyckoffDistance} of the crate.
 * @example
 * ```ts
 * import { PlaneGroup, Rational } from 'symcrys';
 *
 * // pm: the point 1/10,1/3 lies 1/10 from the mirror line 0,y, the position a.
 * const distances = PlaneGroup.of('pm').defaultSetting().wyckoffDistances([new Rational(1, 10), new Rational(1, 3)]);
 * const a = distances[2];
 * [a?.position.letter(), String(a?.distance)]; // => ['a', '1/10']
 * a?.point.map(String); // => ['0', '1/3']
 * ```
 */
export class WyckoffDistance<P> {
  /**
   * The position, as {@link Setting.wyckoffPositions} gives it.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').defaultSetting().wyckoffDistances([0.3]).map((d) => d.position.letter()); // => ['c', 'b', 'a']
   * ```
   */
  readonly position: WyckoffPosition;

  /**
   * The point of the position nearest to the given one, modulo the lattice: its periodic
   * coordinates in [0, 1), the others as they are (all of them for a point group).
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').defaultSetting().wyckoffDistances([0.375])[1]?.point; // => [0.5]
   * ```
   */
  readonly point: P;

  /**
   * The distance of the given point to the position: a `Rational` for an exact point, a number
   * for one in floating point.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').defaultSetting().wyckoffDistances([0.375]).map((d) => d.distance); // => [0, 0.125, 0.375]
   * ```
   */
  readonly distance: P extends readonly number[] ? number : Rational;

  private constructor(
    token: typeof GIVEN,
    position: WyckoffPosition,
    point: P,
    distance: P extends readonly number[] ? number : Rational,
  ) {
    if (token !== GIVEN) {
      throw new TypeError(
        'WyckoffDistance: the distances are given by wyckoffDistances(point) of a setting',
      );
    }
    this.position = position;
    this.point = point;
    this.distance = distance;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link WyckoffDistance.toJSON} writes, `{ position, point, distance
   * }`: the position as the JSON form of a `WyckoffPosition`; the point and the distance exact as
   * JSON forms of `Rational`s, or in floating point as numbers.
   *
   * @throws TypeError where `json` is no object of the fields of their types, a point of numbers
   * with an exact distance or an exact point with a number; a `RangeError` for a point of another
   * dimension than the position, a negative distance or a number that is not finite; the errors
   * of {@link WyckoffPosition.fromJSON} and {@link Rational.fromJSON}.
   * @example
   * ```ts
   * import { FriezeGroup, WyckoffDistance } from 'symcrys';
   *
   * const [d] = FriezeGroup.of('p11m').defaultSetting().wyckoffDistances([0.25, 0.5]);
   * WyckoffDistance.fromJSON(JSON.parse(JSON.stringify(d))).equals(d!); // => true
   * ```
   */
  static fromJSON(json: unknown): WyckoffDistance<readonly Rational[] | readonly number[]> {
    const operation = 'WyckoffDistance.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(json, 'WyckoffDistance', '{ position, point, distance }', operation);
      const position = WyckoffPosition.fromJSON(fields['position']);
      const listed = fields['point'];
      const dimension = position.coordinates()[0]?.linear.length;
      if (!Array.isArray(listed)) {
        throw new TypeError(`${operation}: point must be an array of coordinates, not ${describe(listed)}`);
      }
      const point = entriesOf(listed);
      if (point.length !== dimension) {
        throw new RangeError(
          `${operation}: point has ${point.length} coordinates, the position ${String(dimension)}`,
        );
      }
      const distance = fields['distance'];
      if (point.every((x: unknown) => typeof x === 'number')) {
        if (typeof distance !== 'number') {
          throw new TypeError(
            `${operation}: the distance of a point in floating point is a number, not ${describe(distance)}`,
          );
        }
        if (!Number.isFinite(distance) || distance < 0 || !point.every((x) => Number.isFinite(x))) {
          throw new RangeError(`${operation}: a distance is a finite number from 0, the point finite`);
        }
        return given(WyckoffDistance, position, numbers(point as number[]), distance) as WyckoffDistance<
          readonly number[]
        >;
      }
      const exact = Object.freeze(point.map((x) => Rational.fromJSON(x)));
      const d = Rational.fromJSON(distance);
      if (d.numerator < 0) {
        throw new RangeError(`${operation}: a distance is a number from 0`);
      }
      return given(WyckoffDistance, position, exact, d) as WyckoffDistance<readonly Rational[]>;
    });
  }

  /**
   * The JSON form: the position as the JSON form of a `WyckoffPosition`, the point and the
   * distance, which {@link WyckoffDistance.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * JSON.stringify(LineGroup.of('p1').defaultSetting().wyckoffDistances([0.25])[0]); // => '{"position":{"letter":"a","multiplicity":1,"siteSymmetrySymbol":"1","coordinates":[{"linear":[[1]],"constant":[{"numerator":0,"denominator":1}]}],"siteSymmetryOperations":[0]},"point":[0.25],"distance":0}'
   * ```
   */
  toJSON(): {
    position: WyckoffPosition;
    point: P;
    distance: P extends readonly number[] ? number : Rational;
  } {
    return { position: this.position, point: this.point, distance: this.distance };
  }

  /**
   * Whether the two are the same distance, field by field; distances of points of different kinds
   * never are.
   *
   * @throws TypeError where `other` is no `WyckoffDistance`.
   * @example
   * ```ts
   * import { LineGroup, Rational } from 'symcrys';
   *
   * const s = LineGroup.of('pm').defaultSetting();
   * s.wyckoffDistances([0.5])[1]?.equals(s.wyckoffDistances([0.5])[1]!); // => true
   * s.wyckoffDistances([0.5])[1]?.equals(s.wyckoffDistances([new Rational(1, 2)])[1]!); // => false
   * ```
   */
  equals(other: WyckoffDistance<unknown>): boolean {
    const o = instance(other, WyckoffDistance, 'other', 'WyckoffDistance.equals') as WyckoffDistance<unknown>;
    const a = this.point as readonly unknown[];
    const b = o.point as readonly unknown[];
    const same = (x: unknown, y: unknown): boolean =>
      x instanceof Rational ? y instanceof Rational && x.equals(y) : typeof y === 'number' && x === y;
    return (
      this.position.equals(o.position) &&
      a.length === b.length &&
      a.every((x, i) => same(x, b[i])) &&
      same(this.distance, o.distance)
    );
  }
}

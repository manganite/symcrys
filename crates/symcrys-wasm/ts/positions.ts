// The Wyckoff positions of a setting and the distances of a point to them (`crates/MAPPING.md`,
// "Site symmetry, orbits and Wyckoff positions"): `WyckoffPosition`, `MagneticWyckoffPosition`
// and `WyckoffDistance`,
// results that hold the data the crate gave, compared field by field, each field as its own type
// compares (decision 22).

import {
  jsonAscending,
  jsonFilled,
  jsonInteger,
  jsonIntegers,
  jsonLetter,
  jsonList,
  jsonNumber,
  jsonOfDimension,
  jsonPart,
  jsonParts,
  jsonPoint,
} from './arguments.js';
import { Coordinates, readCoordinates } from './coordinates.js';
import { within } from './errors.js';
import { Flat } from './flat.js';
import { Rational } from './rational.js';
import { GIVEN, given, instance, jsonObject, sameCoordinate, sameNumbers, samePoint, typed } from './values.js';

// `crates/MAPPING.md`, decision 22.
/** The fields of the JSON form of a Wyckoff position, `fields`, that `operation` reads: its
 * letter, multiplicity, oriented symbol, coordinates and the operations of the site symmetry of
 * its first coordinates. The readers of a Wyckoff position, plain or magnetic, read them here. */
function positionFields(
  fields: Record<string, unknown>,
  operation: string,
): [string, number, string, readonly Coordinates[], readonly number[]] {
  const letter = jsonLetter(fields['letter'], 'letter', operation);
  const multiplicity = jsonInteger(fields['multiplicity'], 'multiplicity', operation, 1);
  const siteSymmetrySymbol = typed(fields['siteSymmetrySymbol'], 'string', 'siteSymmetrySymbol', operation);
  const coordinates = jsonFilled(
    jsonParts(fields['coordinates'], 'coordinates', operation, Coordinates.fromJSON),
    'coordinates',
    operation,
  );
  const dimension = (coordinates[0] as Coordinates).linear.length;
  coordinates.forEach((c, i) =>
    jsonOfDimension(c.linear.length, `entry ${i} of coordinates`, dimension, 'entry 0 of coordinates', operation),
  );
  const operations = jsonFilled(
    jsonAscending(fields['siteSymmetryOperations'], 'siteSymmetryOperations', operation),
    'siteSymmetryOperations',
    operation,
  );
  return [letter, multiplicity, siteSymmetrySymbol, coordinates, operations];
}

/** The Wyckoff position that the crate wrote next: its letter, multiplicity, oriented symbol,
 * coordinates and the operations of the site symmetry of its first coordinates. */
function readPosition(r: Flat): WyckoffPosition {
  const letter = r.text();
  const multiplicity = r.number();
  const siteSymmetrySymbol = r.text();
  const coordinates = r.list(readCoordinates);
  return given(WyckoffPosition, letter, multiplicity, siteSymmetrySymbol, coordinates, r.numbers());
}

/** The Wyckoff position of a result of the crate. */
export function wyckoffPositionOf(data: Float64Array): WyckoffPosition {
  return Flat.read(data, readPosition);
}

/** The Wyckoff positions of a result of the crate, a list of positions. */
export function wyckoffPositionsOf(data: Float64Array): readonly WyckoffPosition[] {
  return Flat.read(data, (r) => r.list(readPosition));
}

/**
 * A Wyckoff position of a group in a setting: its letter, its multiplicity, its site symmetry and
 * the coordinates of its points.
 *
 * Given by {@link Setting.wyckoffPositions}, all of a group, and {@link Setting.wyckoffPosition},
 * that of a point.
 *
 * The letters and the coordinates of the crystal classes, the plane point groups and the plane and
 * frieze groups are those of the International Tables. For the settings with unique axis a, `2mm`
 * and `m2m` of `mm2` and `11m` of the plane point group `m` they list no positions; these are those
 * of the listed settings on the changed axes, with the same letters.
 *
 * Guide: {@link https://manganite.github.io/symcrys/groups-with-translations.html#wyckoff-positions | Wyckoff positions}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#wyckoff-positions | Wyckoff positions}.
 *
 * @example
 * ```ts
 * import { PlaneGroup } from 'symcrys';
 *
 * // The position c of p4gm, on its mirror lines.
 * const c = PlaneGroup.of('p4gm').standardSetting().wyckoffPositions()[1];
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
   * fields that cannot be those of a position, such as a letter that is not one character, a
   * multiplicity below 1, no coordinates, coordinates of different dimensions, or indices that are
   * not ascending; a {@link SymcrysError} of the kind `Overflow` for an integer beyond ±(2⁵³ − 1);
   * the errors of {@link Coordinates.fromJSON}.
   * @example
   * ```ts
   * import { FriezeGroup, WyckoffPosition } from 'symcrys';
   *
   * const b = FriezeGroup.of('p2mg').standardSetting().wyckoffPositions()[1];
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
      return given(WyckoffPosition, ...positionFields(fields, operation));
    });
  }

  /**
   * The Wyckoff letter: `a`, `b` and so on, from the most special position to the general one; `o`
   * for the origin of a point group where it is a position of its own.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').standardSetting().wyckoffPositions().map((p) => p.letter()); // => ['c', 'b', 'a']
   * ```
   */
  letter(): string {
    return this.#letter;
  }

  /**
   * The multiplicity: the number of equivalent points, in a group with translations those in the
   * conventional cell, in a frieze group those in one period a.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // The general position of c2mm, the centring (1/2,1/2)+ counted.
   * PlaneGroup.of('c2mm').standardSetting().wyckoffPositions()[0]?.multiplicity(); // => 8
   * ```
   */
  multiplicity(): number {
    return this.#multiplicity;
  }

  /**
   * The site symmetry as an oriented symbol, such as `..m`, `2.mm` or `4mm`; `1` for the general
   * position.
   *
   * It has an entry for each set of symmetry directions, in the order of the Hermann–Mauguin symbol
   * of the group, and in the plane one for the rotation point before them: the symmetry elements
   * through the point along the directions of the set, or a dot where there are none. In a
   * monoclinic group, whose symmetry has one direction, it is written without dots (`2`, `m`).
   *
   * @example
   * ```ts
   * import { FriezeGroup } from 'symcrys';
   *
   * // The six positions of the frieze group p2mm.
   * FriezeGroup.of('p2mm').standardSetting().wyckoffPositions().map((p) => p.siteSymmetrySymbol()); // => ['1', '.m.', '.m.', '..m', '2mm', '2mm']
   * ```
   */
  siteSymmetrySymbol(): string {
    return this.#siteSymmetrySymbol;
  }

  /**
   * The coordinates of the points, such as `x,x+1/2` and `-x,-x+1/2`: those of the first point,
   * then its images under the operations, in their order.
   *
   * In a centred group they are given without the centring: together with their translates by the
   * centring they are all the points.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * PlaneGroup.of('p2').standardSetting().wyckoffPositions()[0]?.coordinates().map(String); // => ['x,y', '-x,-y']
   * ```
   */
  coordinates(): readonly Coordinates[] {
    return this.#coordinates;
  }

  /**
   * The operations of the site symmetry of the first coordinates: their indices in
   * {@link Setting.operations}, counted from 0 and ascending.
   *
   * They leave a point with these coordinates unchanged for every value of the parameters, in a
   * group with translations up to a lattice translation.
   *
   * @example
   * ```ts
   * import { PlaneGroup } from 'symcrys';
   *
   * // 1/2,1/2 of p2 is fixed by 1 and by 2 with the translation (1, 1).
   * PlaneGroup.of('p2').standardSetting().wyckoffPositions()[1]?.siteSymmetryOperations(); // => [0, 1]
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
   * JSON.stringify(LineGroup.of('pm').standardSetting().wyckoffPositions()[2]); // => '{"letter":"a","multiplicity":1,"siteSymmetrySymbol":"m","coordinates":[{"linear":[[0]],"constant":[{"numerator":0,"denominator":1}]}],"siteSymmetryOperations":[0,1]}'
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
   * // The last two positions, b and a, of the list from the general position i.
   * const [b, a] = PlaneGroup.of('p2mm').standardSetting().wyckoffPositions().slice(-2);
   * a?.equals(a); // => true
   * a?.equals(b!); // => false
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
      sameNumbers(o.#siteSymmetryOperations, this.#siteSymmetryOperations)
    );
  }
}

/** The Wyckoff position of a magnetic point group that the crate wrote next: the fields of a
 * Wyckoff position, then the moment at each coordinate. */
function readMagneticPosition(r: Flat): MagneticWyckoffPosition {
  const letter = r.text();
  const multiplicity = r.number();
  const siteSymmetrySymbol = r.text();
  const coordinates = r.list(readCoordinates);
  const operations = r.numbers();
  return given(
    MagneticWyckoffPosition,
    letter,
    multiplicity,
    siteSymmetrySymbol,
    coordinates,
    operations,
    r.list((t) => t.rows()),
  );
}

/** The Wyckoff position of a magnetic point group of a result of the crate. */
export function magneticWyckoffPositionOf(data: Float64Array): MagneticWyckoffPosition {
  return Flat.read(data, readMagneticPosition);
}

/** The Wyckoff positions of a magnetic point group of a result of the crate. */
export function magneticWyckoffPositionsOf(data: Float64Array): readonly MagneticWyckoffPosition[] {
  return Flat.read(data, (r) => r.list(readMagneticPosition));
}

/**
 * A Wyckoff position of a magnetic point group: that of its family group, with the magnetic site
 * symmetry and the magnetic moment allowed at each of its points.
 *
 * Time reversal moves no point, so that the letter, the multiplicity and the coordinates are those
 * of the family group. Given by {@link Setting.wyckoffPositions} and
 * {@link Setting.wyckoffPosition}.
 *
 * Guide: {@link https://manganite.github.io/symcrys/magnetic-point-groups.html#magnetic-moments-at-the-wyckoff-positions | Magnetic moments at the Wyckoff positions}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#magnetic-groups | Magnetic groups}.
 *
 * @example
 * ```ts
 * import { MagneticPointGroup, Setting } from 'symcrys';
 *
 * // 6'm'm: the mirror m through x,0,z keeps a moment normal to it, u,2u,0 along a, b, c.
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
   * fields that cannot be those of a position, such as a letter that is not one character, a
   * multiplicity below 1, coordinates of different dimensions, or another number of moments than of
   * coordinates; a {@link SymcrysError} of the kind `Overflow` for an integer beyond ±(2⁵³ − 1);
   * the errors of {@link Coordinates.fromJSON}.
   * @example
   * ```ts
   * import { MagneticPointGroup, MagneticWyckoffPosition } from 'symcrys';
   *
   * const a = MagneticPointGroup.of("4/mm'm'").standardSetting().wyckoffPositions().at(-1);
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
      const [letter, multiplicity, siteSymmetrySymbol, read, operations] = positionFields(fields, operation);
      // `positionFields` refuses a position without coordinates.
      const dimension = (read[0] as Coordinates).linear.length;
      const ofDimension = (row: readonly unknown[], name: string): void =>
        jsonOfDimension(row.length, name, dimension, 'coordinates', operation);
      const moments = jsonList(fields['moments'], 'moments', operation, (m, moment) => {
        const matrix = jsonList(
          m,
          moment,
          operation,
          (row, name) => {
            const entries = jsonIntegers(row, name, operation);
            ofDimension(entries, name);
            return entries;
          },
          'row',
        );
        ofDimension(matrix, moment);
        return matrix;
      });
      if (moments.length !== read.length) {
        throw new RangeError(
          `${operation}: moments holds one moment per entry of coordinates, ${read.length}, ` +
            `not ${moments.length}`,
        );
      }
      return given(MagneticWyckoffPosition, letter, multiplicity, siteSymmetrySymbol, read, operations, moments);
    });
  }

  /**
   * The Wyckoff letter, that of the position of the family group.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("4/mm'm'").standardSetting().wyckoffPositions().map((p) => p.letter()); // => ['g', 'f', 'e', 'd', 'c', 'b', 'a', 'o']
   * ```
   */
  letter(): string {
    return this.#letter;
  }

  /**
   * The multiplicity: the number of equivalent points, that of the position of the family group.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("4/mm'm'").standardSetting().wyckoffPositions()[0]?.multiplicity(); // => 16
   * ```
   */
  multiplicity(): number {
    return this.#multiplicity;
  }

  /**
   * The magnetic site symmetry as an oriented symbol, such as `4'..` or `m.m'2'`.
   *
   * It is that of the position of the family group ({@link WyckoffPosition.siteSymmetrySymbol})
   * with a prime on each element that is combined with time reversal. Where 1′ itself belongs to
   * the site symmetry, as everywhere in a grey group, `1'` follows the symbol instead: `m.m21'`.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup, Setting } from 'symcrys';
   *
   * // 6'm'm: the axis 0,0,z is fixed by the whole group.
   * Setting.parse(MagneticPointGroup, "6'm'm").wyckoffPositions().find((p) => String(p.coordinates()[0]) === '0,0,z')?.siteSymmetrySymbol(); // => "6'm'm"
   * ```
   */
  siteSymmetrySymbol(): string {
    return this.#siteSymmetrySymbol;
  }

  /**
   * The coordinates of the points, those of the position of the family group.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * MagneticPointGroup.of("2'").standardSetting().wyckoffPositions()[1]?.coordinates().map(String); // => ['0,y,0']
   * ```
   */
  coordinates(): readonly Coordinates[] {
    return this.#coordinates;
  }

  /**
   * The operations of the site symmetry of the first coordinates: their indices in
   * {@link Setting.operations}, counted from 0 and ascending.
   *
   * They leave a point with these coordinates unchanged for every value of the parameters, with or
   * without time reversal.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // The axis of 2' is fixed by the identity and by 2'.
   * MagneticPointGroup.of("2'").standardSetting().wyckoffPositions()[1]?.siteSymmetryOperations(); // => [0, 1]
   * ```
   */
  siteSymmetryOperations(): readonly number[] {
    return this.#siteSymmetryOperations;
  }

  /**
   * The magnetic moment that the site symmetry allows at each of the
   * {@link MagneticWyckoffPosition.coordinates}, in their order: a matrix M of integers for the
   * moment M·(u, v, w), with free u, v, w.
   *
   * The rows are the components of the moment along the basis vectors a, b, c of the setting: the
   * rows 1,0,0, 2,0,0 and 0,0,0 are the moment u,2u,0. The matrix is zero where no moment is
   * allowed, as everywhere in a grey group. The moments at all coordinates belong together: that at
   * a further one is the image of the first, with the same u, v, w.
   *
   * @example
   * ```ts
   * import { MagneticPointGroup } from 'symcrys';
   *
   * // 4/mm'm': the fourfold axis keeps a moment along it, 0,0,w.
   * MagneticPointGroup.of("4/mm'm'").standardSetting().wyckoffPosition([0, 0, 1]).moments()[0]; // => [[0, 0, 0], [0, 0, 0], [0, 0, 1]]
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
   * JSON.parse(JSON.stringify(MagneticPointGroup.of("2'").standardSetting().wyckoffPositions()[1])).moments; // => [[[1, 0, 0], [0, 0, 0], [0, 0, 1]]]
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
   * const [b, a] = MagneticPointGroup.of("2'").standardSetting().wyckoffPositions().slice(-2);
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
): readonly WyckoffDistance<readonly Rational[] | readonly number[]>[] {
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
 * How far a point lies from one Wyckoff position, with the point of the position nearest to it.
 *
 * Given by {@link Setting.wyckoffDistances}, one for each position. Exact for an exact point, a
 * {@link Rational} and an array of them; in floating point a number and an array of numbers.
 *
 * Guide: {@link https://manganite.github.io/symcrys/groups-with-translations.html#wyckoff-distances | Wyckoff distances}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#points-in-floating-point | Points in floating point}.
 *
 * @example
 * ```ts
 * import { PlaneGroup, Rational } from 'symcrys';
 *
 * // pm: the point 1/10,1/3 lies 1/10 from the mirror line 0,y, the position a.
 * const distances = PlaneGroup.of('pm').standardSetting().wyckoffDistances([new Rational(1, 10), new Rational(1, 3)]);
 * const a = distances[2];
 * [a?.position.letter(), String(a?.distance)]; // => ['a', '1/10']
 * a?.point.map(String); // => ['0', '1/3']
 * ```
 */
export class WyckoffDistance<P> {
  /**
   * The Wyckoff position.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').standardSetting().wyckoffDistances([0.3]).map((d) => d.position.letter()); // => ['c', 'b', 'a']
   * ```
   */
  readonly position: WyckoffPosition;

  /**
   * The point of the position that is nearest to the given one; in a group with translations its
   * translate in the cell, with coordinates along the lattice in [0, 1).
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').standardSetting().wyckoffDistances([0.375])[1]?.point; // => [0.5]
   * ```
   */
  readonly point: P;

  /**
   * The distance: the largest amount by which a coordinate has to change, or, measured with a
   * lattice basis, the Euclidean distance in the unit of the basis.
   *
   * @example
   * ```ts
   * import { LineGroup } from 'symcrys';
   *
   * LineGroup.of('pm').standardSetting().wyckoffDistances([0.375]).map((d) => d.distance); // => [0, 0.125, 0.375]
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
   * dimension than the position, or a coordinate or a distance that is not finite; the errors of
   * {@link WyckoffPosition.fromJSON} and {@link Rational.fromJSON}.
   * @example
   * ```ts
   * import { FriezeGroup, WyckoffDistance } from 'symcrys';
   *
   * const [d] = FriezeGroup.of('p11m').standardSetting().wyckoffDistances([0.25, 0.5]);
   * WyckoffDistance.fromJSON(JSON.parse(JSON.stringify(d))).equals(d!); // => true
   * ```
   */
  static fromJSON(json: unknown): WyckoffDistance<readonly Rational[] | readonly number[]> {
    const operation = 'WyckoffDistance.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(json, 'WyckoffDistance', '{ position, point, distance }', operation);
      const position = jsonPart(fields['position'], 'position', operation, WyckoffPosition.fromJSON);
      const point = jsonPoint(fields['point'], 'point', operation);
      // `WyckoffPosition.fromJSON` refuses a position without coordinates.
      const dimension = (position.coordinates()[0] as Coordinates).linear.length;
      jsonOfDimension(point.length, 'point', dimension, 'position', operation);
      // The distance of a point in floating point is a number, that of an exact one a `Rational`.
      const distance =
        typeof point[0] === 'number'
          ? jsonNumber(fields['distance'], 'distance', operation)
          : jsonPart(fields['distance'], 'distance', operation, Rational.fromJSON);
      return given(WyckoffDistance, position, point, distance) as WyckoffDistance<readonly Rational[] | readonly number[]>;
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
   * JSON.stringify(LineGroup.of('p1').standardSetting().wyckoffDistances([0.25])[0]); // => '{"position":{"letter":"a","multiplicity":1,"siteSymmetrySymbol":"1","coordinates":[{"linear":[[1]],"constant":[{"numerator":0,"denominator":1}]}],"siteSymmetryOperations":[0]},"point":[0.25],"distance":0}'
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
   * const s = LineGroup.of('pm').standardSetting();
   * s.wyckoffDistances([0.5])[1]?.equals(s.wyckoffDistances([0.5])[1]!); // => true
   * s.wyckoffDistances([0.5])[1]?.equals(s.wyckoffDistances([new Rational(1, 2)])[1]!); // => false
   * ```
   */
  equals(other: WyckoffDistance<unknown>): boolean {
    const o = instance(other, WyckoffDistance, 'other', 'WyckoffDistance.equals') as WyckoffDistance<unknown>;
    return (
      this.position.equals(o.position) &&
      samePoint(this.point as readonly unknown[], o.point as readonly unknown[]) &&
      sameCoordinate(this.distance, o.distance)
    );
  }
}

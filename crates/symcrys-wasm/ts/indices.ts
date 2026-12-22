// The indices of the crate (`crates/MAPPING.md`, "Crystal forms and indices"): `Hkl`, `Uvw`,
// `Hkil`, `Uvtw`, `SymbolicIndex` and `SymbolicIndices`, immutable values that hold their data as
// plain values (rule Q). Every value is made, read, written, compared and answered by the crate.

import * as native from '../pkg/symcrys_wasm.js';
import { numbers } from './arguments.js';
import { call } from './errors.js';
import { Flat, Input } from './flat.js';
import { GIVEN, given, instance, jsonObject } from './values.js';

/** The input of the integers `values`, named `name`, an argument of `operation`. */
function indicesInput(values: unknown, name: string, operation: string): Float64Array {
  return Input.of(operation, (w) => w.integers(values, name));
}


/** The coefficients and the constant of a symbolic Miller index, as the native module gives
 * them. */
interface FormParts {
  readonly coefficients: readonly number[];
  readonly constant: number;
}

/** The text of symbolic Miller indices as the crate writes it, and their dimension. */
export interface SymbolicParts {
  readonly text: string;
  readonly dimension: number;
}
/**
 * A face (hkl): Miller indices, the coordinates of its normal in the reciprocal basis a*, b*, c*
 * of a setting, three for hexagonal axes too (without i = −(h + k)); in the plane an edge (hk),
 * on the line (h). The dimension is the number of indices, 1, 2 or 3. Immutable; written
 * `(1-10)`.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.Hkl.html | Hkl} of the crate.
 * @example
 * ```ts
 * import { Hkl } from 'symcrys';
 *
 * const face = new Hkl(1, -1, 0);
 * face.toString(); // => '(1-10)'
 * face.indices; // => [1, -1, 0]
 * ```
 */
export class Hkl {
  /**
   * The indices h, k, l, as many as the dimension.
   *
   * @example
   * ```ts
   * import { Hkl } from 'symcrys';
   *
   * new Hkl(1, 0).indices; // => [1, 0]
   * ```
   */
  readonly indices: readonly number[];

  /**
   * The face of the indices, one per axis: 1, 2 or 3 integers.
   *
   * @throws TypeError where an index is no integer; a `RangeError` for no index or more than
   * three; a {@link SymcrysError} of the kind `Overflow` for an index beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Hkl } from 'symcrys';
   *
   * new Hkl(1, 1, 1).toString(); // => '(111)'
   * new Hkl(10, -1, 0).toString(); // => '(10,-1,0)'
   * ```
   */
  constructor(...indices: number[]);
  constructor(...args: unknown[]) {
    const indices =
      args[0] === GIVEN ? (args[1] as readonly number[]) : numbersOf(call(() => native.hkl_new(indicesInput(args, 'the indices', 'Hkl'))));
    this.indices = indices;
    Object.freeze(this);
  }

  /**
   * The face that a text writes in the dimension given: `(1-10)`, `(1 -1 0)` or `(10,-1,0)`, in
   * the plane `(1-1)`; `(12)` is (1, 2) in the plane and h = 12 on the line.
   *
   * @throws TypeError where `text` is no string or `dimension` no integer; a `RangeError` for a
   * dimension other than 1, 2 or 3; a {@link SymcrysError} of the kind `Parse` for a text of
   * another form.
   * @example
   * ```ts
   * import { Hkl } from 'symcrys';
   *
   * Hkl.parse('(10,-1,0)', 3).indices; // => [10, -1, 0]
   * Hkl.parse('(12)', 2).indices; // => [1, 2]
   * Hkl.parse('(12)', 1).indices; // => [12]
   * ```
   */
  static parse(text: string, dimension: number): Hkl {
    return given(Hkl, numbersOf(call(() => native.hkl_parse(text, dimension))));
  }

  /**
   * Compares two faces of one dimension by their indices, in order: -1, 0 or 1, the order of
   * `Array.prototype.sort`.
   *
   * @throws TypeError where `a` or `b` is no `Hkl`; a `RangeError` for faces of different
   * dimensions.
   * @example
   * ```ts
   * import { Hkl } from 'symcrys';
   *
   * Hkl.compare(new Hkl(0, 0, 1), new Hkl(1, 0, 0)); // => -1
   * ```
   */
  static compare(a: Hkl, b: Hkl): -1 | 0 | 1 {
    const x = instance(a, Hkl, 'a', 'Hkl.compare');
    const y = instance(b, Hkl, 'b', 'Hkl.compare');
    return call(() => native.hkl_compare(indicesInput(x.indices, 'a', 'Hkl.compare'), indicesInput(y.indices, 'b', 'Hkl.compare')));
  }

  /**
   * Reads the JSON form that {@link Hkl.toJSON} writes, `{ indices }`.
   *
   * @throws TypeError where `json` is no object or an index no integer; the errors of the
   * constructor.
   * @example
   * ```ts
   * import { Hkl } from 'symcrys';
   *
   * Hkl.fromJSON(JSON.parse('{"indices":[1,1,1]}')).toString(); // => '(111)'
   * ```
   */
  static fromJSON(json: unknown): Hkl {
    const { indices } = jsonObject(json, 'Hkl', '{ indices }', 'Hkl.fromJSON');
    return given(Hkl, numbersOf(call(() => native.hkl_from_json(indicesInput(indices, 'the indices', 'Hkl.fromJSON')))));
  }

  /**
   * The JSON form, the indices, which {@link Hkl.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { Hkl } from 'symcrys';
   *
   * JSON.stringify(new Hkl(1, -1, 0)); // => '{"indices":[1,-1,0]}'
   * ```
   */
  toJSON(): { indices: readonly number[] } {
    return { indices: this.indices };
  }

  /**
   * The text form, `(1-10)`, or with commas where an index has more than one digit, which
   * {@link Hkl.parse} reads.
   *
   * @example
   * ```ts
   * import { Hkl } from 'symcrys';
   *
   * new Hkl(1, -1).toString(); // => '(1-1)'
   * ```
   */
  toString(): string {
    return call(() => native.hkl_to_string(indicesInput(this.indices, 'the indices', 'Hkl.toString')));
  }

  /**
   * Whether the two are the same indices; faces of different dimensions never are.
   *
   * @throws TypeError where `other` is no `Hkl`.
   * @example
   * ```ts
   * import { Hkl } from 'symcrys';
   *
   * new Hkl(1, 0, 0).equals(new Hkl(1, 0, 0)); // => true
   * new Hkl(2, 0, 0).equals(new Hkl(1, 0, 0)); // => false
   * ```
   */
  equals(other: Hkl): boolean {
    const o = instance(other, Hkl, 'other', 'Hkl.equals');
    return call(() => native.hkl_equals(indicesInput(this.indices, 'the indices', 'Hkl.equals'), indicesInput(o.indices, 'the other indices', 'Hkl.equals')));
  }

  /**
   * The face with its indices divided by their greatest common divisor, signs kept.
   *
   * @throws a {@link SymcrysError} of the kind `ZeroVector` for all zeros.
   * @example
   * ```ts
   * import { Hkl } from 'symcrys';
   *
   * new Hkl(2, -2, 0).reduced().toString(); // => '(1-10)'
   * ```
   */
  reduced(): Hkl {
    return given(Hkl, numbersOf(call(() => native.hkl_reduced(indicesInput(this.indices, 'the indices', 'Hkl.reduced')))));
  }

  /**
   * The face (hkl) of hexagonal axes as (hkil), with i = −(h + k) (Frank, _Acta Cryst._ **18**,
   * 862 (1965), Eq. (22), p. 864). Of space only.
   *
   * @throws a `RangeError` for a face not of space; a {@link SymcrysError} of the kind
   * `Overflow` where i does not fit.
   * @example
   * ```ts
   * import { Hkl } from 'symcrys';
   *
   * new Hkl(1, -1, 0).toHkil().toString(); // => '(1-100)'
   * ```
   */
  toHkil(): Hkil {
    return given(Hkil, numbersOf(call(() => native.hkl_to_hkil(indicesInput(this.indices, 'the indices', 'Hkl.toHkil')))));
  }

  /**
   * The zone axis `[uvw]` of this face and `other`, the solution of the zone law
   * hu + kv + lw = 0: their cross product reduced, its sign following the order of the faces;
   * `undefined` for parallel faces. Of space only.
   *
   * @throws TypeError where `other` is no `Hkl`; a `RangeError` for a face not of space; a
   * {@link SymcrysError} of the kind `ZeroVector` for (000), which is no face, `Overflow` where an
   * index of the axis is beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Hkl } from 'symcrys';
   *
   * new Hkl(1, 0, 0).zoneAxis(new Hkl(0, 1, 0))?.toString(); // => '[001]'
   * new Hkl(1, 0, 0).zoneAxis(new Hkl(2, 0, 0)); // => undefined
   * ```
   */
  zoneAxis(other: Hkl): Uvw | undefined {
    const o = instance(other, Hkl, 'other', 'Hkl.zoneAxis');
    const axis = Flat.read(call(() => native.hkl_zone_axis(indicesInput(this.indices, 'the indices', 'Hkl.zoneAxis'), indicesInput(o.indices, 'the other indices', 'Hkl.zoneAxis'))), (r) =>
      r.option((t) => t.numbers()),
    );
    return axis === undefined ? undefined : given(Uvw, axis);
  }
}

/**
 * A lattice direction `[uvw]`: integer coordinates in the basis a, b, c of a setting, three for
 * hexagonal axes too; in the plane `[uv]`, on the line `[u]`. The dimension is the number of
 * indices, 1, 2 or 3. Immutable; written `[1-10]`.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.Uvw.html | Uvw} of the crate.
 * @example
 * ```ts
 * import { Uvw } from 'symcrys';
 *
 * const direction = new Uvw(1, 1, 0);
 * direction.toString(); // => '[110]'
 * direction.indices; // => [1, 1, 0]
 * ```
 */
export class Uvw {
  /**
   * The indices u, v, w, as many as the dimension.
   *
   * @example
   * ```ts
   * import { Uvw } from 'symcrys';
   *
   * new Uvw(0, 0, 1).indices; // => [0, 0, 1]
   * ```
   */
  readonly indices: readonly number[];

  /**
   * The direction of the indices, one per axis: 1, 2 or 3 integers.
   *
   * @throws TypeError where an index is no integer; a `RangeError` for no index or more than
   * three; a {@link SymcrysError} of the kind `Overflow` for an index beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Uvw } from 'symcrys';
   *
   * new Uvw(1, -1, 0).toString(); // => '[1-10]'
   * ```
   */
  constructor(...indices: number[]);
  constructor(...args: unknown[]) {
    const indices =
      args[0] === GIVEN ? (args[1] as readonly number[]) : numbersOf(call(() => native.uvw_new(indicesInput(args, 'the indices', 'Uvw'))));
    this.indices = indices;
    Object.freeze(this);
  }

  /**
   * The direction that a text writes in the dimension given: `[1-10]`, `[1 -1 0]` or
   * `[10,-1,0]`, in the plane `[1-1]`.
   *
   * @throws TypeError where `text` is no string or `dimension` no integer; a `RangeError` for a
   * dimension other than 1, 2 or 3; a {@link SymcrysError} of the kind `Parse` for a text of
   * another form.
   * @example
   * ```ts
   * import { Uvw } from 'symcrys';
   *
   * Uvw.parse('[1 -1 0]', 3).indices; // => [1, -1, 0]
   * ```
   */
  static parse(text: string, dimension: number): Uvw {
    return given(Uvw, numbersOf(call(() => native.uvw_parse(text, dimension))));
  }

  /**
   * Compares two directions of one dimension by their indices, in order: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `Uvw`; a `RangeError` for directions of different
   * dimensions.
   * @example
   * ```ts
   * import { Uvw } from 'symcrys';
   *
   * Uvw.compare(new Uvw(1, 0, 0), new Uvw(0, 1, 0)); // => 1
   * ```
   */
  static compare(a: Uvw, b: Uvw): -1 | 0 | 1 {
    const x = instance(a, Uvw, 'a', 'Uvw.compare');
    const y = instance(b, Uvw, 'b', 'Uvw.compare');
    return call(() => native.uvw_compare(indicesInput(x.indices, 'a', 'Uvw.compare'), indicesInput(y.indices, 'b', 'Uvw.compare')));
  }

  /**
   * Reads the JSON form that {@link Uvw.toJSON} writes, `{ indices }`.
   *
   * @throws TypeError where `json` is no object or an index no integer; the errors of the
   * constructor.
   * @example
   * ```ts
   * import { Uvw } from 'symcrys';
   *
   * Uvw.fromJSON({ indices: [0, 0, 1] }).toString(); // => '[001]'
   * ```
   */
  static fromJSON(json: unknown): Uvw {
    const { indices } = jsonObject(json, 'Uvw', '{ indices }', 'Uvw.fromJSON');
    return given(Uvw, numbersOf(call(() => native.uvw_from_json(indicesInput(indices, 'the indices', 'Uvw.fromJSON')))));
  }

  /**
   * The JSON form, the indices, which {@link Uvw.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { Uvw } from 'symcrys';
   *
   * JSON.stringify(new Uvw(1, 1, 0)); // => '{"indices":[1,1,0]}'
   * ```
   */
  toJSON(): { indices: readonly number[] } {
    return { indices: this.indices };
  }

  /**
   * The text form, `[1-10]`, which {@link Uvw.parse} reads.
   *
   * @example
   * ```ts
   * import { Uvw } from 'symcrys';
   *
   * `${new Uvw(2, 1)}`; // => '[21]'
   * ```
   */
  toString(): string {
    return call(() => native.uvw_to_string(indicesInput(this.indices, 'the indices', 'Uvw.toString')));
  }

  /**
   * Whether the two are the same indices; directions of different dimensions never are.
   *
   * @throws TypeError where `other` is no `Uvw`.
   * @example
   * ```ts
   * import { Uvw } from 'symcrys';
   *
   * new Uvw(1, 1, 0).equals(new Uvw(1, 1, 0)); // => true
   * ```
   */
  equals(other: Uvw): boolean {
    const o = instance(other, Uvw, 'other', 'Uvw.equals');
    return call(() => native.uvw_equals(indicesInput(this.indices, 'the indices', 'Uvw.equals'), indicesInput(o.indices, 'the other indices', 'Uvw.equals')));
  }

  /**
   * The direction with its indices divided by their greatest common divisor, signs kept.
   *
   * @throws a {@link SymcrysError} of the kind `ZeroVector` for all zeros.
   * @example
   * ```ts
   * import { Uvw } from 'symcrys';
   *
   * new Uvw(3, -3, 6).reduced().toString(); // => '[1-12]'
   * ```
   */
  reduced(): Uvw {
    return given(Uvw, numbersOf(call(() => native.uvw_reduced(indicesInput(this.indices, 'the indices', 'Uvw.reduced')))));
  }

  /**
   * The direction `[uvw]` of hexagonal axes as `[uvtw]`: `[2u − v, 2v − u, −(u + v), 3w]`
   * reduced (Frank, _Acta Cryst._ **18**, 862 (1965), Eq. (20), p. 864). Of space only.
   *
   * @throws a `RangeError` for a direction not of space; a {@link SymcrysError} of the kind
   * `ZeroVector` for `[000]`, `Overflow` where an index of the result is beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Uvw } from 'symcrys';
   *
   * new Uvw(1, 0, 0).toUvtw().toString(); // => '[2-1-10]'
   * ```
   */
  toUvtw(): Uvtw {
    return given(Uvtw, numbersOf(call(() => native.uvw_to_uvtw(indicesInput(this.indices, 'the indices', 'Uvw.toUvtw')))));
  }
}

/**
 * A face (hkil) of hexagonal axes: the Bravais–Miller indices, also called Miller–Bravais
 * indices, with i = −(h + k) (Frank, _Acta Cryst._ **18**, 862 (1965), Eqs. (21)–(22), p. 864).
 * Immutable; written `(1-100)`.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.Hkil.html | Hkil} of the crate.
 * @example
 * ```ts
 * import { Hkil } from 'symcrys';
 *
 * const face = new Hkil(1, -1, 0, 0);
 * face.toString(); // => '(1-100)'
 * face.toHkl().toString(); // => '(1-10)'
 * ```
 */
export class Hkil {
  readonly #indices: readonly number[];

  /**
   * The face (hkil).
   *
   * @throws TypeError where an index is no integer; a {@link SymcrysError} of the kind
   * `InvalidInput` unless i = −(h + k), `Overflow` for an index beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Hkil } from 'symcrys';
   *
   * new Hkil(1, 0, -1, 2).toString(); // => '(10-12)'
   * ```
   */
  constructor(h: number, k: number, i: number, l: number);
  constructor(...args: unknown[]) {
    const indices =
      args[0] === GIVEN
        ? (args[1] as readonly number[])
        : numbersOf(call(() => native.hkil_new(args[0], args[1], args[2], args[3])));
    this.#indices = indices;
    Object.freeze(this);
  }

  /**
   * The face that a text writes: `(1-100)`, `(1 -1 0 0)` or `(10,-10,0,0)`.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text of another form, `InvalidInput` unless i = −(h + k).
   * @example
   * ```ts
   * import { Hkil } from 'symcrys';
   *
   * Hkil.parse('(1-100)').indices(); // => [1, -1, 0, 0]
   * ```
   */
  static parse(text: string): Hkil {
    return given(Hkil, numbersOf(call(() => native.hkil_parse(text))));
  }

  /**
   * Compares two faces by their indices, in order: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `Hkil`.
   * @example
   * ```ts
   * import { Hkil } from 'symcrys';
   *
   * Hkil.compare(new Hkil(0, 0, 0, 1), new Hkil(1, -1, 0, 0)); // => -1
   * ```
   */
  static compare(a: Hkil, b: Hkil): -1 | 0 | 1 {
    const x = instance(a, Hkil, 'a', 'Hkil.compare');
    const y = instance(b, Hkil, 'b', 'Hkil.compare');
    return call(() => native.hkil_compare(indicesInput(x.#indices, 'a', 'Hkil.compare'), indicesInput(y.#indices, 'b', 'Hkil.compare')));
  }

  /**
   * Reads the JSON form that {@link Hkil.toJSON} writes, `{ indices }`.
   *
   * @throws TypeError where `json` is no object or an index no integer; a `RangeError` for other
   * than four indices; the errors of the constructor.
   * @example
   * ```ts
   * import { Hkil } from 'symcrys';
   *
   * Hkil.fromJSON({ indices: [1, -1, 0, 0] }).toString(); // => '(1-100)'
   * ```
   */
  static fromJSON(json: unknown): Hkil {
    const { indices } = jsonObject(json, 'Hkil', '{ indices }', 'Hkil.fromJSON');
    return given(Hkil, numbersOf(call(() => native.hkil_from_json(indicesInput(indices, 'the indices', 'Hkil.fromJSON')))));
  }

  /**
   * The indices h, k, i, l.
   *
   * @example
   * ```ts
   * import { Hkil } from 'symcrys';
   *
   * new Hkil(1, -1, 0, 0).indices(); // => [1, -1, 0, 0]
   * ```
   */
  indices(): readonly number[] {
    return this.#indices;
  }

  /**
   * The JSON form, the indices, which {@link Hkil.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { Hkil } from 'symcrys';
   *
   * JSON.stringify(new Hkil(1, -1, 0, 0)); // => '{"indices":[1,-1,0,0]}'
   * ```
   */
  toJSON(): { indices: readonly number[] } {
    return { indices: this.#indices };
  }

  /**
   * The text form, `(1-100)`, which {@link Hkil.parse} reads.
   *
   * @example
   * ```ts
   * import { Hkil } from 'symcrys';
   *
   * new Hkil(10, -10, 0, 0).toString(); // => '(10,-10,0,0)'
   * ```
   */
  toString(): string {
    return call(() => native.hkil_to_string(indicesInput(this.#indices, 'the indices', 'Hkil.toString')));
  }

  /**
   * Whether the two are the same indices.
   *
   * @throws TypeError where `other` is no `Hkil`.
   * @example
   * ```ts
   * import { Hkil } from 'symcrys';
   *
   * new Hkil(1, -1, 0, 0).equals(Hkil.parse('(1-100)')); // => true
   * ```
   */
  equals(other: Hkil): boolean {
    const o = instance(other, Hkil, 'other', 'Hkil.equals');
    return call(() => native.hkil_equals(indicesInput(this.#indices, 'the indices', 'Hkil.equals'), indicesInput(o.#indices, 'the other indices', 'Hkil.equals')));
  }

  /**
   * The face as (hkl), i left out (Frank, Eq. (21)).
   *
   * @example
   * ```ts
   * import { Hkil } from 'symcrys';
   *
   * new Hkil(1, 0, -1, 0).toHkl().toString(); // => '(100)'
   * ```
   */
  toHkl(): Hkl {
    return given(Hkl, numbersOf(call(() => native.hkil_to_hkl(indicesInput(this.#indices, 'the indices', 'Hkil.toHkl')))));
  }
}

/**
 * A direction `[uvtw]` of hexagonal axes: the Bravais–Miller indices, with t = −(u + v), in their
 * smallest integers or not (Frank, _Acta Cryst._ **18**, 862 (1965), Eqs. (19)–(20), p. 864).
 * Immutable; written `[2-1-10]`.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.Uvtw.html | Uvtw} of the crate.
 * @example
 * ```ts
 * import { Uvtw } from 'symcrys';
 *
 * const direction = new Uvtw(2, -1, -1, 0);
 * direction.toString(); // => '[2-1-10]'
 * direction.toUvw().toString(); // => '[100]'
 * ```
 */
export class Uvtw {
  readonly #indices: readonly number[];

  /**
   * The direction `[uvtw]`.
   *
   * @throws TypeError where an index is no integer; a {@link SymcrysError} of the kind
   * `InvalidInput` unless t = −(u + v), `Overflow` for an index beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Uvtw } from 'symcrys';
   *
   * new Uvtw(1, 1, -2, 3).toString(); // => '[11-23]'
   * ```
   */
  constructor(u: number, v: number, t: number, w: number);
  constructor(...args: unknown[]) {
    const indices =
      args[0] === GIVEN
        ? (args[1] as readonly number[])
        : numbersOf(call(() => native.uvtw_new(args[0], args[1], args[2], args[3])));
    this.#indices = indices;
    Object.freeze(this);
  }

  /**
   * The direction that a text writes: `[2-1-10]`, `[2 -1 -1 0]` or `[20,-10,-10,0]`.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for a
   * text of another form, `InvalidInput` unless t = −(u + v).
   * @example
   * ```ts
   * import { Uvtw } from 'symcrys';
   *
   * Uvtw.parse('[2 -1 -1 0]').indices(); // => [2, -1, -1, 0]
   * ```
   */
  static parse(text: string): Uvtw {
    return given(Uvtw, numbersOf(call(() => native.uvtw_parse(text))));
  }

  /**
   * Compares two directions by their indices, in order: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `Uvtw`.
   * @example
   * ```ts
   * import { Uvtw } from 'symcrys';
   *
   * Uvtw.compare(new Uvtw(2, -1, -1, 0), new Uvtw(2, -1, -1, 0)); // => 0
   * ```
   */
  static compare(a: Uvtw, b: Uvtw): -1 | 0 | 1 {
    const x = instance(a, Uvtw, 'a', 'Uvtw.compare');
    const y = instance(b, Uvtw, 'b', 'Uvtw.compare');
    return call(() => native.uvtw_compare(indicesInput(x.#indices, 'a', 'Uvtw.compare'), indicesInput(y.#indices, 'b', 'Uvtw.compare')));
  }

  /**
   * Reads the JSON form that {@link Uvtw.toJSON} writes, `{ indices }`.
   *
   * @throws TypeError where `json` is no object or an index no integer; a `RangeError` for other
   * than four indices; the errors of the constructor.
   * @example
   * ```ts
   * import { Uvtw } from 'symcrys';
   *
   * Uvtw.fromJSON({ indices: [2, -1, -1, 0] }).toString(); // => '[2-1-10]'
   * ```
   */
  static fromJSON(json: unknown): Uvtw {
    const { indices } = jsonObject(json, 'Uvtw', '{ indices }', 'Uvtw.fromJSON');
    return given(Uvtw, numbersOf(call(() => native.uvtw_from_json(indicesInput(indices, 'the indices', 'Uvtw.fromJSON')))));
  }

  /**
   * The indices u, v, t, w.
   *
   * @example
   * ```ts
   * import { Uvtw } from 'symcrys';
   *
   * new Uvtw(2, -1, -1, 0).indices(); // => [2, -1, -1, 0]
   * ```
   */
  indices(): readonly number[] {
    return this.#indices;
  }

  /**
   * The JSON form, the indices, which {@link Uvtw.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { Uvtw } from 'symcrys';
   *
   * JSON.stringify(new Uvtw(2, -1, -1, 0)); // => '{"indices":[2,-1,-1,0]}'
   * ```
   */
  toJSON(): { indices: readonly number[] } {
    return { indices: this.#indices };
  }

  /**
   * The text form, `[2-1-10]`, which {@link Uvtw.parse} reads.
   *
   * @example
   * ```ts
   * import { Uvtw } from 'symcrys';
   *
   * String(new Uvtw(-1, 2, -1, 0)); // => '[-12-10]'
   * ```
   */
  toString(): string {
    return call(() => native.uvtw_to_string(indicesInput(this.#indices, 'the indices', 'Uvtw.toString')));
  }

  /**
   * Whether the two are the same indices; `[2-1-10]` and `[4-2-20]` are not.
   *
   * @throws TypeError where `other` is no `Uvtw`.
   * @example
   * ```ts
   * import { Uvtw } from 'symcrys';
   *
   * new Uvtw(2, -1, -1, 0).equals(new Uvtw(4, -2, -2, 0)); // => false
   * ```
   */
  equals(other: Uvtw): boolean {
    const o = instance(other, Uvtw, 'other', 'Uvtw.equals');
    return call(() => native.uvtw_equals(indicesInput(this.#indices, 'the indices', 'Uvtw.equals'), indicesInput(o.#indices, 'the other indices', 'Uvtw.equals')));
  }

  /**
   * The direction as `[uvw]`: `[u − t, v − t, w]` reduced (Frank, Eq. (19)).
   *
   * @throws a {@link SymcrysError} of the kind `ZeroVector` for `[0000]`, `Overflow` where an index
   * of the result is beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Uvtw } from 'symcrys';
   *
   * new Uvtw(1, 1, -2, 0).toUvw().toString(); // => '[110]'
   * ```
   */
  toUvw(): Uvw {
    return given(Uvw, numbersOf(call(() => native.uvtw_to_uvw(indicesInput(this.#indices, 'the indices', 'Uvtw.toUvw')))));
  }
}

/** The form of the coefficients the crate gave. */
function formOf(parts: FormParts): SymbolicIndex {
  return given(SymbolicIndex, parts);
}

/** The coefficients and the constant of the form that the crate wrote next. */
function readForm(r: Flat): FormParts {
  const coefficients = r.numbers();
  return { coefficients, constant: r.number() };
}

/** The form of a result of the crate. */
function formOfData(data: Float64Array): SymbolicIndex {
  return Flat.read(data, (r) => formOf(readForm(r)));
}

/** The input of a form, its coefficients and its constant, named as `operation` takes them. */
function formInput(coefficients: unknown, constant: unknown, operation: string): Float64Array {
  return Input.of(operation, (w) => {
    w.integers(coefficients, 'the coefficients');
    w.integer(constant, 'the constant');
  });
}

/** The indices of a result of the crate, a list of integers. */
function numbersOf(data: Float64Array): readonly number[] {
  return Flat.read(data, (r) => r.numbers());
}

/** The text and the dimension of symbolic Miller indices the crate wrote next. */
export function readSymbolic(r: Flat): SymbolicParts {
  const text = r.text();
  return { text, dimension: r.number() };
}

/** The symbolic Miller indices of a result of the crate. */
function symbolicOf(data: Float64Array): SymbolicIndices {
  return given(SymbolicIndices, Flat.read(data, readSymbolic));
}

/**
 * One symbolic Miller index: a linear form in the values of the letters h, k, l of its dimension
 * (h, k of an edge, h on a line) with integer coefficients and an integer constant. The dimension
 * is the number of coefficients, 1, 2 or 3. A form is its coefficients, whatever the order of its
 * terms in a text: `-h+2k` is `2k-h`. Immutable; written as ITA writes an index, `h`, `-2h`, `2k-h`,
 * `-h-k`.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.SymbolicIndex.html | SymbolicIndex} of the
 * crate.
 * @example
 * ```ts
 * import { Hkl, SymbolicIndex } from 'symcrys';
 *
 * const form = SymbolicIndex.parse('2k-h', 3);
 * form.coefficients(); // => [-1, 2, 0]
 * form.constant(); // => 0
 * form.value(new Hkl(1, 2, 3)); // => 3
 * ```
 */
export class SymbolicIndex {
  readonly #coefficients: readonly number[];
  readonly #constant: number;

  /**
   * The form of the coefficients of h, k, l, one per axis of its dimension, and the constant.
   *
   * @throws TypeError where `coefficients` is no array or a coefficient or the constant no
   * integer; a `RangeError` for no coefficient or more than three; a {@link SymcrysError} of the
   * kind `Overflow` for a coefficient or the constant beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { SymbolicIndex } from 'symcrys';
   *
   * new SymbolicIndex([-1, -1, 0], 0).toString(); // => '-h-k'
   * new SymbolicIndex([0, 0], 1).toString(); // => '1'
   * new SymbolicIndex([-2], 1).toString(); // => '1-2h'
   * ```
   */
  constructor(coefficients: readonly number[], constant: number);
  constructor(...args: unknown[]) {
    const parts: FormParts =
      args[0] === GIVEN
        ? (args[1] as FormParts)
        : Flat.read(call(() => native.symbolic_index_new(formInput(args[0], args[1], 'SymbolicIndex'))), readForm);
    this.#coefficients = numbers(parts.coefficients);
    this.#constant = parts.constant;
    Object.freeze(this);
  }

  /**
   * The form that a text writes in the dimension given, in its letters (h, k, l in space, h, k
   * in the plane, h on the line): a term (`h`, `-2h`, `0`, `1`) or a sum of terms (`-h-k`,
   * `2k-h`); `i` is −(h + k), where there are h and k. No spaces.
   *
   * @throws TypeError where `text` is no string or `dimension` no integer; a `RangeError` for a
   * dimension other than 1, 2 or 3; a {@link SymcrysError} of the kind `Parse` for a text of
   * another form, a letter beyond the dimension included, `DivisionByZero` for a number with the
   * denominator 0.
   * @example
   * ```ts
   * import { SymbolicIndex } from 'symcrys';
   *
   * SymbolicIndex.parse('i', 3).toString(); // => '-h-k'
   * SymbolicIndex.parse('i', 2).coefficients(); // => [-1, -1]
   * SymbolicIndex.parse('-2h', 1).coefficients(); // => [-2]
   * ```
   */
  static parse(text: string, dimension: number): SymbolicIndex {
    return formOfData(call(() => native.symbolic_index_parse(text, dimension)));
  }

  /**
   * The form 0 of the dimension given, the default of the crate.
   *
   * @throws TypeError where `dimension` is no integer; a `RangeError` for a dimension other than
   * 1, 2 or 3.
   * @example
   * ```ts
   * import { SymbolicIndex } from 'symcrys';
   *
   * SymbolicIndex.default(3).toString(); // => '0'
   * SymbolicIndex.default(2).coefficients(); // => [0, 0]
   * ```
   */
  static default(dimension: number): SymbolicIndex {
    return formOfData(call(() => native.symbolic_index_default(dimension)));
  }

  /**
   * Reads the JSON form that {@link SymbolicIndex.toJSON} writes, `{ coefficients, constant }`, the
   * dimension the number of coefficients.
   *
   * @throws TypeError where `json` is no object, `coefficients` no array or a coefficient or the
   * constant no integer; the errors of the constructor.
   * @example
   * ```ts
   * import { SymbolicIndex } from 'symcrys';
   *
   * SymbolicIndex.fromJSON({ coefficients: [2, 0, 0], constant: 0 }).toString(); // => '2h'
   * SymbolicIndex.fromJSON({ coefficients: [1], constant: -1 }).toString(); // => 'h-1'
   * ```
   */
  static fromJSON(json: unknown): SymbolicIndex {
    const { coefficients, constant } = jsonObject(
      json,
      'SymbolicIndex',
      '{ coefficients, constant }',
      'SymbolicIndex.fromJSON',
    );
    return formOfData(call(() => native.symbolic_index_from_json(formInput(coefficients, constant, 'SymbolicIndex.fromJSON'))));
  }

  /**
   * The coefficients of h, k, l, one per axis of the dimension.
   *
   * @example
   * ```ts
   * import { SymbolicIndex } from 'symcrys';
   *
   * SymbolicIndex.parse('-2h+1', 3).coefficients(); // => [-2, 0, 0]
   * ```
   */
  coefficients(): readonly number[] {
    return this.#coefficients;
  }

  /**
   * The constant.
   *
   * @example
   * ```ts
   * import { SymbolicIndex } from 'symcrys';
   *
   * SymbolicIndex.parse('-2h+1', 3).constant(); // => 1
   * ```
   */
  constant(): number {
    return this.#constant;
  }

  /**
   * The value for the values h, k, l of an `Hkl` of the dimension of the form (h, k of an edge,
   * h on the line); a letter the form does not use is ignored.
   *
   * @throws TypeError where `values` is no `Hkl`; a `RangeError` for values of another
   * dimension; a {@link SymcrysError} of the kind `Overflow` where the value does not fit.
   * @example
   * ```ts
   * import { Hkl, SymbolicIndex } from 'symcrys';
   *
   * SymbolicIndex.parse('-h-k', 3).value(new Hkl(1, 2, 3)); // => -3
   * SymbolicIndex.parse('i', 2).value(new Hkl(5, 2)); // => -7
   * ```
   */
  value(values: Hkl): number {
    const v = instance(values, Hkl, 'values', 'SymbolicIndex.value');
    return call(() => native.symbolic_index_value(this.#input('SymbolicIndex.value'), indicesInput(v.indices, 'the values', 'SymbolicIndex.value')));
  }

  /**
   * The JSON form, the coefficients and the constant, which {@link SymbolicIndex.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { SymbolicIndex } from 'symcrys';
   *
   * JSON.stringify(SymbolicIndex.parse('2k-h', 3)); // => '{"coefficients":[-1,2,0],"constant":0}'
   * ```
   */
  toJSON(): { coefficients: readonly number[]; constant: number } {
    return { coefficients: this.#coefficients, constant: this.#constant };
  }

  /**
   * The text form, the terms with a positive coefficient first, as ITA writes them, which
   * {@link SymbolicIndex.parse} reads.
   *
   * @example
   * ```ts
   * import { SymbolicIndex } from 'symcrys';
   *
   * new SymbolicIndex([-1, 2, 0], 0).toString(); // => '2k-h'
   * ```
   */
  toString(): string {
    return call(() => native.symbolic_index_to_string(this.#input('SymbolicIndex.toString')));
  }

  /**
   * Whether the two are the same form, the same coefficients and constant; forms of different
   * dimensions never are.
   *
   * @throws TypeError where `other` is no `SymbolicIndex`.
   * @example
   * ```ts
   * import { SymbolicIndex } from 'symcrys';
   *
   * SymbolicIndex.parse('i', 3).equals(SymbolicIndex.parse('-h-k', 3)); // => true
   * SymbolicIndex.parse('h', 2).equals(SymbolicIndex.parse('h', 3)); // => false
   * ```
   */
  equals(other: SymbolicIndex): boolean {
    const o = instance(other, SymbolicIndex, 'other', 'SymbolicIndex.equals');
    return call(() => native.symbolic_index_equals(this.#input('SymbolicIndex.equals'), o.#input('SymbolicIndex.equals')));
  }

  /** The input of the form, an argument of `operation`. */
  #input(operation: string): Float64Array {
    return formInput(this.#coefficients, this.#constant, operation);
  }
}

/**
 * Symbolic Miller indices of a face: three linear forms (hkl), or four (hkil) for hexagonal axes,
 * whose third is i = −(h + k); in the plane of an edge two forms (hk) or three (hki); on a line one
 * (h). Immutable; written `h,k,i,l`, and made by the crate: by {@link SymbolicIndices.parse} and
 * as the indices of a crystal form.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.SymbolicIndices.html | SymbolicIndices}
 * of the crate.
 * @example
 * ```ts
 * import { SymbolicIndices } from 'symcrys';
 *
 * const indices = SymbolicIndices.parse('h,k,i,l', 3);
 * indices.hasI(); // => true
 * indices.indices().map(String); // => ['h', 'k', 'l']
 * ```
 */
export class SymbolicIndices {
  readonly #text: string;
  readonly #dimension: number;

  private constructor(token: typeof GIVEN, parts: SymbolicParts) {
    if (token !== GIVEN) {
      throw new TypeError(
        'SymbolicIndices: the indices are read by SymbolicIndices.parse(text, dimension) or given by ' +
          'millerIndices() of a crystal form',
      );
    }
    this.#text = parts.text;
    this.#dimension = parts.dimension;
    Object.freeze(this);
  }

  /**
   * The indices a text writes in the dimension given: N forms in the first N of the letters h,
   * k, l, or N + 1 with i = −(h + k) third of hexagonal axes, separated by commas: `h,0,l`,
   * `h, h, -2h, l`, `h,k,i`.
   *
   * @throws TypeError where `text` is no string or `dimension` no integer; a `RangeError` for a
   * dimension other than 1, 2 or 3; a {@link SymcrysError} of the kind `Parse` for a text of
   * another form, `DivisionByZero` for a number with the denominator 0.
   * @example
   * ```ts
   * import { SymbolicIndices } from 'symcrys';
   *
   * SymbolicIndices.parse('h, h, -2h, l', 3).toString(); // => 'h,h,-2h,l'
   * SymbolicIndices.parse('h,k,i', 2).hasI(); // => true
   * ```
   */
  static parse(text: string, dimension: number): SymbolicIndices {
    return symbolicOf(call(() => native.symbolic_indices_parse(text, dimension)));
  }

  /**
   * Reads the JSON form that {@link SymbolicIndices.toJSON} writes, `{ text, dimension }`, as
   * {@link SymbolicIndices.parse} reads its arguments.
   *
   * @throws TypeError where `json` is no object; the errors of {@link SymbolicIndices.parse}.
   * @example
   * ```ts
   * import { SymbolicIndices } from 'symcrys';
   *
   * SymbolicIndices.fromJSON({ text: 'h,0,l', dimension: 3 }).toString(); // => 'h,0,l'
   * ```
   */
  static fromJSON(json: unknown): SymbolicIndices {
    const { text, dimension } = jsonObject(
      json,
      'SymbolicIndices',
      '{ text, dimension }',
      'SymbolicIndices.fromJSON',
    );
    return symbolicOf(call(() => native.symbolic_indices_from_json(text, dimension)));
  }

  /**
   * The indices h, k, l (h, k of an edge); with hexagonal axes, i is
   * {@link SymbolicIndices.i}.
   *
   * @example
   * ```ts
   * import { SymbolicIndices } from 'symcrys';
   *
   * SymbolicIndices.parse('h,0,l', 3).indices().map(String); // => ['h', '0', 'l']
   * ```
   */
  indices(): readonly SymbolicIndex[] {
    return Flat.read(call(() => native.symbolic_indices_indices(this.#text, this.#dimension)), (r) =>
      r.list((t) => formOf(readForm(t))),
    );
  }

  /**
   * Whether the indices have i: four (hkil), or three (hki) of an edge.
   *
   * @example
   * ```ts
   * import { SymbolicIndices } from 'symcrys';
   *
   * SymbolicIndices.parse('h,k,l', 3).hasI(); // => false
   * ```
   */
  hasI(): boolean {
    return call(() => native.symbolic_indices_has_i(this.#text, this.#dimension));
  }

  /**
   * The index i of hexagonal axes, `undefined` without it.
   *
   * @example
   * ```ts
   * import { SymbolicIndices } from 'symcrys';
   *
   * SymbolicIndices.parse('h,k,i,l', 3).i()?.toString(); // => '-h-k'
   * SymbolicIndices.parse('h,k,l', 3).i(); // => undefined
   * ```
   */
  i(): SymbolicIndex | undefined {
    return Flat.read(call(() => native.symbolic_indices_i(this.#text, this.#dimension)), (r) =>
      r.option((t) => formOf(readForm(t))),
    );
  }

  /**
   * The face (hkl), or the edge (hk), for the values h, k, l of an `Hkl` of the dimension of the
   * indices; not reduced.
   *
   * @throws TypeError where `values` is no `Hkl`; a `RangeError` for values of another dimension;
   * a {@link SymcrysError} of the kind `InvalidInput` where i is not −(h + k) with the values or
   * every index is zero, `Overflow` where an index is beyond ±(2⁵³ − 1).
   * @example
   * ```ts
   * import { Hkl, SymbolicIndices } from 'symcrys';
   *
   * SymbolicIndices.parse('h,0,l', 3).substitute(new Hkl(1, 2, 3)).toString(); // => '(103)'
   * ```
   */
  substitute(values: Hkl): Hkl {
    const v = instance(values, Hkl, 'values', 'SymbolicIndices.substitute');
    return given(
      Hkl,
      numbersOf(call(() => native.symbolic_indices_substitute(this.#text, this.#dimension, indicesInput(v.indices, 'the values', 'SymbolicIndices.substitute')))),
    );
  }

  /**
   * The JSON form, the text of the crate and the dimension, which
   * {@link SymbolicIndices.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { SymbolicIndices } from 'symcrys';
   *
   * JSON.stringify(SymbolicIndices.parse('h,k,i,l', 3)); // => '{"text":"h,k,i,l","dimension":3}'
   * ```
   */
  toJSON(): { text: string; dimension: number } {
    return { text: this.#text, dimension: this.#dimension };
  }

  /**
   * The text form, the indices separated by commas, i written `i` where it is −h−k, which
   * {@link SymbolicIndices.parse} reads.
   *
   * @example
   * ```ts
   * import { SymbolicIndices } from 'symcrys';
   *
   * SymbolicIndices.parse('h,k,-h-k,l', 3).toString(); // => 'h,k,i,l'
   * ```
   */
  toString(): string {
    return call(() => native.symbolic_indices_to_string(this.#text, this.#dimension));
  }

  /**
   * Whether the two are the same indices; indices of different dimensions never are.
   *
   * @throws TypeError where `other` is no `SymbolicIndices`.
   * @example
   * ```ts
   * import { SymbolicIndices } from 'symcrys';
   *
   * const a = SymbolicIndices.parse('h,k,i,l', 3);
   * a.equals(SymbolicIndices.parse('h,k,-h-k,l', 3)); // => true
   * ```
   */
  equals(other: SymbolicIndices): boolean {
    const o = instance(other, SymbolicIndices, 'other', 'SymbolicIndices.equals');
    return call(() =>
      native.symbolic_indices_equals(this.#text, this.#dimension, o.#text, o.#dimension),
    );
  }
}

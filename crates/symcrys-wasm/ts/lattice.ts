// Lattice bases and the parameters of cells (`crates/MAPPING.md`, the module `lattices`, and
// "Changes of coordinates"): `LatticeBasis`,
// `CellParameters`, `PlaneCellParameters` and `CellAngles`, immutable values that hold their data
// as plain values (rule Q), and the kinds of argument of the questions of directions and faces.
// Every value is made, read and answered by the crate.

import * as native from '../pkg/symcrys_wasm.js';
import { fields, options as optionsOf, rows } from './arguments.js';
import { call } from './errors.js';
import { Flat, Input } from './flat.js';
import type { Hkl, Uvw } from './indices.js';
import { operationsArgument } from './operations.js';
import type { PointOp } from './operations.js';
import type { Rational } from './rational.js';
import { GIVEN, given, instance, jsonObject } from './values.js';

/** The input of the rows `basis` of a basis, named `name`, an argument of `operation`. */
export function basisInput(basis: unknown, name: string, operation: string): Float64Array {
  return Input.of(operation, (w) => w.rows(basis, name, 'numbers'));
}

/** The input of the numbers `values`, named `name`, an argument of `operation`. */
function numbersInput(values: readonly number[], name: string, operation: string): Float64Array {
  return Input.of(operation, (w) => w.numbers(values, name));
}
import { directInput, reciprocalInput } from './vectors.js';

/** The parameters of a cell of space as the native module gives them. */
interface SpaceParameters {
  readonly a: number;
  readonly b: number;
  readonly c: number;
  readonly alpha: number;
  readonly beta: number;
  readonly gamma: number;
}

/** The parameters of a cell of the plane as the native module gives them. */
interface PlaneParameters {
  readonly a: number;
  readonly b: number;
  readonly gamma: number;
}

/** The angles of a cell as the native module gives them. */
interface AngleParameters {
  readonly alpha: number;
  readonly beta: number;
  readonly gamma: number;
}

/** The rows of a result of the crate, a matrix of numbers. */
function rowsOf(data: Float64Array): readonly (readonly number[])[] {
  return Flat.read(data, (r) => r.rows());
}

/** The numbers of a result of the crate, a list of numbers. */
function numbersOf(data: Float64Array): readonly number[] {
  return Flat.read(data, (r) => r.numbers());
}

/** The parameters of a cell of space of a result of the crate. */
function spaceOf(data: Float64Array): SpaceParameters {
  return Flat.read(data, (r) => {
    const [a, b, c, alpha, beta] = [r.number(), r.number(), r.number(), r.number(), r.number()];
    return { a, b, c, alpha, beta, gamma: r.number() };
  });
}

/** The parameters of a cell of the plane of a result of the crate. */
function planeOf(data: Float64Array): PlaneParameters {
  return Flat.read(data, (r) => {
    const [a, b] = [r.number(), r.number()];
    return { a, b, gamma: r.number() };
  });
}

/** The angles of a cell of a result of the crate. */
function anglesOf(data: Float64Array): AngleParameters {
  return Flat.read(data, (r) => {
    const [alpha, beta] = [r.number(), r.number()];
    return { alpha, beta, gamma: r.number() };
  });
}

/**
 * A vector of direct space by its coefficients in the basis a, b, c of a lattice (in the plane a,
 * b; on the line a): a lattice direction {@link Uvw}, or a vector, exact (an array of `Rational`s)
 * or in floating point (an array of numbers). The argument of {@link LatticeBasis.direction},
 * {@link LatticeBasis.angleBetweenDirections} and {@link CoordinateChange.direction}.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/trait.DirectVector.html | DirectVector} of
 * the crate.
 * @example
 * ```ts
 * import { LatticeBasis, Rational, Uvw } from 'symcrys';
 * import type { DirectVector } from 'symcrys';
 *
 * const cubic = new LatticeBasis([[2, 0, 0], [0, 2, 0], [0, 0, 2]]);
 * const half = new Rational(1, 2);
 * const kinds: DirectVector[] = [new Uvw(1, 0, 0), [half, Rational.ZERO, Rational.ZERO], [0.5, 0, 0]];
 * kinds.map((u) => cubic.direction(u)); // => [[1, 0, 0], [1, 0, 0], [1, 0, 0]]
 * ```
 */
export type DirectVector = Uvw | readonly Rational[] | readonly number[];

/**
 * A vector of reciprocal space by its coefficients in the reciprocal basis a*, b*, c* of a
 * lattice: the Miller indices of a face {@link Hkl}, or a vector, exact (an array of `Rational`s)
 * or in floating point (an array of numbers). The argument of {@link LatticeBasis.faceNormal},
 * {@link LatticeBasis.angleBetweenFaces} and {@link CoordinateChange.face}.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/trait.ReciprocalVector.html |
 * ReciprocalVector} of the crate.
 * @example
 * ```ts
 * import { Hkl, LatticeBasis } from 'symcrys';
 * import type { ReciprocalVector } from 'symcrys';
 *
 * const cubic = new LatticeBasis([[2, 0, 0], [0, 2, 0], [0, 0, 2]]);
 * const kinds: ReciprocalVector[] = [new Hkl(0, 0, 1), [0, 0, 3]];
 * kinds.map((h) => cubic.faceNormal(h)); // => [[0, 0, 1], [0, 0, 1]]
 * ```
 */
export type ReciprocalVector = Hkl | readonly Rational[] | readonly number[];

/**
 * A lattice: a basis of one, two or three edge vectors, the columns of a Cartesian matrix, of
 * finite entries and not degenerate (the ratio of the determinant to the product of the edge
 * lengths above `tolerances.FLAT_CELL_RATIO`). Immutable; the dimension is the number of rows.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/struct.LatticeBasis.html |
 * LatticeBasis} of the crate.
 * @example
 * ```ts
 * import { LatticeBasis, Uvw } from 'symcrys';
 *
 * const cubic = new LatticeBasis([[2, 0, 0], [0, 2, 0], [0, 0, 2]]);
 * cubic.metric(); // => [[4, 0, 0], [0, 4, 0], [0, 0, 4]]
 * cubic.angleBetweenDirections(new Uvw(1, 1, 0), new Uvw(1, 0, 0)); // => 45
 * ```
 */
export class LatticeBasis {
  readonly #basis: readonly (readonly number[])[];

  /**
   * The lattice of the basis whose columns are the edge vectors.
   *
   * @throws TypeError where `basis` is no array of rows or an entry no number; a `RangeError` for
   * a matrix that is not square of 1, 2 or 3 rows; a {@link SymcrysError} of the kind `NotFinite`
   * for an entry that is not finite, `Singular` for a degenerate basis.
   * @example
   * ```ts
   * import { LatticeBasis } from 'symcrys';
   *
   * new LatticeBasis([[3, 0], [0, 4]]).basis(); // => [[3, 0], [0, 4]]
   * ```
   */
  constructor(basis: readonly (readonly number[])[]);
  constructor(...args: unknown[]) {
    const basis =
      args[0] === GIVEN
        ? (args[1] as readonly (readonly number[])[])
        : rowsOf(call(() => native.lattice_basis_new(basisInput(args[0], 'basis', 'LatticeBasis'))));
    this.#basis = rows(basis);
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link LatticeBasis.toJSON} writes, `{ basis }`, as the constructor reads
   * its argument.
   *
   * @throws TypeError where `json` is no object; the errors of the constructor.
   * @example
   * ```ts
   * import { LatticeBasis } from 'symcrys';
   *
   * LatticeBasis.fromJSON({ basis: [[1, 0], [0, 2]] }).basis(); // => [[1, 0], [0, 2]]
   * ```
   */
  static fromJSON(json: unknown): LatticeBasis {
    const operation = 'LatticeBasis.fromJSON';
    const { basis } = jsonObject(json, 'LatticeBasis', '{ basis }', operation);
    return given(LatticeBasis, rowsOf(call(() => native.lattice_basis_from_json(basisInput(basis, 'basis', operation)))));
  }

  /**
   * The basis, the edge vectors as columns.
   *
   * @example
   * ```ts
   * import { LatticeBasis } from 'symcrys';
   *
   * new LatticeBasis([[1, 0, 0], [0, 1, 0], [0, 0, 1]]).basis()[2]; // => [0, 0, 1]
   * ```
   */
  basis(): readonly (readonly number[])[] {
    return this.#basis;
  }

  /**
   * The metric tensor G = AᵀA, gᵢⱼ = aᵢ · aⱼ.
   *
   * @throws a {@link SymcrysError} of the kind `OutOfRange` for an entry beyond the range of
   * `number`.
   * @example
   * ```ts
   * import { LatticeBasis } from 'symcrys';
   *
   * new LatticeBasis([[2, 1, 0], [0, 3, 1], [0, 0, 4]]).metric(); // => [[4, 2, 0], [2, 10, 3], [0, 3, 17]]
   * ```
   */
  metric(): readonly (readonly number[])[] {
    return rowsOf(call(() => native.lattice_basis_metric(this.#input('LatticeBasis.metric'))));
  }

  /**
   * The reciprocal basis A⁻ᵀ, its edge vectors a*ⱼ as columns, with aᵢ · a*ⱼ = δᵢⱼ (no factor
   * 2π).
   *
   * @throws a {@link SymcrysError} of the kind `OutOfRange` for an entry beyond the range of
   * `number`.
   * @example
   * ```ts
   * import { LatticeBasis } from 'symcrys';
   *
   * new LatticeBasis([[2, 0], [0, 4]]).reciprocal(); // => [[0.5, 0], [0, 0.25]]
   * ```
   */
  reciprocal(): readonly (readonly number[])[] {
    return rowsOf(call(() => native.lattice_basis_reciprocal(this.#input('LatticeBasis.reciprocal'))));
  }

  /**
   * The Cartesian unit vector of a direction, A·uvw normalised: of a lattice direction, or of a
   * vector by its coefficients in the basis, exact or in floating point.
   *
   * @throws TypeError where `uvw` is no {@link DirectVector}; a `RangeError` for a vector of
   * another dimension; a {@link SymcrysError} of the kind `NotFinite` for a coefficient that is
   * not finite, `ZeroVector` for the zero vector.
   * @example
   * ```ts
   * import { LatticeBasis, Uvw } from 'symcrys';
   *
   * new LatticeBasis([[2, 0], [0, 2]]).direction(new Uvw(3, 4)); // => [0.6, 0.8]
   * ```
   */
  direction(uvw: DirectVector): readonly number[] {
    const operation = 'LatticeBasis.direction';
    const [kind, direction] = directInput(uvw, 'uvw', operation);
    return numbersOf(call(() => native.lattice_basis_direction(this.#input(operation), kind, direction)));
  }

  /**
   * The Cartesian unit normal of a face, A⁻ᵀ·hkl normalised: of the Miller indices of a face, or
   * of a vector by its coefficients in the reciprocal basis, exact or in floating point.
   *
   * @throws TypeError where `hkl` is no {@link ReciprocalVector}; a `RangeError` for a vector of
   * another dimension; a {@link SymcrysError} of the kind `NotFinite` for a coefficient that is
   * not finite, `ZeroVector` for the zero vector.
   * @example
   * ```ts
   * import { Hkl, LatticeBasis } from 'symcrys';
   *
   * new LatticeBasis([[1, 0], [0, 1]]).faceNormal(new Hkl(0, -1)); // => [0, -1]
   * ```
   */
  faceNormal(hkl: ReciprocalVector): readonly number[] {
    const operation = 'LatticeBasis.faceNormal';
    const [kind, face] = reciprocalInput(hkl, 'hkl', operation);
    return numbersOf(call(() => native.lattice_basis_face_normal(this.#input(operation), kind, face)));
  }

  /**
   * The angle in degrees between two directions, each a lattice direction or a vector by its
   * coefficients in the basis. Where the angle computed in floating point lies within a bound on
   * its rounding error from a multiple of 30° or 45° (0° and 180° included), it is that multiple,
   * exactly; no angle is moved by more than 3.7e-6 degrees. In a cell whose edges lie nearly on
   * one line or nearly in one plane, or with edges below about 1e-309, an angle may stay as
   * computed next to the multiple.
   *
   * @throws TypeError where `u` or `v` is no {@link DirectVector}; a `RangeError` for a vector of
   * another dimension; a {@link SymcrysError} of the kind `NotFinite` or `ZeroVector`.
   * @example
   * ```ts
   * import { CellParameters, Uvw } from 'symcrys';
   *
   * const hexagonal = new CellParameters({ a: 1, b: 1, c: 1, alpha: 90, beta: 90, gamma: 120 });
   * const lattice = hexagonal.latticeBasis();
   * lattice.angleBetweenDirections(new Uvw(1, 0, 0), new Uvw(0, 0, 1)); // => 90
   * lattice.angleBetweenDirections(new Uvw(1, 0, 0), new Uvw(0, 1, 0)); // => 120
   * ```
   */
  angleBetweenDirections(u: DirectVector, v: DirectVector): number {
    const operation = 'LatticeBasis.angleBetweenDirections';
    const [uKind, uInput] = directInput(u, 'u', operation);
    const [vKind, vInput] = directInput(v, 'v', operation);
    return call(() =>
      native.lattice_basis_angle_between_directions(this.#input(operation), uKind, uInput, vKind, vInput),
    );
  }

  /**
   * The angle in degrees between the normals of two faces, 180° minus the interior dihedral angle
   * of the faces: each the Miller indices of a face or a vector by its coefficients in the
   * reciprocal basis. A multiple of 30° or 45° within a bound on the rounding error of the angle
   * is that multiple, exactly, as for {@link LatticeBasis.angleBetweenDirections}.
   *
   * @throws TypeError where `h1` or `h2` is no {@link ReciprocalVector}; a `RangeError` for a
   * vector of another dimension; a {@link SymcrysError} of the kind `NotFinite` or `ZeroVector`.
   * @example
   * ```ts
   * import { CellParameters, Hkl } from 'symcrys';
   *
   * const hexagonal = new CellParameters({ a: 1, b: 1, c: 1, alpha: 90, beta: 90, gamma: 120 });
   * hexagonal.latticeBasis().angleBetweenFaces(new Hkl(1, 0, 0), new Hkl(0, 1, 0)); // => 60
   * ```
   */
  angleBetweenFaces(h1: ReciprocalVector, h2: ReciprocalVector): number {
    const operation = 'LatticeBasis.angleBetweenFaces';
    const [kind1, input1] = reciprocalInput(h1, 'h1', operation);
    const [kind2, input2] = reciprocalInput(h2, 'h2', operation);
    return call(() =>
      native.lattice_basis_angle_between_faces(this.#input(operation), kind1, input1, kind2, input2),
    );
  }

  /**
   * The 0-based indices of the point operations of a list in the Bravais group of the lattice,
   * Aut(L) = {W ∈ GL(ℤ) | WᵀGW = G} (ITA 2016 § 1.3.3.1, p. 29), within the tolerance, ascending:
   * the largest entry of |RᵀR − 1| for R = B·W·B⁻¹ below it, decided exactly for the numbers of
   * the basis. Each operation is asked by its linear part, with or without time reversal.
   *
   * @throws TypeError where an operation is no `SymOp` or the list mixes operations with and
   * without time reversal or holds an affine one; a `RangeError` for an operation of another
   * dimension; a {@link SymcrysError} of the kind `InvalidTolerance` for a tolerance that cannot
   * hold, `NotClosed` where two operations within the tolerance have a product of the list that
   * is not.
   * @example
   * ```ts
   * import { CrystalClass, LatticeBasis } from 'symcrys';
   *
   * // A tetragonal lattice keeps the 16 operations of 4/mmm of the 48 of m-3m.
   * const tetragonal = new LatticeBasis([[1, 0, 0], [0, 1, 0], [0, 0, 2]]);
   * tetragonal.operationsInBravaisGroup(CrystalClass.of('m-3m').standardSetting().operations()).length; // => 16
   * ```
   */
  operationsInBravaisGroup(
    operations: readonly PointOp[] | readonly PointOp<boolean>[],
    options?: { readonly tolerance?: number | undefined },
  ): readonly number[] {
    const operation = 'LatticeBasis.operationsInBravaisGroup';
    const input = operationsArgument(operations, 'the operations', operation);
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    return numbersOf(
      call(() => native.lattice_basis_operations_in_bravais_group(this.#input(operation), input, tolerance)),
    );
  }

  /**
   * The parameters of the cell, edge lengths and angles in degrees, independent of the
   * orientation and the handedness of the basis: {@link CellParameters} of space,
   * {@link PlaneCellParameters} of the plane. An angle within a bound on its rounding error from
   * a multiple of 30° or 45° is that multiple, exactly, as for
   * {@link LatticeBasis.angleBetweenDirections}.
   *
   * @throws a `RangeError` for a lattice of the line.
   * @example
   * ```ts
   * import { LatticeBasis } from 'symcrys';
   *
   * new LatticeBasis([[2, 0, 0], [0, 3, 0], [0, 0, 4]]).parameters().toJSON(); // => { a: 2, b: 3, c: 4, alpha: 90, beta: 90, gamma: 90 }
   * new LatticeBasis([[2, 0], [0, 3]]).parameters().toJSON(); // => { a: 2, b: 3, gamma: 90 }
   * ```
   */
  parameters(): CellParameters | PlaneCellParameters {
    // The crate gives the parameters of space for a basis of three rows, of the plane for two.
    const parameters = call(() => native.lattice_basis_parameters(this.#input('LatticeBasis.parameters')));
    return this.#basis.length === 3
      ? given(CellParameters, spaceOf(parameters))
      : given(PlaneCellParameters, planeOf(parameters));
  }

  /**
   * The JSON form, the basis, which {@link LatticeBasis.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LatticeBasis } from 'symcrys';
   *
   * JSON.stringify(new LatticeBasis([[1, 0], [0, 2]])); // => '{"basis":[[1,0],[0,2]]}'
   * ```
   */
  toJSON(): { basis: readonly (readonly number[])[] } {
    return { basis: this.#basis };
  }

  /**
   * Whether the two are the same lattice, of the same basis; lattices of different dimensions
   * never are.
   *
   * @throws TypeError where `other` is no `LatticeBasis`.
   * @example
   * ```ts
   * import { LatticeBasis } from 'symcrys';
   *
   * new LatticeBasis([[1, 0], [0, 1]]).equals(new LatticeBasis([[1, 0], [0, 1]])); // => true
   * ```
   */
  equals(other: LatticeBasis): boolean {
    const operation = 'LatticeBasis.equals';
    const o = instance(other, LatticeBasis, 'other', operation);
    return call(() =>
      native.lattice_basis_equals(this.#input(operation), basisInput(o.#basis, 'the other basis', operation)),
    );
  }

  /** The input of the basis, an argument of `operation`. */
  #input(operation: string): Float64Array {
    return basisInput(this.#basis, 'the basis', operation);
  }
}

/** The parameters of a cell of space as a caller passes them. */
interface SpaceFields {
  /** The length of a. */
  readonly a: number;
  /** The length of b. */
  readonly b: number;
  /** The length of c. */
  readonly c: number;
  /** The angle between b and c, in degrees. */
  readonly alpha: number;
  /** The angle between a and c, in degrees. */
  readonly beta: number;
  /** The angle between a and b, in degrees. */
  readonly gamma: number;
}

/**
 * The parameters of a cell of space: edge lengths and angles in degrees. Immutable.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/struct.CellParameters.html |
 * CellParameters} of the crate.
 * @example
 * ```ts
 * import { CellParameters } from 'symcrys';
 *
 * const cell = new CellParameters({ a: 1, b: 1, c: 1, alpha: 90, beta: 90, gamma: 120 });
 * cell.latticeBasis().basis()[0]; // => [1, -0.5, 0]
 * ```
 */
export class CellParameters {
  /**
   * The length of a.
   *
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * new CellParameters({ a: 3, b: 4, c: 5, alpha: 90, beta: 100, gamma: 90 }).a; // => 3
   * ```
   */
  readonly a: number;
  /**
   * The length of b.
   *
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * new CellParameters({ a: 3, b: 4, c: 5, alpha: 90, beta: 100, gamma: 90 }).b; // => 4
   * ```
   */
  readonly b: number;
  /**
   * The length of c.
   *
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * new CellParameters({ a: 3, b: 4, c: 5, alpha: 90, beta: 100, gamma: 90 }).c; // => 5
   * ```
   */
  readonly c: number;
  /**
   * The angle between b and c, in degrees.
   *
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * new CellParameters({ a: 3, b: 4, c: 5, alpha: 90, beta: 100, gamma: 90 }).alpha; // => 90
   * ```
   */
  readonly alpha: number;
  /**
   * The angle between a and c, in degrees.
   *
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * new CellParameters({ a: 3, b: 4, c: 5, alpha: 90, beta: 100, gamma: 90 }).beta; // => 100
   * ```
   */
  readonly beta: number;
  /**
   * The angle between a and b, in degrees.
   *
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * new CellParameters({ a: 3, b: 4, c: 5, alpha: 90, beta: 100, gamma: 90 }).gamma; // => 90
   * ```
   */
  readonly gamma: number;

  /**
   * The parameters of the cell, numbers; whether they give a cell {@link
   * CellParameters.latticeBasis} decides.
   *
   * @throws TypeError where `parameters` is no object or a parameter no number; a `RangeError`
   * for a parameter that is not finite, which a JSON form cannot hold.
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * new CellParameters({ a: 5, b: 5, c: 5, alpha: 60, beta: 60, gamma: 60 }).alpha; // => 60
   * ```
   */
  constructor(parameters: {
    readonly a: number;
    readonly b: number;
    readonly c: number;
    readonly alpha: number;
    readonly beta: number;
    readonly gamma: number;
  });
  constructor(...args: unknown[]) {
    let p: SpaceParameters;
    if (args[0] === GIVEN) {
      p = args[1] as SpaceParameters;
    } else {
      const q = fields<SpaceFields>(args[0], 'the parameters', 'CellParameters');
      p = spaceOf(call(() => native.cell_parameters_new(q.a, q.b, q.c, q.alpha, q.beta, q.gamma)));
    }
    this.a = p.a;
    this.b = p.b;
    this.c = p.c;
    this.alpha = p.alpha;
    this.beta = p.beta;
    this.gamma = p.gamma;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link CellParameters.toJSON} writes, `{ a, b, c, alpha, beta,
   * gamma }`, as the constructor reads its argument.
   *
   * @throws TypeError where `json` is no object or a parameter no number; a `RangeError` for a
   * parameter that is not finite.
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * const cell = new CellParameters({ a: 3, b: 4, c: 5, alpha: 90, beta: 100, gamma: 90 });
   * CellParameters.fromJSON(JSON.parse(JSON.stringify(cell))).equals(cell); // => true
   * ```
   */
  static fromJSON(json: unknown): CellParameters {
    const { a, b, c, alpha, beta, gamma } = jsonObject(
      json,
      'CellParameters',
      '{ a, b, c, alpha, beta, gamma }',
      'CellParameters.fromJSON',
    );
    return given(
      CellParameters,
      spaceOf(call(() => native.cell_parameters_from_json(a, b, c, alpha, beta, gamma))),
    );
  }

  /**
   * The lattice basis of the cell in the Cartesian frame of the crate: a along x, b in the xy plane
   * (y > 0), c towards +z, so that z ∥ c* (ITC Vol. B, 3rd ed. (2008), § 1.1.5.2, Eqs.
   * (1.1.5.12)–(1.1.5.14), p. 8, with x = e₁, y = −e₃, z = e₂).
   *
   * @throws a {@link SymcrysError} of the kind `InvalidInput` for an edge length that is not
   * positive or angles that give no cell,
   * `OutOfRange` for an entry or an edge length of the basis beyond the range of `number`,
   * `Singular` for a basis that `new LatticeBasis` refuses as degenerate, which angles can give near
   * the bound, or farther inside it where an entry of the basis is subnormal, wherever the
   * rounding of the entries makes the basis flatter than the angles.
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * const cell = new CellParameters({ a: 1, b: 1, c: 1, alpha: 90, beta: 90, gamma: 120 });
   * cell.latticeBasis().basis(); // => [[1, -0.5, 0], [0, Math.sqrt(3) / 2, 0], [0, 0, 1]]
   * ```
   */
  latticeBasis(): LatticeBasis {
    return given(
      LatticeBasis,
      rowsOf(
        call(() =>
          native.cell_parameters_lattice_basis(this.a, this.b, this.c, this.alpha, this.beta, this.gamma),
        ),
      ),
    );
  }

  /**
   * The angles of the cell.
   *
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * new CellParameters({ a: 3, b: 4, c: 5, alpha: 90, beta: 100, gamma: 90 }).angles().beta; // => 100
   * ```
   */
  angles(): CellAngles {
    return given(
      CellAngles,
      anglesOf(
        call(() =>
          native.cell_parameters_angles(this.a, this.b, this.c, this.alpha, this.beta, this.gamma),
        ),
      ),
    );
  }

  /**
   * The JSON form, the parameters, which {@link CellParameters.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * JSON.stringify(new CellParameters({ a: 3, b: 4, c: 5, alpha: 90, beta: 100, gamma: 90 })); // => '{"a":3,"b":4,"c":5,"alpha":90,"beta":100,"gamma":90}'
   * ```
   */
  toJSON(): { a: number; b: number; c: number; alpha: number; beta: number; gamma: number } {
    const { a, b, c, alpha, beta, gamma } = this;
    return { a, b, c, alpha, beta, gamma };
  }

  /**
   * Whether the two are the same parameters, number by number.
   *
   * @throws TypeError where `other` is no `CellParameters`.
   * @example
   * ```ts
   * import { CellParameters } from 'symcrys';
   *
   * const cell = new CellParameters({ a: 3, b: 4, c: 5, alpha: 90, beta: 100, gamma: 90 });
   * cell.equals(new CellParameters({ ...cell.toJSON(), beta: 90 })); // => false
   * ```
   */
  equals(other: CellParameters): boolean {
    const operation = 'CellParameters.equals';
    const o = instance(other, CellParameters, 'other', operation);
    return call(() =>
      native.cell_parameters_equals(
        numbersInput([this.a, this.b, this.c, this.alpha, this.beta, this.gamma], 'the parameters', operation),
        numbersInput([o.a, o.b, o.c, o.alpha, o.beta, o.gamma], 'the other parameters', operation),
      ),
    );
  }
}

/** The parameters of a cell of the plane as a caller passes them. */
interface PlaneFields {
  /** The length of a. */
  readonly a: number;
  /** The length of b. */
  readonly b: number;
  /** The angle between a and b, in degrees. */
  readonly gamma: number;
}

/**
 * The parameters of a cell of the plane: edge lengths and the angle in degrees. Immutable.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/struct.PlaneCellParameters.html |
 * PlaneCellParameters} of the crate.
 * @example
 * ```ts
 * import { PlaneCellParameters } from 'symcrys';
 *
 * new PlaneCellParameters({ a: 2, b: 3, gamma: 90 }).latticeBasis().basis(); // => [[2, 0], [0, 3]]
 * ```
 */
export class PlaneCellParameters {
  /**
   * The length of a.
   *
   * @example
   * ```ts
   * import { PlaneCellParameters } from 'symcrys';
   *
   * new PlaneCellParameters({ a: 2, b: 3, gamma: 100 }).a; // => 2
   * ```
   */
  readonly a: number;
  /**
   * The length of b.
   *
   * @example
   * ```ts
   * import { PlaneCellParameters } from 'symcrys';
   *
   * new PlaneCellParameters({ a: 2, b: 3, gamma: 100 }).b; // => 3
   * ```
   */
  readonly b: number;
  /**
   * The angle between a and b, in degrees.
   *
   * @example
   * ```ts
   * import { PlaneCellParameters } from 'symcrys';
   *
   * new PlaneCellParameters({ a: 2, b: 3, gamma: 100 }).gamma; // => 100
   * ```
   */
  readonly gamma: number;

  /**
   * The parameters of the cell of the plane, numbers; whether they give a cell
   * {@link PlaneCellParameters.latticeBasis} decides.
   *
   * @throws TypeError where `parameters` is no object or a parameter no number; a `RangeError`
   * for a parameter that is not finite, which a JSON form cannot hold.
   * @example
   * ```ts
   * import { PlaneCellParameters } from 'symcrys';
   *
   * new PlaneCellParameters({ a: 1, b: 1, gamma: 120 }).gamma; // => 120
   * ```
   */
  constructor(parameters: { readonly a: number; readonly b: number; readonly gamma: number });
  constructor(...args: unknown[]) {
    let p: PlaneParameters;
    if (args[0] === GIVEN) {
      p = args[1] as PlaneParameters;
    } else {
      const q = fields<PlaneFields>(args[0], 'the parameters', 'PlaneCellParameters');
      p = planeOf(call(() => native.plane_cell_parameters_new(q.a, q.b, q.gamma)));
    }
    this.a = p.a;
    this.b = p.b;
    this.gamma = p.gamma;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link PlaneCellParameters.toJSON} writes, `{ a, b, gamma }`, as
   * the constructor reads its argument.
   *
   * @throws TypeError where `json` is no object or a parameter no number; a `RangeError` for a
   * parameter that is not finite.
   * @example
   * ```ts
   * import { PlaneCellParameters } from 'symcrys';
   *
   * PlaneCellParameters.fromJSON({ a: 1, b: 1, gamma: 120 }).gamma; // => 120
   * ```
   */
  static fromJSON(json: unknown): PlaneCellParameters {
    const { a, b, gamma } = jsonObject(
      json,
      'PlaneCellParameters',
      '{ a, b, gamma }',
      'PlaneCellParameters.fromJSON',
    );
    return given(PlaneCellParameters, planeOf(call(() => native.plane_cell_parameters_from_json(a, b, gamma))));
  }

  /**
   * The lattice basis of the cell of the plane: a along x, b at the angle γ from it with y > 0, the
   * section z = 0 of the frame of a cell of space with α = β = 90°.
   *
   * @throws a {@link SymcrysError} of the kind `InvalidInput` for an edge length that is not
   * positive or an angle that gives no cell,
   * `OutOfRange` for an entry or an edge length of the basis beyond the range of `number`,
   * `Singular` for a basis that `new LatticeBasis` refuses as degenerate, which an angle can give
   * near the bound, or farther inside it where an entry of the basis is subnormal, wherever the
   * rounding of the entries makes the basis flatter than the angle.
   * @example
   * ```ts
   * import { PlaneCellParameters } from 'symcrys';
   *
   * new PlaneCellParameters({ a: 1, b: 1, gamma: 120 }).latticeBasis().basis(); // => [[1, -0.5], [0, Math.sqrt(3) / 2]]
   * ```
   */
  latticeBasis(): LatticeBasis {
    return given(
      LatticeBasis,
      rowsOf(call(() => native.plane_cell_parameters_lattice_basis(this.a, this.b, this.gamma))),
    );
  }

  /**
   * The JSON form, the parameters, which {@link PlaneCellParameters.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { PlaneCellParameters } from 'symcrys';
   *
   * JSON.stringify(new PlaneCellParameters({ a: 2, b: 3, gamma: 100 })); // => '{"a":2,"b":3,"gamma":100}'
   * ```
   */
  toJSON(): { a: number; b: number; gamma: number } {
    const { a, b, gamma } = this;
    return { a, b, gamma };
  }

  /**
   * Whether the two are the same parameters, number by number.
   *
   * @throws TypeError where `other` is no `PlaneCellParameters`.
   * @example
   * ```ts
   * import { PlaneCellParameters } from 'symcrys';
   *
   * const cell = new PlaneCellParameters({ a: 2, b: 3, gamma: 100 });
   * cell.equals(PlaneCellParameters.fromJSON(cell.toJSON())); // => true
   * ```
   */
  equals(other: PlaneCellParameters): boolean {
    const operation = 'PlaneCellParameters.equals';
    const o = instance(other, PlaneCellParameters, 'other', operation);
    return call(() =>
      native.plane_cell_parameters_equals(
        numbersInput([this.a, this.b, this.gamma], 'the parameters', operation),
        numbersInput([o.a, o.b, o.gamma], 'the other parameters', operation),
      ),
    );
  }
}

/** The angles of a cell as a caller passes them. */
interface AngleFields {
  /** The angle between b and c, in degrees. */
  readonly alpha: number;
  /** The angle between a and c, in degrees. */
  readonly beta: number;
  /** The angle between a and b, in degrees. */
  readonly gamma: number;
}

/**
 * The angles of a cell in degrees. Immutable.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/struct.CellAngles.html |
 * CellAngles} of the crate.
 * @example
 * ```ts
 * import { CellAngles } from 'symcrys';
 *
 * new CellAngles({ alpha: 90, beta: 90, gamma: 120 }).isCell(); // => true
 * new CellAngles({ alpha: 120, beta: 120, gamma: 120 }).isCell(); // => false
 * ```
 */
export class CellAngles {
  /**
   * The angle between b and c.
   *
   * @example
   * ```ts
   * import { CellAngles } from 'symcrys';
   *
   * new CellAngles({ alpha: 80, beta: 90, gamma: 100 }).alpha; // => 80
   * ```
   */
  readonly alpha: number;
  /**
   * The angle between a and c.
   *
   * @example
   * ```ts
   * import { CellAngles } from 'symcrys';
   *
   * new CellAngles({ alpha: 80, beta: 90, gamma: 100 }).beta; // => 90
   * ```
   */
  readonly beta: number;
  /**
   * The angle between a and b.
   *
   * @example
   * ```ts
   * import { CellAngles } from 'symcrys';
   *
   * new CellAngles({ alpha: 80, beta: 90, gamma: 100 }).gamma; // => 100
   * ```
   */
  readonly gamma: number;

  /**
   * The angles, numbers; whether they belong to a cell {@link CellAngles.isCell} decides.
   *
   * @throws TypeError where `angles` is no object or an angle no number; a `RangeError` for an
   * angle that is not finite, which a JSON form cannot hold.
   * @example
   * ```ts
   * import { CellAngles } from 'symcrys';
   *
   * new CellAngles({ alpha: 60, beta: 60, gamma: 60 }).gamma; // => 60
   * ```
   */
  constructor(angles: { readonly alpha: number; readonly beta: number; readonly gamma: number });
  constructor(...args: unknown[]) {
    let p: AngleParameters;
    if (args[0] === GIVEN) {
      p = args[1] as AngleParameters;
    } else {
      const q = fields<AngleFields>(args[0], 'the angles', 'CellAngles');
      p = anglesOf(call(() => native.cell_angles_new(q.alpha, q.beta, q.gamma)));
    }
    this.alpha = p.alpha;
    this.beta = p.beta;
    this.gamma = p.gamma;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link CellAngles.toJSON} writes, `{ alpha, beta, gamma }`, as the
   * constructor reads its argument.
   *
   * @throws TypeError where `json` is no object or an angle no number; a `RangeError` for an
   * angle that is not finite.
   * @example
   * ```ts
   * import { CellAngles } from 'symcrys';
   *
   * CellAngles.fromJSON({ alpha: 90, beta: 90, gamma: 90 }).isCell(); // => true
   * ```
   */
  static fromJSON(json: unknown): CellAngles {
    const { alpha, beta, gamma } = jsonObject(
      json,
      'CellAngles',
      '{ alpha, beta, gamma }',
      'CellAngles.fromJSON',
    );
    return given(CellAngles, anglesOf(call(() => native.cell_angles_from_json(alpha, beta, gamma))));
  }

  /**
   * Whether the angles belong to a cell: each between 0° and 180°, and the axes not in one plane
   * (V/(abc) above `tolerances.FLAT_CELL_RATIO`). The angles alone decide it: a cell whose angles
   * lie near the bound, or farther inside it where an entry of the basis is subnormal, can still be
   * refused by {@link CellParameters.latticeBasis}, where the rounding of the entries of the basis
   * makes it flatter than the angles and `new LatticeBasis` refuses it.
   *
   * @example
   * ```ts
   * import { CellAngles } from 'symcrys';
   *
   * new CellAngles({ alpha: 90, beta: 90, gamma: 180 }).isCell(); // => false
   * ```
   */
  isCell(): boolean {
    return call(() => native.cell_angles_is_cell(this.alpha, this.beta, this.gamma));
  }

  /**
   * The JSON form, the angles, which {@link CellAngles.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { CellAngles } from 'symcrys';
   *
   * JSON.stringify(new CellAngles({ alpha: 80, beta: 90, gamma: 100 })); // => '{"alpha":80,"beta":90,"gamma":100}'
   * ```
   */
  toJSON(): { alpha: number; beta: number; gamma: number } {
    const { alpha, beta, gamma } = this;
    return { alpha, beta, gamma };
  }

  /**
   * Whether the two are the same angles, number by number.
   *
   * @throws TypeError where `other` is no `CellAngles`.
   * @example
   * ```ts
   * import { CellAngles } from 'symcrys';
   *
   * new CellAngles({ alpha: 90, beta: 90, gamma: 90 }).equals(new CellAngles({ alpha: 90, beta: 90, gamma: 90 })); // => true
   * ```
   */
  equals(other: CellAngles): boolean {
    const operation = 'CellAngles.equals';
    const o = instance(other, CellAngles, 'other', operation);
    return call(() =>
      native.cell_angles_equals(
        numbersInput([this.alpha, this.beta, this.gamma], 'the angles', operation),
        numbersInput([o.alpha, o.beta, o.gamma], 'the other angles', operation),
      ),
    );
  }
}

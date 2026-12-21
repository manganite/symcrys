// The property tensors (`crates/MAPPING.md`, "Tensors"): the enumerations of rule E, unions of
// the names of the variants of the crate, generated from it (`scripts/members.mjs`), with their
// functions; the specifications `TensorSpec` and `MagneticTensorSpec`, immutable values of their
// fields, which they pass to the native module with each question; the form of a tensor under a
// group, `TensorForm`, a result that holds the data the crate gave; and `Tensor`, which the crate
// checks within a tolerance when it is made and which holds the crate's value in the WebAssembly
// module, released by the garbage collector (rule Q). Every answer is the crate's.

import * as native from '../pkg/symcrys_wasm.js';
import type { HeldOrthogonalMatrix, HeldTensor } from '../pkg/symcrys_wasm.js';
import { entriesOf, jsonInteger, jsonRows, options as optionsOf } from './arguments.js';
import { heldMatrixOf } from './cartesian.js';
import type { OrthogonalMatrix } from './cartesian.js';
import { call, within } from './errors.js';
import { Flat, Input } from './flat.js';
import * as members from './members.js';
import { GIVEN, describe, given, instance, jsonObject, sameNumbers } from './values.js';

/**
 * The behaviour of a tensor under an improper operation, by the name of its variant: a polar
 * tensor keeps its sign, an axial one changes it under det W = −1 (ITC Vol. D § 1.1.4.5.3,
 * p. 14).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.TensorKind.html | TensorKind} of the
 * crate.
 * @example
 * ```ts
 * import { TensorKind } from 'symcrys';
 *
 * const kind: TensorKind = 'Axial';
 * TensorKind.format(kind); // => 'axial'
 * ```
 */
export type TensorKind = 'Polar' | 'Axial';

/** The functions of {@link TensorKind}, each the crate's. */
export const TensorKind: {
  /**
   * The two kinds, polar and axial.
   *
   * @example
   * ```ts
   * import { TensorKind } from 'symcrys';
   *
   * TensorKind.ALL; // => ['Polar', 'Axial']
   * ```
   */
  readonly ALL: readonly TensorKind[];
  /**
   * The text form, the name in lower case, which {@link TensorKind.parse} reads.
   *
   * @throws TypeError where `x` is no `TensorKind`.
   * @example
   * ```ts
   * import { TensorKind } from 'symcrys';
   *
   * TensorKind.format('Polar'); // => 'polar'
   * ```
   */
  format(x: TensorKind): string;
  /**
   * The kind of its name.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { TensorKind } from 'symcrys';
   *
   * TensorKind.parse('axial'); // => 'Axial'
   * ```
   */
  parse(text: string): TensorKind;
} = Object.freeze({
  ALL: members.TensorKind,
  format: (x: TensorKind) => call(() => native.tensor_kind_format(x)),
  parse: (text: string) => call(() => native.tensor_kind_parse(text)) as TensorKind,
});

/**
 * The rank of a tensor, its number of indices, 0 to 4, by the name of its variant.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.TensorRank.html | TensorRank} of the
 * crate.
 * @example
 * ```ts
 * import { TensorRank } from 'symcrys';
 *
 * const rank: TensorRank = 'Three';
 * TensorRank.number(rank); // => 3
 * ```
 */
export type TensorRank = 'Zero' | 'One' | 'Two' | 'Three' | 'Four';

/** The functions and constants of {@link TensorRank}, each the crate's. */
export const TensorRank: {
  /**
   * The 5 ranks, in ascending order.
   *
   * @example
   * ```ts
   * import { TensorRank } from 'symcrys';
   *
   * TensorRank.ALL; // => ['Zero', 'One', 'Two', 'Three', 'Four']
   * ```
   */
  readonly ALL: readonly TensorRank[];
  /**
   * The number of indices.
   *
   * @throws TypeError where `x` is no `TensorRank`.
   * @example
   * ```ts
   * import { TensorRank } from 'symcrys';
   *
   * TensorRank.number('Four'); // => 4
   * ```
   */
  number(x: TensorRank): number;
  /**
   * The rank of a number of indices.
   *
   * @throws TypeError where `indices` is no integer; a `RangeError` for a negative number; a
   * {@link SymcrysError} of the kind `InvalidInput` for a number above 4.
   * @example
   * ```ts
   * import { TensorRank } from 'symcrys';
   *
   * TensorRank.from(2); // => 'Two'
   * ```
   */
  from(indices: number): TensorRank;
  /**
   * Compares two ranks by their numbers of indices: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `TensorRank`.
   * @example
   * ```ts
   * import { TensorRank } from 'symcrys';
   *
   * TensorRank.compare('Two', 'Four'); // => -1
   * ```
   */
  compare(a: TensorRank, b: TensorRank): -1 | 0 | 1;
} = Object.freeze({
  ALL: members.TensorRank,
  number: (x: TensorRank) => call(() => native.tensor_rank_number(x)),
  from: (indices: number) => call(() => native.tensor_rank_from(indices)) as TensorRank,
  compare: (a: TensorRank, b: TensorRank) => call(() => native.tensor_rank_compare(a, b)),
});

/**
 * The symmetry of a tensor under the permutation of its own indices, by the name of its variant:
 * general (none), a symmetric first or last pair (the piezoelectric tensor, d_ijk = d_ikj), totally
 * symmetric, antisymmetric (rank 2), symmetric pairs (rank 4), symmetric pairs that are also
 * exchangeable (the elastic tensors, c_ijkl = c_klij).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.IntrinsicSymmetry.html |
 * IntrinsicSymmetry} of the crate.
 * @example
 * ```ts
 * import { IntrinsicSymmetry } from 'symcrys';
 *
 * const elastic: IntrinsicSymmetry = 'SymmetricPairsExchangeable';
 * IntrinsicSymmetry.appliesAt(elastic, 'Four'); // => true
 * ```
 */
export type IntrinsicSymmetry =
  | 'General' | 'SymmetricFirstPair' | 'SymmetricLastPair' | 'TotallySymmetric' | 'Antisymmetric'
  | 'SymmetricPairs' | 'SymmetricPairsExchangeable';

/** The functions and constants of {@link IntrinsicSymmetry}, each the crate's. */
export const IntrinsicSymmetry: {
  /**
   * The 7 intrinsic symmetries, in the order of the crate.
   *
   * @example
   * ```ts
   * import { IntrinsicSymmetry } from 'symcrys';
   *
   * IntrinsicSymmetry.ALL.length; // => 7
   * ```
   */
  readonly ALL: readonly IntrinsicSymmetry[];
  /**
   * Whether the intrinsic symmetry applies at the rank: every rank for the general one, from rank
   * 2 for a symmetric pair or total symmetry, rank 2 for antisymmetry, rank 4 for symmetric pairs.
   *
   * @throws TypeError where `x` is no `IntrinsicSymmetry` or `rank` no `TensorRank`.
   * @example
   * ```ts
   * import { IntrinsicSymmetry } from 'symcrys';
   *
   * IntrinsicSymmetry.appliesAt('Antisymmetric', 'Three'); // => false
   * ```
   */
  appliesAt(x: IntrinsicSymmetry, rank: TensorRank): boolean;
  /**
   * The text form, which {@link IntrinsicSymmetry.parse} reads.
   *
   * @throws TypeError where `x` is no `IntrinsicSymmetry`.
   * @example
   * ```ts
   * import { IntrinsicSymmetry } from 'symcrys';
   *
   * IntrinsicSymmetry.format('SymmetricLastPair'); // => 'symmetric-last-pair'
   * ```
   */
  format(x: IntrinsicSymmetry): string;
  /**
   * The intrinsic symmetry of its text form.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { IntrinsicSymmetry } from 'symcrys';
   *
   * IntrinsicSymmetry.parse('totally-symmetric'); // => 'TotallySymmetric'
   * ```
   */
  parse(text: string): IntrinsicSymmetry;
} = Object.freeze({
  ALL: members.IntrinsicSymmetry,
  appliesAt: (x: IntrinsicSymmetry, rank: TensorRank) =>
    call(() => native.intrinsic_symmetry_applies_at(x, rank)),
  format: (x: IntrinsicSymmetry) => call(() => native.intrinsic_symmetry_format(x)),
  parse: (text: string) => call(() => native.intrinsic_symmetry_parse(text)) as IntrinsicSymmetry,
});

/**
 * The behaviour of a tensor under time reversal, by the name of its variant: a time-even tensor
 * keeps its sign, a time-odd one changes it under an operation combined with time reversal (ITC
 * Vol. D § 1.5.1.1, p. 106).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.TimeParity.html | TimeParity} of the
 * crate.
 * @example
 * ```ts
 * import { TimeParity } from 'symcrys';
 *
 * const parity: TimeParity = 'Odd';
 * TimeParity.format(parity); // => 'odd'
 * ```
 */
export type TimeParity = 'Even' | 'Odd';

/** The functions of {@link TimeParity}, each the crate's. */
export const TimeParity: {
  /**
   * The two parities, even and odd.
   *
   * @example
   * ```ts
   * import { TimeParity } from 'symcrys';
   *
   * TimeParity.ALL; // => ['Even', 'Odd']
   * ```
   */
  readonly ALL: readonly TimeParity[];
  /**
   * The text form, the name in lower case, which {@link TimeParity.parse} reads.
   *
   * @throws TypeError where `x` is no `TimeParity`.
   * @example
   * ```ts
   * import { TimeParity } from 'symcrys';
   *
   * TimeParity.format('Even'); // => 'even'
   * ```
   */
  format(x: TimeParity): string;
  /**
   * The time parity of its name.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { TimeParity } from 'symcrys';
   *
   * TimeParity.parse('odd'); // => 'Odd'
   * ```
   */
  parse(text: string): TimeParity;
} = Object.freeze({
  ALL: members.TimeParity,
  format: (x: TimeParity) => call(() => native.time_parity_format(x)),
  parse: (text: string) => call(() => native.time_parity_parse(text)) as TimeParity,
});

/**
 * A tensor property of a magnetic point group, by the name of its variant: the four of
 * {@link TensorProperty}, time-even, and the time-odd ferrotoroidic, ferromagnetic,
 * magnetoelectric and piezomagnetic properties (ITC Vol. D Chapter 1.5, pp. 106–140).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.MagneticTensorProperty.html |
 * MagneticTensorProperty} of the crate.
 * @example
 * ```ts
 * import { MagneticTensorProperty } from 'symcrys';
 *
 * // The magnetization: an axial vector, time-odd (ITC Vol. D § 1.5.1.1, p. 106).
 * const property: MagneticTensorProperty = 'Ferromagnetic';
 * MagneticTensorProperty.spec(property).timeParity(); // => 'Odd'
 * ```
 */
export type MagneticTensorProperty =
  | 'Pyroelectric' | 'Ferroaxial' | 'Gyrotropic' | 'Piezoelectric' | 'Ferrotoroidic'
  | 'Ferromagnetic' | 'Magnetoelectric' | 'Piezomagnetic';

/** The functions and constants of {@link MagneticTensorProperty}, each the crate's. */
export const MagneticTensorProperty: {
  /**
   * The 8 properties, in the order of the crate.
   *
   * @example
   * ```ts
   * import { MagneticTensorProperty } from 'symcrys';
   *
   * MagneticTensorProperty.ALL.slice(4); // => ['Ferrotoroidic', 'Ferromagnetic', 'Magnetoelectric', 'Piezomagnetic']
   * ```
   */
  readonly ALL: readonly MagneticTensorProperty[];
  /**
   * The factors of Voigt's notation of the property where the crate names them: one per
   * contracted pair; `undefined` for a property without them.
   *
   * @throws TypeError where `x` is no `MagneticTensorProperty`.
   * @example
   * ```ts
   * import { MagneticTensorProperty } from 'symcrys';
   *
   * // Λ_i4 = 2Λ_i23 (ITC Vol. D eq. (1.5.7.4), p. 134).
   * MagneticTensorProperty.voigtFactors('Piezomagnetic'); // => ['Two']
   * MagneticTensorProperty.voigtFactors('Ferromagnetic'); // => undefined
   * ```
   */
  voigtFactors(x: MagneticTensorProperty): readonly VoigtFactor[] | undefined;
  /**
   * The specification of the tensor of the property, with its time parity.
   *
   * @throws TypeError where `x` is no `MagneticTensorProperty`.
   * @example
   * ```ts
   * import { MagneticTensorProperty } from 'symcrys';
   *
   * // The magnetoelectric tensor α_ij: axial, of rank 2, time-odd (ITC Vol. D § 1.5.8.1, p. 140).
   * const spec = MagneticTensorProperty.spec('Magnetoelectric');
   * [spec.spec().rank(), spec.spec().kind(), spec.timeParity()]; // => ['Two', 'Axial', 'Odd']
   * ```
   */
  spec(x: MagneticTensorProperty): MagneticTensorSpec;
  /**
   * The text form, the name in lower case, which {@link MagneticTensorProperty.parse} reads.
   *
   * @throws TypeError where `x` is no `MagneticTensorProperty`.
   * @example
   * ```ts
   * import { MagneticTensorProperty } from 'symcrys';
   *
   * MagneticTensorProperty.format('Piezomagnetic'); // => 'piezomagnetic'
   * ```
   */
  format(x: MagneticTensorProperty): string;
  /**
   * The property of its name.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { MagneticTensorProperty } from 'symcrys';
   *
   * MagneticTensorProperty.parse('ferromagnetic'); // => 'Ferromagnetic'
   * ```
   */
  parse(text: string): MagneticTensorProperty;
} = Object.freeze({
  ALL: members.MagneticTensorProperty,
  voigtFactors: (x: MagneticTensorProperty) =>
    Flat.read(call(() => native.magnetic_tensor_property_voigt_factors(x)), (r) =>
      r.option((t) => t.list((u) => u.text() as VoigtFactor)),
    ),
  spec: (x: MagneticTensorProperty) => magneticSpecOf(call(() => native.magnetic_tensor_property_spec(x))),
  format: (x: MagneticTensorProperty) => call(() => native.magnetic_tensor_property_format(x)),
  parse: (text: string) =>
    call(() => native.magnetic_tensor_property_parse(text)) as MagneticTensorProperty,
});

/**
 * The factor of the components of a Voigt index 4, 5 or 6 of one index pair, by the name of its
 * variant: two where ITC defines the Voigt component as the sum of the two symmetric components
 * (the strain, the piezoelectric d, the compliances s), one where it is the component itself (the
 * stress, the piezoelectric e, the stiffnesses c, the susceptibility of second-harmonic
 * generation) (ITC Vol. D § 1.1.4.10, pp. 24–27).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.VoigtFactor.html | VoigtFactor} of the
 * crate.
 * @example
 * ```ts
 * import { VoigtFactor } from 'symcrys';
 *
 * const strain: VoigtFactor = 'Two';
 * VoigtFactor.factor(strain); // => 2
 * ```
 */
export type VoigtFactor = 'One' | 'Two';

/** The functions of {@link VoigtFactor}, each the crate's. */
export const VoigtFactor: {
  /**
   * The two factors, 1 and 2.
   *
   * @example
   * ```ts
   * import { VoigtFactor } from 'symcrys';
   *
   * VoigtFactor.ALL.map(VoigtFactor.factor); // => [1, 2]
   * ```
   */
  readonly ALL: readonly VoigtFactor[];
  /**
   * The factor as a number, 1 or 2.
   *
   * @throws TypeError where `x` is no `VoigtFactor`.
   * @example
   * ```ts
   * import { VoigtFactor } from 'symcrys';
   *
   * VoigtFactor.factor('One'); // => 1
   * ```
   */
  factor(x: VoigtFactor): number;
} = Object.freeze({
  ALL: members.VoigtFactor,
  factor: (x: VoigtFactor) => call(() => native.voigt_factor_factor(x)),
});

/** The fields of a specification as the crate gave them: its rank, kind and intrinsic symmetry. */
type SpecFields = readonly [TensorRank, TensorKind, IntrinsicSymmetry];

/** The specification of the fields the crate gave, the first three of `fields`: of a result of
 * the crate, and of the fields of a magnetic one. */
export function specOf(fields: readonly string[]): TensorSpec {
  return given(TensorSpec, Object.freeze(fields.slice(0, 3)) as unknown as SpecFields);
}

/** The magnetic specification of a result of the crate, its fields and its time parity. */
function magneticSpecOf(fields: readonly string[]): MagneticTensorSpec {
  return given(MagneticTensorSpec, specOf(fields), fields[3] as TimeParity);
}

/** The fields of a specification of the package, or of the specification of a magnetic one, and
 * the time parity of a magnetic one, as the native module reads them: a `TypeError` for a value
 * that is neither, the argument `name` of `operation`. */
export function specArgument(
  value: unknown,
  name: string,
  operation: string,
): [TensorRank, TensorKind, IntrinsicSymmetry, TimeParity | undefined] {
  if (value instanceof MagneticTensorSpec) {
    const spec = value.spec();
    return [spec.rank(), spec.kind(), spec.intrinsicSymmetry(), value.timeParity()];
  }
  if (value instanceof TensorSpec) return [value.rank(), value.kind(), value.intrinsicSymmetry(), undefined];
  throw new TypeError(
    `${operation}: ${name} must be an instance of TensorSpec or MagneticTensorSpec, not ${describe(value)}`,
  );
}

/**
 * The specification of a property tensor: its rank, its behaviour under improper operations and
 * the symmetry of its own indices, checked by the crate to apply at the rank. An immutable value,
 * compared with {@link TensorSpec.equals}.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.TensorSpec.html | TensorSpec} of the
 * crate.
 * @example
 * ```ts
 * import { CrystalClass, TensorSpec } from 'symcrys';
 *
 * // The elastic stiffness c_ijkl of m-3m has c11, c12 and c44 (ITC Vol. D § 1.1.4.10.6.7, p. 29).
 * const elastic = new TensorSpec('Four', 'Polar', 'SymmetricPairsExchangeable');
 * CrystalClass.of('m-3m').standardSetting().tensorForm(elastic).parameters().length; // => 3
 * ```
 */
export class TensorSpec {
  readonly #fields: SpecFields;

  /**
   * The specification of the rank, the kind and the intrinsic symmetry, which the crate checks.
   *
   * @throws TypeError where a field is no member of its type; a {@link SymcrysError} of the kind
   * `InvalidInput` for an intrinsic symmetry that does not apply at the rank.
   * @example
   * ```ts
   * import { TensorSpec } from 'symcrys';
   *
   * new TensorSpec('Three', 'Polar', 'SymmetricLastPair').rank(); // => 'Three'
   * ```
   */
  constructor(rank: TensorRank, kind: TensorKind, intrinsicSymmetry: IntrinsicSymmetry);
  constructor(...args: unknown[]) {
    this.#fields =
      args[0] === GIVEN
        ? (args[1] as SpecFields)
        : (Object.freeze(call(() => native.tensor_spec_new(args[0], args[1], args[2], false))) as unknown as SpecFields);
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link TensorSpec.toJSON} writes, `{ rank, kind, intrinsicSymmetry }`, and
   * makes the specification through the crate, as the constructor does.
   *
   * @throws TypeError where `json` is no object of the fields or a field no member of its type;
   * the errors of the constructor.
   * @example
   * ```ts
   * import { TensorSpec } from 'symcrys';
   *
   * const spec = new TensorSpec('Two', 'Axial', 'General');
   * TensorSpec.fromJSON(JSON.parse(JSON.stringify(spec))).equals(spec); // => true
   * ```
   */
  static fromJSON(json: unknown): TensorSpec {
    const fields = jsonObject(json, 'TensorSpec', '{ rank, kind, intrinsicSymmetry }', 'TensorSpec.fromJSON');
    return given(
      TensorSpec,
      Object.freeze(
        call(() => native.tensor_spec_new(fields['rank'], fields['kind'], fields['intrinsicSymmetry'], true)),
      ) as unknown as SpecFields,
    );
  }

  /**
   * The rank.
   *
   * @example
   * ```ts
   * import { TensorProperty } from 'symcrys';
   *
   * TensorProperty.spec('Gyrotropic').rank(); // => 'Two'
   * ```
   */
  rank(): TensorRank {
    return this.#fields[0];
  }

  /**
   * The behaviour under improper operations.
   *
   * @example
   * ```ts
   * import { TensorProperty } from 'symcrys';
   *
   * TensorProperty.spec('Ferroaxial').kind(); // => 'Axial'
   * ```
   */
  kind(): TensorKind {
    return this.#fields[1];
  }

  /**
   * The symmetry under the permutation of its own indices.
   *
   * @example
   * ```ts
   * import { TensorProperty } from 'symcrys';
   *
   * TensorProperty.spec('Piezoelectric').intrinsicSymmetry(); // => 'SymmetricLastPair'
   * ```
   */
  intrinsicSymmetry(): IntrinsicSymmetry {
    return this.#fields[2];
  }

  /**
   * The JSON form, its fields, which {@link TensorSpec.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { TensorProperty } from 'symcrys';
   *
   * JSON.stringify(TensorProperty.spec('Pyroelectric')); // => '{"rank":"One","kind":"Polar","intrinsicSymmetry":"General"}'
   * ```
   */
  toJSON(): { rank: TensorRank; kind: TensorKind; intrinsicSymmetry: IntrinsicSymmetry } {
    return { rank: this.rank(), kind: this.kind(), intrinsicSymmetry: this.intrinsicSymmetry() };
  }

  /**
   * Whether the two are the same specification, as the crate compares them.
   *
   * @throws TypeError where `other` is no `TensorSpec`.
   * @example
   * ```ts
   * import { TensorProperty, TensorSpec } from 'symcrys';
   *
   * TensorProperty.spec('Piezoelectric').equals(new TensorSpec('Three', 'Polar', 'SymmetricLastPair')); // => true
   * ```
   */
  equals(other: TensorSpec): boolean {
    const o = instance(other, TensorSpec, 'other', 'TensorSpec.equals');
    return call(() => native.tensor_spec_equals([...this.#fields], [...o.#fields]));
  }
}

/**
 * The specification of a property tensor of a magnetic point group: a {@link TensorSpec} and the
 * behaviour under time reversal, time-even or time-odd. An immutable value, compared with
 * {@link MagneticTensorSpec.equals}.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.MagneticTensorSpec.html |
 * MagneticTensorSpec} of the crate.
 * @example
 * ```ts
 * import { MagneticTensorProperty, MagneticTensorSpec, TensorSpec } from 'symcrys';
 *
 * // The magnetoelectric tensor α_ij: axial, of rank 2, time-odd (ITC Vol. D § 1.5.8.1, p. 140).
 * const alpha = new MagneticTensorSpec(new TensorSpec('Two', 'Axial', 'General'), 'Odd');
 * alpha.equals(MagneticTensorProperty.spec('Magnetoelectric')); // => true
 * ```
 */
export class MagneticTensorSpec {
  readonly #spec: TensorSpec;
  readonly #timeParity: TimeParity;

  /**
   * The specification with a time parity.
   *
   * @throws TypeError where `spec` is no `TensorSpec` or `timeParity` no `TimeParity`.
   * @example
   * ```ts
   * import { MagneticTensorSpec, TensorSpec } from 'symcrys';
   *
   * new MagneticTensorSpec(new TensorSpec('One', 'Axial', 'General'), 'Odd').timeParity(); // => 'Odd'
   * ```
   */
  constructor(spec: TensorSpec, timeParity: TimeParity);
  constructor(...args: unknown[]) {
    if (args[0] === GIVEN) {
      this.#spec = args[1] as TensorSpec;
      this.#timeParity = args[2] as TimeParity;
    } else {
      const spec = instance(args[0], TensorSpec, 'the specification', 'MagneticTensorSpec');
      const fields = call(() =>
        native.magnetic_tensor_spec_new(spec.rank(), spec.kind(), spec.intrinsicSymmetry(), args[1], false),
      );
      this.#spec = specOf(fields);
      this.#timeParity = fields[3] as TimeParity;
    }
    Object.freeze(this);
  }

  /**
   * The time-even specification of a specification.
   *
   * @throws TypeError where `spec` is no `TensorSpec`.
   * @example
   * ```ts
   * import { MagneticTensorSpec, TensorProperty } from 'symcrys';
   *
   * MagneticTensorSpec.from(TensorProperty.spec('Piezoelectric')).timeParity(); // => 'Even'
   * ```
   */
  static from(spec: TensorSpec): MagneticTensorSpec {
    const s = instance(spec, TensorSpec, 'the specification', 'MagneticTensorSpec.from');
    return magneticSpecOf(call(() => native.magnetic_tensor_spec_from(s.rank(), s.kind(), s.intrinsicSymmetry())));
  }

  /**
   * Reads the JSON form that {@link MagneticTensorSpec.toJSON} writes, `{ spec, timeParity }`,
   * the specification as its JSON form, and makes it through the crate.
   *
   * @throws TypeError where `json` is no object of the fields or the time parity no member of
   * `TimeParity`; the errors of {@link TensorSpec.fromJSON} for the specification.
   * @example
   * ```ts
   * import { MagneticTensorProperty, MagneticTensorSpec } from 'symcrys';
   *
   * const spec = MagneticTensorProperty.spec('Piezomagnetic');
   * MagneticTensorSpec.fromJSON(JSON.parse(JSON.stringify(spec))).equals(spec); // => true
   * ```
   */
  static fromJSON(json: unknown): MagneticTensorSpec {
    const operation = 'MagneticTensorSpec.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(json, 'MagneticTensorSpec', '{ spec, timeParity }', operation);
      // The specification by its own reader, whose errors name this one (`within`).
      const spec = TensorSpec.fromJSON(fields['spec']);
      return magneticSpecOf(
        call(() =>
          native.magnetic_tensor_spec_new(spec.rank(), spec.kind(), spec.intrinsicSymmetry(), fields['timeParity'], true),
        ),
      );
    });
  }

  /**
   * The specification without the time parity.
   *
   * @example
   * ```ts
   * import { MagneticTensorProperty } from 'symcrys';
   *
   * MagneticTensorProperty.spec('Ferromagnetic').spec().kind(); // => 'Axial'
   * ```
   */
  spec(): TensorSpec {
    return this.#spec;
  }

  /**
   * The behaviour under time reversal.
   *
   * @example
   * ```ts
   * import { MagneticTensorProperty } from 'symcrys';
   *
   * MagneticTensorProperty.spec('Ferrotoroidic').timeParity(); // => 'Odd'
   * ```
   */
  timeParity(): TimeParity {
    return this.#timeParity;
  }

  /**
   * The JSON form, the specification as its JSON form and the time parity, which
   * {@link MagneticTensorSpec.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { MagneticTensorProperty } from 'symcrys';
   *
   * JSON.stringify(MagneticTensorProperty.spec('Ferromagnetic')); // => '{"spec":{"rank":"One","kind":"Axial","intrinsicSymmetry":"General"},"timeParity":"Odd"}'
   * ```
   */
  toJSON(): { spec: TensorSpec; timeParity: TimeParity } {
    return { spec: this.#spec, timeParity: this.#timeParity };
  }

  /**
   * Whether the two are the same magnetic specification, as the crate compares them.
   *
   * @throws TypeError where `other` is no `MagneticTensorSpec`.
   * @example
   * ```ts
   * import { MagneticTensorProperty, MagneticTensorSpec, TensorProperty } from 'symcrys';
   *
   * MagneticTensorProperty.spec('Pyroelectric').equals(MagneticTensorSpec.from(TensorProperty.spec('Pyroelectric'))); // => true
   * ```
   */
  equals(other: MagneticTensorSpec): boolean {
    const o = instance(other, MagneticTensorSpec, 'other', 'MagneticTensorSpec.equals');
    return call(() =>
      native.magnetic_tensor_spec_equals(
        [this.#spec.rank(), this.#spec.kind(), this.#spec.intrinsicSymmetry(), this.#timeParity],
        [o.#spec.rank(), o.#spec.kind(), o.#spec.intrinsicSymmetry(), o.#timeParity],
      ),
    );
  }
}

/** The form of a tensor of a result of the crate: its rank, the rows of its basis, its
 * parameters and the rows of its relations. */
export function tensorFormOf(data: Float64Array): TensorForm {
  return Flat.read(data, (r) => {
    const rank = r.text() as TensorRank;
    const basis = r.rows();
    const parameters = r.rows();
    return given(TensorForm, rank, basis, parameters, r.rows());
  });
}

/** The rows `name` of finite numbers of a JSON form that `operation` reads (`jsonRows`), each
 * of `length` entries, one per component: a `RangeError` for another length. */
function componentRows(value: unknown, name: string, length: number, operation: string): readonly (readonly number[])[] {
  const all = jsonRows(value, name, operation);
  if (all.some((row) => row.length !== length)) {
    throw new RangeError(`${operation}: each row of ${name} has ${length} numbers, one per component`);
  }
  return all;
}

/**
 * The form of a property tensor under a point group of space: which Cartesian components it may
 * have and how they depend on each other. A component is named by its flat index in base 3, the
 * indices x, y, z being 0, 1, 2 and the first index the slowest; a form of rank n has 3ⁿ
 * components. A result that holds the data the crate gave, compared field by field.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.TensorForm.html | TensorForm} of the
 * crate.
 * @example
 * ```ts
 * import { CrystalClass, TensorProperty } from 'symcrys';
 *
 * // The piezoelectric tensor of -43m has d14 = d25 = d36 alone, the one parameter d_xyz
 * // (Yariv 1975, Table 16.1, pp. 410–411).
 * const form = CrystalClass.of('-43m').standardSetting().tensorForm(TensorProperty.spec('Piezoelectric'));
 * form.parameters(); // => [[0, 1, 2]]
 * form.relations().length; // => 26
 * ```
 */
export class TensorForm {
  readonly #rank: TensorRank;
  readonly #basis: readonly (readonly number[])[];
  readonly #parameters: readonly (readonly number[])[];
  readonly #relations: readonly (readonly number[])[];

  private constructor(
    token: typeof GIVEN,
    rank: TensorRank,
    basis: readonly (readonly number[])[],
    parameters: readonly (readonly number[])[],
    relations: readonly (readonly number[])[],
  ) {
    if (token !== GIVEN) {
      throw new TypeError('TensorForm: a form is computed by the crate, as tensorForm(spec) of a setting or a group');
    }
    this.#rank = rank;
    this.#basis = basis;
    this.#parameters = parameters;
    this.#relations = relations;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link TensorForm.toJSON} writes, `{ rank, basis, parameters,
   * relations }`.
   *
   * @throws TypeError where `json` is no object of the fields of their types; a `RangeError` for
   * parts the crate never gives together: rows of another length than the 3ⁿ components of the
   * rank, an entry that is not finite, a parameter that is no list of n indices from 0 to 2,
   * another number of parameters than rows of the basis, another number of relations than of the
   * components that are no parameter; a {@link SymcrysError} of the kind `Overflow` for an index
   * beyond 2⁵³ − 1.
   * @example
   * ```ts
   * import { CrystalClass, TensorForm, TensorProperty } from 'symcrys';
   *
   * const form = CrystalClass.of('6mm').standardSetting().tensorForm(TensorProperty.spec('Pyroelectric'));
   * TensorForm.fromJSON(JSON.parse(JSON.stringify(form))).equals(form); // => true
   * ```
   */
  static fromJSON(json: unknown): TensorForm {
    const operation = 'TensorForm.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(json, 'TensorForm', '{ rank, basis, parameters, relations }', operation);
      // The rank, read by its name in the native module, as every member is.
      const rank = call(() => native.tensor_rank_from_json(fields['rank'])) as TensorRank;
      const n = TensorRank.number(rank);
      const count = 3 ** n;
      const basis = componentRows(fields['basis'], 'basis', count, operation);
      const listed = fields['parameters'];
      if (!Array.isArray(listed)) {
        throw new TypeError(`${operation}: parameters must be an array of lists of indices, not ${describe(listed)}`);
      }
      const parameters = Object.freeze(
        entriesOf(listed).map((p, k) => {
          if (!Array.isArray(p)) {
            throw new TypeError(`${operation}: parameter ${k} must be an array of indices, not ${describe(p)}`);
          }
          const indices = entriesOf(p).map((x, i) => jsonInteger(x, `index ${i} of parameter ${k}`, operation, 0));
          if (indices.length !== n || indices.some((i) => i > 2)) {
            throw new RangeError(`${operation}: parameter ${k} has ${n} indices, each 0, 1 or 2`);
          }
          return Object.freeze(indices);
        }),
      );
      if (parameters.length !== basis.length) {
        throw new RangeError(`${operation}: the basis has one row per parameter`);
      }
      const relations = componentRows(fields['relations'], 'relations', count, operation);
      if (relations.length !== count - parameters.length) {
        throw new RangeError(`${operation}: there is one relation per component that is no parameter`);
      }
      return given(TensorForm, rank as TensorRank, basis, parameters, relations);
    });
  }

  /**
   * The rank.
   *
   * @example
   * ```ts
   * import { CrystalClass, TensorProperty } from 'symcrys';
   *
   * CrystalClass.of('1').standardSetting().tensorForm(TensorProperty.spec('Gyrotropic')).rank(); // => 'Two'
   * ```
   */
  rank(): TensorRank {
    return this.#rank;
  }

  /**
   * The allowed tensors as the span of rows of the 3ⁿ components in reduced row echelon form: one
   * row per free parameter, 1 at its own component and 0 at the components of the others. Every
   * allowed tensor is the sum of `p[k]·basis[k]`, `p[k]` its component at `parameters[k]`. Empty
   * where the tensor vanishes.
   *
   * @example
   * ```ts
   * import { CrystalClass, TensorProperty } from 'symcrys';
   *
   * // 6mm allows a pyroelectric vector along the sixfold axis z (ITA 2016 Table 3.2.2.1, p. 738).
   * CrystalClass.of('6mm').standardSetting().tensorForm(TensorProperty.spec('Pyroelectric')).basis(); // => [[0, 0, 1]]
   * ```
   */
  basis(): readonly (readonly number[])[] {
    return this.#basis;
  }

  /**
   * The free parameters as lists of indices (`[0, 1, 1]` for xyy), one per row of the basis: each
   * the lowest component independent of those before it.
   *
   * @example
   * ```ts
   * import { CrystalClass, TensorProperty } from 'symcrys';
   *
   * CrystalClass.of('6mm').standardSetting().tensorForm(TensorProperty.spec('Pyroelectric')).parameters(); // => [[2]]
   * ```
   */
  parameters(): readonly (readonly number[])[] {
    return this.#parameters;
  }

  /**
   * One row r per component c that is not a parameter, ascending, with the sum of `r[j]·t[j]`
   * zero for every allowed tensor t: a row with a single 1 says that the component vanishes.
   *
   * @example
   * ```ts
   * import { CrystalClass, TensorProperty } from 'symcrys';
   *
   * // The components x and y of a pyroelectric vector of 6mm vanish.
   * CrystalClass.of('6mm').standardSetting().tensorForm(TensorProperty.spec('Pyroelectric')).relations(); // => [[1, 0, 0], [0, 1, 0]]
   * ```
   */
  relations(): readonly (readonly number[])[] {
    return this.#relations;
  }

  /**
   * The JSON form: its fields, which {@link TensorForm.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { CrystalClass, TensorProperty } from 'symcrys';
   *
   * JSON.stringify(CrystalClass.of('m-3m').standardSetting().tensorForm(TensorProperty.spec('Pyroelectric'))); // => '{"rank":"One","basis":[],"parameters":[],"relations":[[1,0,0],[0,1,0],[0,0,1]]}'
   * ```
   */
  toJSON(): {
    rank: TensorRank;
    basis: readonly (readonly number[])[];
    parameters: readonly (readonly number[])[];
    relations: readonly (readonly number[])[];
  } {
    return { rank: this.#rank, basis: this.#basis, parameters: this.#parameters, relations: this.#relations };
  }

  /**
   * Whether the two are the same form, field by field.
   *
   * @throws TypeError where `other` is no `TensorForm`.
   * @example
   * ```ts
   * import { CrystalClass, TensorProperty } from 'symcrys';
   *
   * const spec = TensorProperty.spec('Piezoelectric');
   * const a = CrystalClass.of('-43m').standardSetting().tensorForm(spec);
   * a.equals(CrystalClass.of('23').standardSetting().tensorForm(spec)); // => true
   * a.equals(CrystalClass.of('432').standardSetting().tensorForm(spec)); // => false
   * ```
   */
  equals(other: TensorForm): boolean {
    const o = instance(other, TensorForm, 'other', 'TensorForm.equals');
    return (
      o.#rank === this.#rank &&
      sameNumbers(this.#basis, o.#basis) &&
      sameNumbers(this.#parameters, o.#parameters) &&
      sameNumbers(this.#relations, o.#relations)
    );
  }
}

/** The tensor the native module holds (`HeldTensor`), the result of a call of the crate, taken as
 * `unknown`, so that the declarations name no type of the native module. */
function tensorOf(held: unknown): Tensor {
  return given(Tensor, held as HeldTensor);
}

/** The array in Voigt's notation of a result of the crate: a vector, or the rows of a matrix. */
function voigtOf(data: Float64Array): readonly number[] | readonly (readonly number[])[] {
  return Flat.read(data, (r) => (r.boolean() ? r.rows() : r.numbers()));
}

/**
 * A property tensor of one, two or three dimensions with its components: a specification and its Nⁿ
 * Cartesian components, flat with the first index the slowest (`t_ijk` at `9i + 3j + k` in space).
 * The intrinsic symmetry of the specification is checked once when it is made, within the
 * tolerance; it holds the crate's value in the WebAssembly module, which the garbage collector
 * releases.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.Tensor.html | Tensor} of the crate.
 * @example
 * ```ts
 * import { OrthogonalMatrix, Tensor, TensorProperty } from 'symcrys';
 *
 * // A pyroelectric vector along x, turned by a quarter about z: along −y in the new frame.
 * const p = new Tensor(TensorProperty.spec('Pyroelectric'), [1, 0, 0]);
 * p.rotated(new OrthogonalMatrix([[0, 1, 0], [-1, 0, 0], [0, 0, 1]])).components(); // => [0, -1, 0]
 * ```
 */
export class Tensor {
  readonly #held: HeldTensor;

  /**
   * The tensor of the components, checked by the crate: Nⁿ finite numbers for rank n, with the
   * intrinsic symmetry of the specification within the tolerance, per component relative to the
   * largest. The dimension is that of the number of components, and an option where it does not
   * tell it: a tensor of rank 0 has one component in every dimension.
   *
   * @throws TypeError where `spec` is no `TensorSpec`, a component no number or an option of the
   * wrong type; a `RangeError` for a number of components of no dimension or a dimension that is
   * not 1, 2 or 3, and for a tensor of rank 0 without a dimension; a {@link SymcrysError} of the
   * kind `InvalidInput` for another number of components than that of the dimension given,
   * `NotFinite` for a component that is not finite, `InvalidTolerance` for a tolerance that
   * cannot hold, `NotIntrinsicallySymmetric` for components without the intrinsic symmetry.
   * @example
   * ```ts
   * import { Tensor, TensorSpec } from 'symcrys';
   *
   * // A symmetric tensor of rank 2 in the plane.
   * const t = new Tensor(new TensorSpec('Two', 'Polar', 'TotallySymmetric'), [1, 2, 2, 3]);
   * t.components(); // => [1, 2, 2, 3]
   * new Tensor(new TensorSpec('Zero', 'Polar', 'General'), [5], { dimension: 3 }).components(); // => [5]
   * ```
   */
  constructor(
    spec: TensorSpec,
    components: readonly number[],
    options?: { readonly dimension?: number | undefined; readonly tolerance?: number | undefined },
  );
  constructor(...args: unknown[]) {
    if (args[0] === GIVEN) {
      this.#held = args[1] as HeldTensor;
    } else {
      const operation = 'Tensor';
      const spec = instance(args[0], TensorSpec, 'the specification', operation);
      const { dimension, tolerance } = optionsOf(args[2] as { dimension?: unknown; tolerance?: unknown } | undefined, operation, [
        'dimension',
        'tolerance',
      ]);
      const components = Input.of(operation, (w) => w.numbers(args[1], 'the components'));
      this.#held = call(() =>
        native.tensor_new(spec.rank(), spec.kind(), spec.intrinsicSymmetry(), components, dimension, tolerance, false),
      );
    }
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link Tensor.toJSON} writes, `{ spec, components, dimension,
   * tolerance? }`, the data the tensor was made from, and makes it again, as the constructor does.
   *
   * @throws TypeError where `json` is no object of the fields of their types; the errors of
   * {@link TensorSpec.fromJSON} and of the constructor.
   * @example
   * ```ts
   * import { Tensor, TensorProperty } from 'symcrys';
   *
   * const t = new Tensor(TensorProperty.spec('Ferroaxial'), [0, 0, 1]);
   * Tensor.fromJSON(JSON.parse(JSON.stringify(t))).equals(t); // => true
   * ```
   */
  static fromJSON(json: unknown): Tensor {
    const operation = 'Tensor.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(json, 'Tensor', '{ spec, components, dimension, tolerance? }', operation);
      const spec = TensorSpec.fromJSON(fields['spec']);
      const components = Input.of(operation, (w) => w.numbers(fields['components'], 'the components'));
      return tensorOf(
        call(() =>
          native.tensor_new(
            spec.rank(),
            spec.kind(),
            spec.intrinsicSymmetry(),
            components,
            fields['dimension'],
            fields['tolerance'],
            true,
          ),
        ),
      );
    });
  }

  /**
   * The tensor of space of an array in Voigt's notation, which the specification contracts: 6
   * numbers at rank 2, a 3 × 6 or 6 × 3 matrix at rank 3 (symmetric in its last or first pair), a
   * 6 × 6 matrix at rank 4; each component of a Voigt index 4, 5 or 6 divided by the factor of its
   * pair, one factor per contracted pair (ITC Vol. D § 1.1.4.10, pp. 24–27). The tensor has the
   * intrinsic symmetry of the specification within the tolerance.
   *
   * @throws TypeError where `spec` is no `TensorSpec`, an entry no number, `factors` no array or
   * a factor no `VoigtFactor`; a `RangeError` for an array of no shape of the notation; a
   * {@link SymcrysError} of the kind `InvalidInput` for a specification the notation does not
   * contract, another number of factors or another shape than the specification gives,
   * `NotFinite` for an entry that is not finite, `InvalidTolerance` for a tolerance that cannot
   * hold, `NotIntrinsicallySymmetric` for an array that is no tensor of the specification.
   * @example
   * ```ts
   * import { Tensor, TensorProperty } from 'symcrys';
   *
   * // d14 = 1 of the piezoelectric d_iα, with d_iα = d_ijk + d_ikj: d_xyz = d_xzy = 1/2.
   * const d14 = [[0, 0, 0, 1, 0, 0], [0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0]];
   * const t = Tensor.readVoigt(TensorProperty.spec('Piezoelectric'), d14, ['Two']);
   * [t.components()[5], t.components()[7]]; // => [0.5, 0.5]
   * ```
   */
  static readVoigt(
    spec: TensorSpec,
    voigt: readonly number[] | readonly (readonly number[])[],
    factors: readonly VoigtFactor[],
    options?: { readonly tolerance?: number | undefined },
  ): Tensor {
    const operation = 'Tensor.readVoigt';
    const s = instance(spec, TensorSpec, 'the specification', operation);
    const { tolerance } = optionsOf(options, operation, ['tolerance']);
    const array = Input.of(operation, (w) => {
      // The shape of the notation: 6 numbers, or the rows of a matrix.
      const rows = Array.isArray(voigt) && Array.isArray(voigt[0]);
      w.boolean(rows, 'the shape of the array');
      if (rows) w.rows(voigt, "the array in Voigt's notation", 'numbers');
      else w.numbers(voigt, "the array in Voigt's notation");
    });
    return tensorOf(
      call(() => native.tensor_read_voigt(s.rank(), s.kind(), s.intrinsicSymmetry(), array, factors, tolerance)),
    );
  }

  /**
   * The specification.
   *
   * @example
   * ```ts
   * import { Tensor, TensorProperty } from 'symcrys';
   *
   * new Tensor(TensorProperty.spec('Pyroelectric'), [0, 0, 1]).spec().equals(TensorProperty.spec('Pyroelectric')); // => true
   * ```
   */
  spec(): TensorSpec {
    return specOf(this.#held.spec());
  }

  /**
   * The components, flat, the first index the slowest.
   *
   * @example
   * ```ts
   * import { Tensor, TensorSpec } from 'symcrys';
   *
   * new Tensor(new TensorSpec('One', 'Polar', 'General'), [3, 4]).components(); // => [3, 4]
   * ```
   */
  components(): readonly number[] {
    return Flat.read(call(() => this.#held.components()), (r) => r.numbers());
  }

  /**
   * The tensor in the frame of an orthogonal matrix R of its dimension, whose rows are the new
   * axes in the old frame: `t′_i… = f · Σ R_ia … t_a…`, f = det R for an axial tensor and 1 for a
   * polar one (ITC Vol. D § 1.1.3.2, eq. (1.1.3.2), p. 7; the sign of an axial tensor,
   * § 1.1.4.5.3.3, p. 14). The result has the intrinsic symmetry of its specification exactly:
   * the rotated components are projected onto it, each set of components that the symmetry
   * relates set to their mean, with their signs, and a component that it forbids to zero, so that
   * `new Tensor` and `Tensor.fromJSON` accept them again at every tolerance.
   *
   * @throws TypeError where `matrix` is no `OrthogonalMatrix`; a `RangeError` for a matrix of
   * another dimension; a {@link SymcrysError} of the kind `OutOfRange` for a component beyond
   * the range of numbers, or one that is not zero and underflows to zero.
   * @example
   * ```ts
   * import { OrthogonalMatrix, Tensor, TensorProperty } from 'symcrys';
   *
   * // A polar vector along z changes sign under the mirror normal to z, as an axial one does not.
   * const mirror = new OrthogonalMatrix([[1, 0, 0], [0, 1, 0], [0, 0, -1]]);
   * new Tensor(TensorProperty.spec('Ferroaxial'), [0, 0, 1]).rotated(mirror).components(); // => [0, 0, 1]
   * new Tensor(TensorProperty.spec('Pyroelectric'), [0, 0, 1]).rotated(mirror).components(); // => [0, 0, -1]
   * ```
   */
  rotated(matrix: OrthogonalMatrix): Tensor {
    return tensorOf(call(() => this.#held.rotated(heldMatrixOf(matrix, 'the matrix', 'Tensor.rotated') as HeldOrthogonalMatrix)));
  }

  /**
   * The tensor of space in Voigt's notation: a pair of indices ij that the notation contracts is
   * one index α (11 → 1, 22 → 2, 33 → 3, 23 → 4, 31 → 5, 12 → 6), and where α is 4, 5 or 6 the
   * component is that of the tensor multiplied by the factor given for the pair (ITC Vol. D
   * § 1.1.4.10, pp. 24–27; eq. (1.1.4.6), p. 24): 6 numbers at rank 2, the rows of a 3 × 6 or
   * 6 × 3 matrix at rank 3, of a 6 × 6 matrix at rank 4.
   *
   * @throws TypeError where a factor is no `VoigtFactor`; a `RangeError` for a tensor of another
   * dimension than 3; a {@link SymcrysError} of the kind `InvalidInput` for a specification the
   * notation does not contract or another number of factors than contracted pairs, `OutOfRange`
   * for a component beyond the range of numbers.
   * @example
   * ```ts
   * import { Tensor, TensorSpec } from 'symcrys';
   *
   * // The strain: S4 = 2S23 (ITC Vol. D § 1.1.4.10.2, p. 24).
   * const strain = new Tensor(new TensorSpec('Two', 'Polar', 'TotallySymmetric'), [1, 0, 0, 0, 2, 3, 0, 3, 4]);
   * strain.toVoigt(['Two']); // => [1, 2, 4, 6, 0, 0]
   * ```
   */
  toVoigt(factors: readonly VoigtFactor[]): readonly number[] | readonly (readonly number[])[] {
    return voigtOf(call(() => this.#held.to_voigt(factors)));
  }

  /**
   * The JSON form: the specification as its JSON form, the components, the dimension and the
   * tolerance the tensor was checked with, where one was given (that of the tensor it was rotated
   * from), which {@link Tensor.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { Tensor, TensorProperty } from 'symcrys';
   *
   * JSON.stringify(new Tensor(TensorProperty.spec('Pyroelectric'), [0, 0, 1])); // => '{"spec":{"rank":"One","kind":"Polar","intrinsicSymmetry":"General"},"components":[0,0,1],"dimension":3}'
   * ```
   */
  toJSON(): { spec: TensorSpec; components: readonly number[]; dimension: number; tolerance?: number } {
    const tolerance = this.#held.tolerance();
    const form = { spec: this.spec(), components: this.components(), dimension: this.#held.dimension() };
    return tolerance === undefined ? form : { ...form, tolerance };
  }

  /**
   * Whether the two are the same tensor, its specification and its components, as the crate
   * compares them; tensors of different dimensions never are.
   *
   * @throws TypeError where `other` is no `Tensor`.
   * @example
   * ```ts
   * import { Tensor, TensorProperty } from 'symcrys';
   *
   * const spec = TensorProperty.spec('Pyroelectric');
   * new Tensor(spec, [0, 0, 1]).equals(new Tensor(spec, [0, 0, 1])); // => true
   * new Tensor(spec, [0, 0, 1]).equals(new Tensor(spec, [0, 0, -1])); // => false
   * ```
   */
  equals(other: Tensor): boolean {
    const o = instance(other, Tensor, 'other', 'Tensor.equals');
    return this.#held.equals(o.#held);
  }
}

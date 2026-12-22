// The crystal forms of a point group (`crates/MAPPING.md`, "Crystal forms and indices"):
// `CrystalForm`, a result that holds the data the crate gave, compared field by field, each field
// as its own type compares (decision 22).

import { jsonAscending, jsonInteger, jsonLetter } from './arguments.js';
import * as native from '../pkg/symcrys_wasm.js';
import { call, within } from './errors.js';
import { Flat } from './flat.js';
import { SymbolicIndices, readSymbolic } from './indices.js';
import { GIVEN, describe, given, instance, jsonObject, sameNumbers } from './values.js';
import type { CrystalFormType, LineCrystalFormType, PlaneCrystalFormType } from './vocabulary.js';

// The layer's own name: a published declaration writes the type out (`crates/MAPPING.md`,
// decision 24).
/** The type of crystal form of any dimension. */
type AnyFormType = CrystalFormType | PlaneCrystalFormType | LineCrystalFormType;

/** The crystal forms of the parts the crate gave. */
export function formsOf(data: Float64Array): readonly CrystalForm<AnyFormType>[] {
  return Flat.read(data, (r) =>
    r.list((t) => {
      const letter = t.text();
      const multiplicity = t.number();
      const faceSymmetrySymbol = t.text();
      const faceSymmetryOperations = t.numbers();
      const isBasic = t.boolean();
      const formType = t.text();
      return given(
        CrystalForm,
        letter,
        multiplicity,
        faceSymmetrySymbol,
        faceSymmetryOperations,
        isBasic,
        formType,
        given(SymbolicIndices, readSymbolic(t)),
      ) as CrystalForm<AnyFormType>;
    }),
  );
}

/**
 * A crystal form of a point group: the set of faces equivalent to a face, its Wyckoff position by
 * its letter and multiplicity, the oriented face symmetry of the form, whether it is a basic form
 * of the position or a limiting one, its type, and its symbolic Miller indices (ITA 2016 Table
 * 3.2.3.2, pp. 745–769; in the plane edge forms, ITA 2016 Table 3.2.3.1, pp. 742–744). `F` is the
 * union of the types of its dimension: `CrystalFormType` in space, `PlaneCrystalFormType` in the
 * plane, `LineCrystalFormType` on the line. A result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.CrystalForm.html | CrystalForm} of
 * the crate.
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * const forms = CrystalClass.of('m-3m').standardSetting().crystalForms();
 * forms.map((f) => f.formType()).slice(0, 3); // => ['Hexaoctahedron', 'TetragonTrioctahedron', 'TrigonTrioctahedron']
 * ```
 */
export class CrystalForm<F> {
  readonly #letter: string;
  readonly #multiplicity: number;
  readonly #faceSymmetrySymbol: string;
  readonly #faceSymmetryOperations: readonly number[];
  readonly #isBasic: boolean;
  readonly #formType: F;
  readonly #millerIndices: SymbolicIndices;

  private constructor(
    token: typeof GIVEN,
    letter: string,
    multiplicity: number,
    faceSymmetrySymbol: string,
    faceSymmetryOperations: readonly number[],
    isBasic: boolean,
    formType: F,
    millerIndices: SymbolicIndices,
  ) {
    if (token !== GIVEN) {
      throw new TypeError('CrystalForm: the crystal forms are given by crystalForms() of a setting');
    }
    this.#letter = letter;
    this.#multiplicity = multiplicity;
    this.#faceSymmetrySymbol = faceSymmetrySymbol;
    this.#faceSymmetryOperations = faceSymmetryOperations;
    this.#isBasic = isBasic;
    this.#formType = formType;
    this.#millerIndices = millerIndices;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link CrystalForm.toJSON} writes, `{ letter, multiplicity,
   * faceSymmetrySymbol, faceSymmetryOperations, isBasic, formType, millerIndices }`, the Miller
   * indices as the JSON form of `SymbolicIndices`, whose dimension tells the union of its type.
   *
   * @throws TypeError where `json` is no object of the fields of their types, or the type is none
   * of the dimension of the indices; a `RangeError` for a letter that is not one character, a
   * multiplicity below 1, or operations of the face symmetry that are none or not ascending; a
   * {@link SymcrysError} of the kind `Overflow` for a multiplicity or an operation beyond
   * 2⁵³ − 1; the errors of {@link SymbolicIndices.fromJSON}.
   * @example
   * ```ts
   * import { CrystalForm, PlanePointGroup } from 'symcrys';
   *
   * const [form] = PlanePointGroup.of('4mm').standardSetting().crystalForms();
   * CrystalForm.fromJSON(JSON.parse(JSON.stringify(form))).equals(form!); // => true
   * ```
   */
  static fromJSON(
    json: unknown,
  ): CrystalForm<CrystalFormType | PlaneCrystalFormType | LineCrystalFormType> {
    const operation = 'CrystalForm.fromJSON';
    return within(operation, () => {
      const fields = jsonObject(
        json,
        'CrystalForm',
        '{ letter, multiplicity, faceSymmetrySymbol, faceSymmetryOperations, isBasic, formType, millerIndices }',
        operation,
      );
      const { faceSymmetrySymbol, isBasic } = fields;
      const letter = jsonLetter(fields['letter'], 'letter', operation);
      const multiplicity = jsonInteger(fields['multiplicity'], 'multiplicity', operation, 1);
      if (typeof faceSymmetrySymbol !== 'string') {
        throw new TypeError(`${operation}: faceSymmetrySymbol must be a string, not ${describe(faceSymmetrySymbol)}`);
      }
      const faceSymmetryOperations = jsonAscending(
        fields['faceSymmetryOperations'],
        'faceSymmetryOperations',
        operation,
      );
      if (faceSymmetryOperations.length === 0) {
        throw new RangeError(`${operation}: the face symmetry holds at least one operation`);
      }
      if (typeof isBasic !== 'boolean') {
        throw new TypeError(`${operation}: isBasic must be a boolean, not ${describe(isBasic)}`);
      }
      const millerIndices = SymbolicIndices.fromJSON(fields['millerIndices']);
      const { dimension } = millerIndices.toJSON();
      // The type of crystal form of the dimension, read by its name in the native module.
      const formType = call(() => native.crystal_form_type_from_json(fields['formType'], dimension)) as AnyFormType;
      return given(
        CrystalForm,
        letter,
        multiplicity,
        faceSymmetrySymbol,
        faceSymmetryOperations,
        isBasic,
        formType,
        millerIndices,
      ) as CrystalForm<AnyFormType>;
    });
  }

  /**
   * The Wyckoff letter of the position.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4/mmm').standardSetting().crystalForms().map((f) => f.letter()).join(''); // => 'gfedcba'
   * ```
   */
  letter(): string {
    return this.#letter;
  }

  /**
   * The multiplicity of the position, the number of faces (edges) of the form.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4/mmm').standardSetting().crystalForms().map((f) => f.multiplicity()); // => [16, 8, 8, 8, 4, 4, 2]
   * ```
   */
  multiplicity(): number {
    return this.#multiplicity;
  }

  /**
   * The symbol of the oriented face symmetry of the form, the group of the operations that
   * transform its first face (in the plane its first edge) onto itself (ITA 2016 § 3.2.1.2.2,
   * pp. 722–723): the oriented site-symmetry symbol of its Wyckoff position.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4/mmm').standardSetting().crystalForms().at(-1)?.faceSymmetrySymbol(); // => '4mm'
   * ```
   */
  faceSymmetrySymbol(): string {
    return this.#faceSymmetrySymbol;
  }

  /**
   * The face symmetry of the form: the indices, counted from 0, into the operations of the
   * setting of those that transform its first face (in the plane its first edge) onto itself for
   * every value of its indices, ascending (ITA 2016 § 3.2.1.2.2, pp. 722–723). Their number is
   * the order of the group over the multiplicity.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('mm2').standardSetting().crystalForms().at(-1)?.faceSymmetryOperations(); // => [0, 1, 2, 3]
   * ```
   */
  faceSymmetryOperations(): readonly number[] {
    return this.#faceSymmetryOperations;
  }

  /**
   * Whether the form is a basic form of the position, printed first; otherwise a limiting form
   * (ITA 2016 § 3.2.1.2.2, p. 723).
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * // The tetragonal scalenohedron of -42m and its limiting form, the ditetragonal prism.
   * CrystalClass.of('-42m').standardSetting().crystalForms().map((f) => f.isBasic()).slice(0, 2); // => [true, false]
   * ```
   */
  isBasic(): boolean {
    return this.#isBasic;
  }

  /**
   * The type of the form.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').standardSetting().crystalForms()[0]?.formType(); // => 'Pinacoid'
   * ```
   */
  formType(): F {
    return this.#formType;
  }

  /**
   * The symbolic Miller indices of the face of the form that ITA prints first.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4/mmm').standardSetting().crystalForms()[0]?.millerIndices().toString(); // => 'h,k,l'
   * ```
   */
  millerIndices(): SymbolicIndices {
    return this.#millerIndices;
  }

  /**
   * The JSON form, which {@link CrystalForm.fromJSON} reads.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * JSON.stringify(LinePointGroup.of('1').standardSetting().crystalForms()[0]); // => '{"letter":"a","multiplicity":1,"faceSymmetrySymbol":"1","faceSymmetryOperations":[0],"isBasic":true,"formType":"Pedion","millerIndices":{"text":"1","dimension":1}}'
   * ```
   */
  toJSON(): {
    letter: string;
    multiplicity: number;
    faceSymmetrySymbol: string;
    faceSymmetryOperations: readonly number[];
    isBasic: boolean;
    formType: F;
    millerIndices: SymbolicIndices;
  } {
    return {
      letter: this.#letter,
      multiplicity: this.#multiplicity,
      faceSymmetrySymbol: this.#faceSymmetrySymbol,
      faceSymmetryOperations: this.#faceSymmetryOperations,
      isBasic: this.#isBasic,
      formType: this.#formType,
      millerIndices: this.#millerIndices,
    };
  }

  /**
   * Whether the two are the same form, field by field.
   *
   * @throws TypeError where `other` is no `CrystalForm`.
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * const [a, b] = CrystalClass.of('mmm').standardSetting().crystalForms();
   * a?.equals(a); // => true
   * a?.equals(b!); // => false
   * ```
   */
  equals(other: CrystalForm<unknown>): boolean {
    const o = instance(other, CrystalForm, 'other', 'CrystalForm.equals') as CrystalForm<unknown>;
    return (
      o.#letter === this.#letter &&
      o.#multiplicity === this.#multiplicity &&
      o.#faceSymmetrySymbol === this.#faceSymmetrySymbol &&
      sameNumbers(o.#faceSymmetryOperations, this.#faceSymmetryOperations) &&
      o.#isBasic === this.#isBasic &&
      o.#formType === this.#formType &&
      o.#millerIndices.equals(this.#millerIndices)
    );
  }
}

// The crystal forms of a point group (`crates/MAPPING.md`, "Crystal forms and indices"):
// `CrystalForm`, a result that holds the data the crate gave, compared field by field, each field
// as its own type compares (decision 22).

import { instance, jsonInteger, jsonLetter, jsonObject } from './arguments.js';
import { within } from './errors.js';
import { Flat } from './flat.js';
import { SymbolicIndices, readSymbolic } from './indices.js';
import * as members from './members.js';
import { GIVEN, describe, given } from './values.js';
import type { CrystalFormType, LineCrystalFormType, PlaneCrystalFormType } from './vocabulary.js';

/** The kinds of crystal form of each dimension, by the names of their variants. */
const FORM_TYPES: Readonly<Record<number, readonly string[]>> = Object.freeze({
  1: members.LineCrystalFormType,
  2: members.PlaneCrystalFormType,
  3: members.CrystalFormType,
});

/** The kind of crystal form of any dimension. The layer's own name: a published declaration
 * writes the type out (`crates/MAPPING.md`, decision 24). */
type AnyFormType = CrystalFormType | PlaneCrystalFormType | LineCrystalFormType;

/** The crystal forms of the parts the crate gave. */
export function formsOf(data: Float64Array): CrystalForm<AnyFormType>[] {
  return Flat.read(data, (r) =>
    r.list((t) => {
      const letter = t.text();
      const multiplicity = t.number();
      const siteSymmetrySymbol = t.text();
      const isBasic = t.boolean();
      const formType = t.text();
      return given(
        CrystalForm,
        letter,
        multiplicity,
        siteSymmetrySymbol,
        isBasic,
        formType,
        given(SymbolicIndices, readSymbolic(t)),
      ) as CrystalForm<AnyFormType>;
    }),
  );
}

/**
 * A crystal form of a point group: the set of faces equivalent to a face, its Wyckoff position by
 * its letter, multiplicity and oriented site-symmetry symbol, whether it is a basic form of the
 * position or a limiting one, its kind, and its symbolic Miller indices (ITA 2016 Table 3.2.3.2,
 * pp. 745–769; in the plane edge forms, ITA 2016 Table 3.2.3.1, pp. 742–744). `F` is the type of
 * its kind: `CrystalFormType` in space, `PlaneCrystalFormType` in the plane,
 * `LineCrystalFormType` on the line. A result that holds the data the crate gave.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/struct.CrystalForm.html | CrystalForm} of
 * the crate.
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 *
 * const forms = CrystalClass.of('m-3m').defaultSetting().crystalForms();
 * forms.map((f) => f.formType()).slice(0, 3); // => ['Hexaoctahedron', 'TetragonTrioctahedron', 'TrigonTrioctahedron']
 * ```
 */
export class CrystalForm<F> {
  readonly #letter: string;
  readonly #multiplicity: number;
  readonly #siteSymmetrySymbol: string;
  readonly #isBasic: boolean;
  readonly #formType: F;
  readonly #millerIndices: SymbolicIndices;

  private constructor(
    token: typeof GIVEN,
    letter: string,
    multiplicity: number,
    siteSymmetrySymbol: string,
    isBasic: boolean,
    formType: F,
    millerIndices: SymbolicIndices,
  ) {
    if (token !== GIVEN) {
      throw new TypeError('CrystalForm: the crystal forms are given by crystalForms() of a setting');
    }
    this.#letter = letter;
    this.#multiplicity = multiplicity;
    this.#siteSymmetrySymbol = siteSymmetrySymbol;
    this.#isBasic = isBasic;
    this.#formType = formType;
    this.#millerIndices = millerIndices;
    Object.freeze(this);
  }

  /**
   * Reads the JSON form that {@link CrystalForm.toJSON} writes, `{ letter, multiplicity,
   * siteSymmetrySymbol, isBasic, formType, millerIndices }`, the Miller indices as the JSON form
   * of `SymbolicIndices`, whose dimension tells the type of the kind.
   *
   * @throws TypeError where `json` is no object of the fields of their types, or the kind is none
   * of the dimension of the indices; a `RangeError` for a letter of more than one character or a
   * multiplicity below 1; a {@link SymcrysError} of the kind `Overflow` for a multiplicity beyond
   * 2⁵³ − 1; the errors of {@link SymbolicIndices.fromJSON}.
   * @example
   * ```ts
   * import { CrystalForm, PlanePointGroup } from 'symcrys';
   *
   * const [form] = PlanePointGroup.of('4mm').defaultSetting().crystalForms();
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
        '{ letter, multiplicity, siteSymmetrySymbol, isBasic, formType, millerIndices }',
        operation,
      );
      const { siteSymmetrySymbol, isBasic, formType } = fields;
      const letter = jsonLetter(fields['letter'], 'letter', operation);
      const multiplicity = jsonInteger(fields['multiplicity'], 'multiplicity', operation, 1);
      if (typeof siteSymmetrySymbol !== 'string') {
        throw new TypeError(`${operation}: siteSymmetrySymbol must be a string, not ${describe(siteSymmetrySymbol)}`);
      }
      if (typeof isBasic !== 'boolean') {
        throw new TypeError(`${operation}: isBasic must be a boolean, not ${describe(isBasic)}`);
      }
      const millerIndices = SymbolicIndices.fromJSON(fields['millerIndices']);
      const { dimension } = millerIndices.toJSON();
      const kinds = FORM_TYPES[dimension] ?? [];
      if (typeof formType !== 'string' || !kinds.includes(formType)) {
        throw new TypeError(
          `${operation}: formType must be a kind of crystal form of dimension ${dimension}, ` +
            `one of ${kinds.join(', ')}, not ${describe(formType)}`,
        );
      }
      return given(
        CrystalForm,
        letter,
        multiplicity,
        siteSymmetrySymbol,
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
   * CrystalClass.of('4/mmm').defaultSetting().crystalForms().map((f) => f.letter()).join(''); // => 'gfedcba'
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
   * CrystalClass.of('4/mmm').defaultSetting().crystalForms().map((f) => f.multiplicity()); // => [16, 8, 8, 8, 4, 4, 2]
   * ```
   */
  multiplicity(): number {
    return this.#multiplicity;
  }

  /**
   * The oriented site-symmetry symbol of the position.
   *
   * @example
   * ```ts
   * import { CrystalClass } from 'symcrys';
   *
   * CrystalClass.of('4/mmm').defaultSetting().crystalForms().at(-1)?.siteSymmetrySymbol(); // => '4mm'
   * ```
   */
  siteSymmetrySymbol(): string {
    return this.#siteSymmetrySymbol;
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
   * CrystalClass.of('-42m').defaultSetting().crystalForms().map((f) => f.isBasic()).slice(0, 2); // => [true, false]
   * ```
   */
  isBasic(): boolean {
    return this.#isBasic;
  }

  /**
   * The kind of the form.
   *
   * @example
   * ```ts
   * import { LinePointGroup } from 'symcrys';
   *
   * LinePointGroup.of('m').defaultSetting().crystalForms()[0]?.formType(); // => 'Pinacoid'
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
   * CrystalClass.of('4/mmm').defaultSetting().crystalForms()[0]?.millerIndices().toString(); // => 'h,k,l'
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
   * JSON.stringify(LinePointGroup.of('1').defaultSetting().crystalForms()[0]); // => '{"letter":"a","multiplicity":1,"siteSymmetrySymbol":"1","isBasic":true,"formType":"Pedion","millerIndices":{"text":"1","dimension":1}}'
   * ```
   */
  toJSON(): {
    letter: string;
    multiplicity: number;
    siteSymmetrySymbol: string;
    isBasic: boolean;
    formType: F;
    millerIndices: SymbolicIndices;
  } {
    return {
      letter: this.#letter,
      multiplicity: this.#multiplicity,
      siteSymmetrySymbol: this.#siteSymmetrySymbol,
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
   * const [a, b] = CrystalClass.of('mmm').defaultSetting().crystalForms();
   * a?.equals(a); // => true
   * a?.equals(b!); // => false
   * ```
   */
  equals(other: CrystalForm<unknown>): boolean {
    const o = instance(other, CrystalForm, 'other', 'CrystalForm.equals') as CrystalForm<unknown>;
    return (
      o.#letter === this.#letter &&
      o.#multiplicity === this.#multiplicity &&
      o.#siteSymmetrySymbol === this.#siteSymmetrySymbol &&
      o.#isBasic === this.#isBasic &&
      o.#formType === this.#formType &&
      o.#millerIndices.equals(this.#millerIndices)
    );
  }
}

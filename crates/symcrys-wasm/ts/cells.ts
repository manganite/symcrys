// The vocabulary of lattices and cells (`crates/MAPPING.md`, the module `lattices`): the
// enumerations of rule E, unions of the names of the variants of the crate, generated from it
// (`scripts/members.mjs`), with their functions; the cells of rule D, unions told apart by `kind`;
// and the restrictions on the parameters of a cell. Every function is the crate's.

import * as native from '../pkg/symcrys_wasm.js';
import { CoordinateChange, readChange } from './change.js';
import { call } from './errors.js';
import { Flat } from './flat.js';
import type { CrystalClass, PlanePointGroup } from './keys.js';
import { crystalClassOf, planePointGroupOf } from './keys.js';
import * as members from './members.js';
import type { Rational } from './rational.js';
import { frozen } from './values.js';

/**
 * A parameter of a cell, an edge length or an angle, in the order of ITA 2016 Table 2.1.1.1
 * (p. 143), by the name of its variant; its text form is ITA's symbol, `a`, `b`, `c`, `α`, `β`,
 * `γ`.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.CellParameter.html |
 * CellParameter} of the crate.
 * @example
 * ```ts
 * import { CellParameter } from 'symcrys';
 *
 * const parameter: CellParameter = 'Gamma';
 * CellParameter.symbol(parameter); // => 'γ'
 * ```
 */
export type CellParameter = 'A' | 'B' | 'C' | 'Alpha' | 'Beta' | 'Gamma';

/** The functions of {@link CellParameter}, each the crate's. */
export const CellParameter: {
  /**
   * The six parameters of a cell, in the order of ITA 2016 Table 2.1.1.1 (p. 143), which
   * {@link CellParameter.compare} follows.
   *
   * @example
   * ```ts
   * import { CellParameter } from 'symcrys';
   *
   * CellParameter.ALL.map(CellParameter.symbol); // => ['a', 'b', 'c', 'α', 'β', 'γ']
   * ```
   */
  readonly ALL: readonly CellParameter[];
  /**
   * ITA's symbol of the parameter.
   *
   * @throws TypeError where `x` is no `CellParameter`.
   * @example
   * ```ts
   * import { CellParameter } from 'symcrys';
   *
   * CellParameter.symbol('A'); // => 'a'
   * ```
   */
  symbol(x: CellParameter): string;
  /**
   * The text form, ITA's symbol, which {@link CellParameter.parse} reads.
   *
   * @throws TypeError where `x` is no `CellParameter`.
   * @example
   * ```ts
   * import { CellParameter } from 'symcrys';
   *
   * CellParameter.format('Alpha'); // => 'α'
   * ```
   */
  format(x: CellParameter): string;
  /**
   * The parameter of ITA's symbol `a`, `b`, `c`, `α`, `β` or `γ`, an angle also by its name
   * `alpha`, `beta` or `gamma`, in any case, spaces around it allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { CellParameter } from 'symcrys';
   *
   * CellParameter.parse(' beta '); // => 'Beta'
   * ```
   */
  parse(text: string): CellParameter;
  /**
   * Compares two parameters in the order of Table 2.1.1.1: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `CellParameter`.
   * @example
   * ```ts
   * import { CellParameter } from 'symcrys';
   *
   * (['Gamma', 'A', 'Beta'] as CellParameter[]).sort(CellParameter.compare); // => ['A', 'Beta', 'Gamma']
   * ```
   */
  compare(a: CellParameter, b: CellParameter): -1 | 0 | 1;
} = Object.freeze({
  ALL: members.CellParameter,
  symbol: (x: CellParameter) => call(() => native.cell_parameter_symbol(x)),
  format: (x: CellParameter) => call(() => native.cell_parameter_format(x)),
  parse: (text: string) => call(() => native.cell_parameter_parse(text)) as CellParameter,
  compare: (a: CellParameter, b: CellParameter) =>
    call(() => native.cell_parameter_compare(a, b)),
});

/**
 * An angle of a cell, in the order of ITA 2016 Table 2.1.1.1 (p. 143), by the name of its
 * variant; its text form is ITA's symbol, `α`, `β`, `γ`. Every angle is a {@link CellParameter}
 * as well.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.CellAngle.html | CellAngle} of
 * the crate.
 * @example
 * ```ts
 * import { CellAngle } from 'symcrys';
 * import type { CellParameter } from 'symcrys';
 *
 * const angle: CellAngle = 'Beta';
 * const parameter: CellParameter = angle;
 * CellAngle.symbol(angle); // => 'β'
 * ```
 */
export type CellAngle = 'Alpha' | 'Beta' | 'Gamma';

/** The functions of {@link CellAngle}, each the crate's. */
export const CellAngle: {
  /**
   * The three angles of a cell, in the order of ITA 2016 Table 2.1.1.1 (p. 143), which
   * {@link CellAngle.compare} follows.
   *
   * @example
   * ```ts
   * import { CellAngle } from 'symcrys';
   *
   * CellAngle.ALL.map(CellAngle.symbol); // => ['α', 'β', 'γ']
   * ```
   */
  readonly ALL: readonly CellAngle[];
  /**
   * ITA's symbol of the angle.
   *
   * @throws TypeError where `x` is no `CellAngle`.
   * @example
   * ```ts
   * import { CellAngle } from 'symcrys';
   *
   * CellAngle.symbol('Gamma'); // => 'γ'
   * ```
   */
  symbol(x: CellAngle): string;
  /**
   * The text form, ITA's symbol, which {@link CellAngle.parse} reads.
   *
   * @throws TypeError where `x` is no `CellAngle`.
   * @example
   * ```ts
   * import { CellAngle } from 'symcrys';
   *
   * CellAngle.format('Alpha'); // => 'α'
   * ```
   */
  format(x: CellAngle): string;
  /**
   * The angle of ITA's symbol `α`, `β` or `γ`, or of the name `alpha`, `beta` or `gamma`, in any
   * case, spaces around it allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { CellAngle } from 'symcrys';
   *
   * CellAngle.parse('γ'); // => 'Gamma'
   * ```
   */
  parse(text: string): CellAngle;
  /**
   * Compares two angles in the order α, β, γ: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `CellAngle`.
   * @example
   * ```ts
   * import { CellAngle } from 'symcrys';
   *
   * CellAngle.compare('Alpha', 'Gamma'); // => -1
   * ```
   */
  compare(a: CellAngle, b: CellAngle): -1 | 0 | 1;
} = Object.freeze({
  ALL: members.CellAngle,
  symbol: (x: CellAngle) => call(() => native.cell_angle_symbol(x)),
  format: (x: CellAngle) => call(() => native.cell_angle_format(x)),
  parse: (text: string) => call(() => native.cell_angle_parse(text)) as CellAngle,
  compare: (a: CellAngle, b: CellAngle) => call(() => native.cell_angle_compare(a, b)),
});

/**
 * The restrictions on the parameters of the conventional cell of a point group in a setting, as
 * ITA 2016 Table 2.1.1.1 (p. 143) gives them for its crystal system and, in the hexagonal crystal
 * family, its axes. Each list is in the order of {@link CellParameter} and {@link CellAngle}.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/struct.CellRestrictions.html |
 * CellRestrictions} of the crate.
 * @example
 * ```ts
 * import type { CellRestrictions } from 'symcrys';
 *
 * // The hexagonal system of the plane: a = b, γ = 120°.
 * const hexagonal: CellRestrictions = {
 *   parameters: ['A'],
 *   equalParameters: [['A', 'B']],
 *   fixedAngles: [['Gamma', 120]],
 *   nonAcuteAngles: [],
 * };
 * hexagonal.fixedAngles[0]?.[1]; // => 120
 * ```
 */
export interface CellRestrictions {
  /** The parameters to be determined: those of the cell that the others do not give. */
  readonly parameters: readonly CellParameter[];
  /** The sets of parameters that are equal. */
  readonly equalParameters: readonly (readonly CellParameter[])[];
  /** The angles the group fixes, with their values in degrees. */
  readonly fixedAngles: readonly (readonly [CellAngle, number])[];
  /** The angles to be determined that are conventionally taken non-acute, at least 90°. */
  readonly nonAcuteAngles: readonly CellAngle[];
}

/**
 * The 14 Bravais lattices of three dimensions, by the names of their variants, `'AP'` to `'CF'`
 * (ITA 2016 Table 1.3.4.1, p. 39); the symbol, `aP` to `cF`, is
 * {@link BravaisLattice.symbol}.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.BravaisLattice.html |
 * BravaisLattice} of the crate.
 * @example
 * ```ts
 * import { BravaisLattice } from 'symcrys';
 *
 * const lattice: BravaisLattice = 'HR';
 * BravaisLattice.symbol(lattice); // => 'hR'
 * ```
 */
export type BravaisLattice =
  | 'AP' | 'MP' | 'MS' | 'OP' | 'OS' | 'OI' | 'OF' | 'TP' | 'TI' | 'HP' | 'HR' | 'CP' | 'CI' | 'CF';

/** The functions of {@link BravaisLattice}, each the crate's. */
export const BravaisLattice: {
  /**
   * The 14 Bravais lattices, in the order of ITA 2016 Table 1.3.4.1 (p. 39).
   *
   * @example
   * ```ts
   * import { BravaisLattice } from 'symcrys';
   *
   * BravaisLattice.ALL.map(BravaisLattice.symbol).join(' '); // => 'aP mP mS oP oS oI oF tP tI hP hR cP cI cF'
   * ```
   */
  readonly ALL: readonly BravaisLattice[];
  /**
   * The symbol of the Bravais lattice, such as `mS`.
   *
   * @throws TypeError where `x` is no `BravaisLattice`.
   * @example
   * ```ts
   * import { BravaisLattice } from 'symcrys';
   *
   * BravaisLattice.symbol('MS'); // => 'mS'
   * ```
   */
  symbol(x: BravaisLattice): string;
  /**
   * Whether the lattice is centred: its conventional cell in the standard setting holds lattice
   * points besides its corners, those of the centring type of the second letter of its symbol
   * (ITA 2016 Table 2.1.1.2, p. 144): `I`, `F`, `S`, which stands for C, A, B or I (Table
   * 2.1.1.1, p. 143, footnote ¶), and `R`. ITA gives `hR` two descriptions (Table 2.1.1.1); its
   * conventional cell here is the triple obverse cell of hexagonal axes, rhombohedrally centred
   * (Table 2.1.1.2, p. 144).
   *
   * @throws TypeError where `x` is no `BravaisLattice`.
   * @example
   * ```ts
   * import { BravaisLattice } from 'symcrys';
   *
   * BravaisLattice.isCentred('HR'); // => true
   * BravaisLattice.isCentred('HP'); // => false
   * ```
   */
  isCentred(x: BravaisLattice): boolean;
  /**
   * The conventional cell in the standard setting.
   *
   * @throws TypeError where `x` is no `BravaisLattice`.
   * @example
   * ```ts
   * import { BravaisLattice } from 'symcrys';
   *
   * BravaisLattice.conventionalCell('MS'); // => { kind: 'MS', monoclinicCell: { uniqueAxis: 'B', cellChoice: 'One' } }
   * ```
   */
  conventionalCell(x: BravaisLattice): LatticeCell;
  /**
   * The text form, the symbol, which {@link BravaisLattice.parse} reads.
   *
   * @throws TypeError where `x` is no `BravaisLattice`.
   * @example
   * ```ts
   * import { BravaisLattice } from 'symcrys';
   *
   * BravaisLattice.format('CF'); // => 'cF'
   * ```
   */
  format(x: BravaisLattice): string;
  /**
   * The Bravais lattice of a symbol such as `hR`, in its case (`mp` is a lattice of the plane),
   * spaces around it allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { BravaisLattice } from 'symcrys';
   *
   * BravaisLattice.parse('oI'); // => 'OI'
   * ```
   */
  parse(text: string): BravaisLattice;
} = Object.freeze({
  ALL: members.BravaisLattice,
  symbol: (x: BravaisLattice) => call(() => native.bravais_lattice_symbol(x)),
  isCentred: (x: BravaisLattice) => call(() => native.bravais_lattice_is_centred(x)),
  conventionalCell: (x: BravaisLattice) =>
    frozen(call(() => native.bravais_lattice_conventional_cell(x)) as LatticeCell),
  format: (x: BravaisLattice) => call(() => native.bravais_lattice_format(x)),
  parse: (text: string) => call(() => native.bravais_lattice_parse(text)) as BravaisLattice,
});

/**
 * The 5 Bravais lattices of the plane, by the names of their variants, `'Mp'`, `'Op'`, `'Oc'`,
 * `'Tp'`, `'Hp'` (ITA 2016 Table 2.1.1.1, p. 143): the symbol of the crystal family and the
 * lattice letter, `mp` to `hp`.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.PlaneBravaisLattice.html |
 * PlaneBravaisLattice} of the crate.
 * @example
 * ```ts
 * import { PlaneBravaisLattice } from 'symcrys';
 *
 * const lattice: PlaneBravaisLattice = 'Oc';
 * PlaneBravaisLattice.isCentred(lattice); // => true
 * ```
 */
export type PlaneBravaisLattice = 'Mp' | 'Op' | 'Oc' | 'Tp' | 'Hp';

/** The functions of {@link PlaneBravaisLattice}, each the crate's. */
export const PlaneBravaisLattice: {
  /**
   * The 5 Bravais lattices of the plane, in the order of ITA 2016 Table 2.1.1.1 (p. 143).
   *
   * @example
   * ```ts
   * import { PlaneBravaisLattice } from 'symcrys';
   *
   * PlaneBravaisLattice.ALL.map(PlaneBravaisLattice.symbol); // => ['mp', 'op', 'oc', 'tp', 'hp']
   * ```
   */
  readonly ALL: readonly PlaneBravaisLattice[];
  /**
   * The symbol of the Bravais lattice, such as `oc`.
   *
   * @throws TypeError where `x` is no `PlaneBravaisLattice`.
   * @example
   * ```ts
   * import { PlaneBravaisLattice } from 'symcrys';
   *
   * PlaneBravaisLattice.symbol('Tp'); // => 'tp'
   * ```
   */
  symbol(x: PlaneBravaisLattice): string;
  /**
   * Whether the lattice is centred: its conventional cell holds the centring (1/2, 1/2), the
   * centring type `c` of the second letter of its symbol (ITA 2016 Table 2.1.1.2, p. 144); `oc`
   * alone.
   *
   * @throws TypeError where `x` is no `PlaneBravaisLattice`.
   * @example
   * ```ts
   * import { PlaneBravaisLattice } from 'symcrys';
   *
   * PlaneBravaisLattice.isCentred('Op'); // => false
   * ```
   */
  isCentred(x: PlaneBravaisLattice): boolean;
  /**
   * The text form, the symbol, which {@link PlaneBravaisLattice.parse} reads.
   *
   * @throws TypeError where `x` is no `PlaneBravaisLattice`.
   * @example
   * ```ts
   * import { PlaneBravaisLattice } from 'symcrys';
   *
   * PlaneBravaisLattice.format('Hp'); // => 'hp'
   * ```
   */
  format(x: PlaneBravaisLattice): string;
  /**
   * The Bravais lattice of the plane of a symbol such as `oc`, in its case (`mP` is a lattice of
   * space), spaces around it allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { PlaneBravaisLattice } from 'symcrys';
   *
   * PlaneBravaisLattice.parse('mp'); // => 'Mp'
   * ```
   */
  parse(text: string): PlaneBravaisLattice;
} = Object.freeze({
  ALL: members.PlaneBravaisLattice,
  symbol: (x: PlaneBravaisLattice) => call(() => native.plane_bravais_lattice_symbol(x)),
  isCentred: (x: PlaneBravaisLattice) => call(() => native.plane_bravais_lattice_is_centred(x)),
  format: (x: PlaneBravaisLattice) => call(() => native.plane_bravais_lattice_format(x)),
  parse: (text: string) =>
    call(() => native.plane_bravais_lattice_parse(text)) as PlaneBravaisLattice,
});

/**
 * The axial system of a setting of a trigonal or hexagonal class (ITA 2016 § 3.2.1.2.1, p. 721,
 * "hexagonal axes" and "rhombohedral axes"), by the name of its variant: hexagonal where c is the
 * threefold or sixfold axis, as in every setting of a hexagonal class, rhombohedral otherwise
 * (ITA 2016 Table 3.2.3.2, pp. 752–764).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.AxialSystem.html |
 * AxialSystem} of the crate.
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 * import type { AxialSystem } from 'symcrys';
 *
 * const axes: AxialSystem = 'Rhombohedral';
 * CrystalClass.of('32').settingWith({ axes }).number(); // => 3
 * ```
 */
export type AxialSystem = 'Hexagonal' | 'Rhombohedral';

/** The functions of {@link AxialSystem}, each the crate's. */
export const AxialSystem: {
  /**
   * The two axial systems, hexagonal and rhombohedral axes.
   *
   * @example
   * ```ts
   * import { AxialSystem } from 'symcrys';
   *
   * AxialSystem.ALL; // => ['Hexagonal', 'Rhombohedral']
   * ```
   */
  readonly ALL: readonly AxialSystem[];
  /**
   * The text form, `hexagonal axes` or `rhombohedral axes`, the qualifier of the text of a
   * setting, which {@link AxialSystem.parse} reads.
   *
   * @throws TypeError where `x` is no `AxialSystem`.
   * @example
   * ```ts
   * import { AxialSystem } from 'symcrys';
   *
   * AxialSystem.format('Rhombohedral'); // => 'rhombohedral axes'
   * ```
   */
  format(x: AxialSystem): string;
  /**
   * The axial system of `hexagonal axes` or `rhombohedral axes`, in any case, with any spaces or a
   * `-` between the words, spaces around them allowed, as the text of a setting reads its
   * qualifier.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { AxialSystem } from 'symcrys';
   *
   * AxialSystem.parse(' Hexagonal  Axes '); // => 'Hexagonal'
   * ```
   */
  parse(text: string): AxialSystem;
} = Object.freeze({
  ALL: members.AxialSystem,
  format: (x: AxialSystem) => call(() => native.axial_system_format(x)),
  parse: (text: string) => call(() => native.axial_system_parse(text)) as AxialSystem,
});

/**
 * The 7 lattice systems of three dimensions, by the names of their variants (ITA 2016 Table
 * 1.3.4.1, p. 39).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.LatticeSystem.html |
 * LatticeSystem} of the crate.
 * @example
 * ```ts
 * import { LatticeSystem } from 'symcrys';
 *
 * const system: LatticeSystem = 'Rhombohedral';
 * LatticeSystem.bravaisLattices(system); // => ['HR']
 * ```
 */
export type LatticeSystem =
  | 'Triclinic' | 'Monoclinic' | 'Orthorhombic' | 'Tetragonal' | 'Hexagonal' | 'Rhombohedral'
  | 'Cubic';

/** The functions of {@link LatticeSystem}, each the crate's. */
export const LatticeSystem: {
  /**
   * The 7 lattice systems, in the order of ITA 2016 Table 1.3.4.1 (p. 39).
   *
   * @example
   * ```ts
   * import { LatticeSystem } from 'symcrys';
   *
   * LatticeSystem.ALL.length; // => 7
   * ```
   */
  readonly ALL: readonly LatticeSystem[];
  /**
   * The Bravais lattices of the lattice system, in the order of
   * {@link BravaisLattice.ALL}.
   *
   * @throws TypeError where `x` is no `LatticeSystem`.
   * @example
   * ```ts
   * import { LatticeSystem } from 'symcrys';
   *
   * LatticeSystem.bravaisLattices('Cubic'); // => ['CP', 'CI', 'CF']
   * ```
   */
  bravaisLattices(x: LatticeSystem): readonly BravaisLattice[];
  /**
   * Compares two lattice systems in the order of Table 1.3.4.1: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `LatticeSystem`.
   * @example
   * ```ts
   * import { LatticeSystem } from 'symcrys';
   *
   * LatticeSystem.compare('Cubic', 'Triclinic'); // => 1
   * ```
   */
  compare(a: LatticeSystem, b: LatticeSystem): -1 | 0 | 1;
  /**
   * The holohedry, the point symmetry of the lattices of the system (ITA 2016 § 1.3.4.4.2 and
   * Table 1.3.4.1, p. 39): of the classes that act on the lattices of the system, the one of the
   * highest order.
   *
   * @throws TypeError where `x` is no `LatticeSystem`.
   * @example
   * ```ts
   * import { LatticeSystem } from 'symcrys';
   *
   * LatticeSystem.holohedry('Rhombohedral').toString(); // => '-3m'
   * LatticeSystem.ALL.map((s) => String(LatticeSystem.holohedry(s))); // => ['-1', '2/m', 'mmm', '4/mmm', '6/mmm', '-3m', 'm-3m']
   * ```
   */
  holohedry(x: LatticeSystem): CrystalClass;
  /**
   * The text form, `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`, `hexagonal`,
   * `rhombohedral` or `cubic`, the first name that ITA 2016 Table 1.3.4.1 (p. 39) prints, in lower
   * case, which {@link LatticeSystem.parse} reads.
   *
   * @throws TypeError where `x` is no `LatticeSystem`.
   * @example
   * ```ts
   * import { LatticeSystem } from 'symcrys';
   *
   * LatticeSystem.format('Rhombohedral'); // => 'rhombohedral'
   * ```
   */
  format(x: LatticeSystem): string;
  /**
   * The member whose text form {@link LatticeSystem.format} writes, read in any case, spaces around
   * it allowed, and the second name that the table prints beside it, `anorthic` for the triclinic
   * system.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { LatticeSystem } from 'symcrys';
   *
   * LatticeSystem.parse('Anorthic'); // => 'Triclinic'
   * ```
   */
  parse(text: string): LatticeSystem;
} = Object.freeze({
  ALL: members.LatticeSystem,
  format: (x: LatticeSystem) => call(() => native.lattice_system_format(x)),
  parse: (text: string) => call(() => native.lattice_system_parse(text)) as LatticeSystem,
  bravaisLattices: (x: LatticeSystem) =>
    Object.freeze(call(() => native.lattice_system_bravais_lattices(x)) as BravaisLattice[]),
  compare: (a: LatticeSystem, b: LatticeSystem) => call(() => native.lattice_system_compare(a, b)),
  holohedry: (x: LatticeSystem) => crystalClassOf(call(() => native.lattice_system_holohedry(x))),
});

/**
 * The 4 lattice systems of the plane, by the names of their variants (ITA 2016 § 1.3.4.4.2,
 * p. 39): the names under which ITA 2016 Table 1.3.3.1 (p. 29, column "Lattice") classifies the
 * lattices of the plane, and ITC Vol. E (2010) Table 1.2.1.1 (p. 6, column "Two-dimensional
 * Bravais system", the former name of the lattice systems) the lattices of the layer groups.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.PlaneLatticeSystem.html |
 * PlaneLatticeSystem} of the crate.
 * @example
 * ```ts
 * import { PlaneLatticeSystem } from 'symcrys';
 *
 * const system: PlaneLatticeSystem = 'Rectangular';
 * PlaneLatticeSystem.bravaisLattices(system); // => ['Op', 'Oc']
 * ```
 */
export type PlaneLatticeSystem = 'Oblique' | 'Rectangular' | 'Square' | 'Hexagonal';

/** The functions of {@link PlaneLatticeSystem}, each the crate's. */
export const PlaneLatticeSystem: {
  /**
   * The 4 lattice systems of the plane, in the order of their holohedries in ITA 2016 Table
   * 3.1.1.1 (p. 699).
   *
   * @example
   * ```ts
   * import { PlaneLatticeSystem } from 'symcrys';
   *
   * PlaneLatticeSystem.ALL.length; // => 4
   * ```
   */
  readonly ALL: readonly PlaneLatticeSystem[];
  /**
   * The Bravais lattices of the lattice system, in the order of {@link PlaneBravaisLattice.ALL}.
   *
   * @throws TypeError where `x` is no `PlaneLatticeSystem`.
   * @example
   * ```ts
   * import { PlaneLatticeSystem } from 'symcrys';
   *
   * PlaneLatticeSystem.bravaisLattices('Square'); // => ['Tp']
   * ```
   */
  bravaisLattices(x: PlaneLatticeSystem): readonly PlaneBravaisLattice[];
  /**
   * Compares two lattice systems of the plane in the order of `ALL`: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `PlaneLatticeSystem`.
   * @example
   * ```ts
   * import { PlaneLatticeSystem } from 'symcrys';
   *
   * PlaneLatticeSystem.compare('Hexagonal', 'Oblique'); // => 1
   * ```
   */
  compare(a: PlaneLatticeSystem, b: PlaneLatticeSystem): -1 | 0 | 1;
  /**
   * The holohedry, the point symmetry of the lattices of the system (ITA 2016 § 1.3.4.4.2,
   * p. 39; Table 3.1.1.1, p. 699): of the plane point groups that act on the lattices of the
   * system, the one of the highest order.
   *
   * @throws TypeError where `x` is no `PlaneLatticeSystem`.
   * @example
   * ```ts
   * import { PlaneLatticeSystem, PlanePointGroup } from 'symcrys';
   *
   * PlaneLatticeSystem.holohedry('Hexagonal') === PlanePointGroup.of('6mm'); // => true
   * PlaneLatticeSystem.ALL.map((s) => String(PlaneLatticeSystem.holohedry(s))); // => ['2', '2mm', '4mm', '6mm']
   * ```
   */
  holohedry(x: PlaneLatticeSystem): PlanePointGroup;
  /**
   * The text form, `oblique`, `rectangular`, `square` or `hexagonal`, the name under which ITA 2016
   * Table 1.3.3.1 (p. 29) classifies the lattices of the plane, in lower case, which {@link
   * PlaneLatticeSystem.parse} reads.
   *
   * @throws TypeError where `x` is no `PlaneLatticeSystem`.
   * @example
   * ```ts
   * import { PlaneLatticeSystem } from 'symcrys';
   *
   * PlaneLatticeSystem.format('Square'); // => 'square'
   * ```
   */
  format(x: PlaneLatticeSystem): string;
  /**
   * The member whose text form {@link PlaneLatticeSystem.format} writes, read in any case, spaces
   * around it allowed; print gives no second name of a lattice system of the plane.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { PlaneLatticeSystem } from 'symcrys';
   *
   * PlaneLatticeSystem.parse('HEXAGONAL'); // => 'Hexagonal'
   * ```
   */
  parse(text: string): PlaneLatticeSystem;
} = Object.freeze({
  ALL: members.PlaneLatticeSystem,
  format: (x: PlaneLatticeSystem) => call(() => native.plane_lattice_system_format(x)),
  parse: (text: string) =>
    call(() => native.plane_lattice_system_parse(text)) as PlaneLatticeSystem,
  bravaisLattices: (x: PlaneLatticeSystem) =>
    Object.freeze(
      call(() => native.plane_lattice_system_bravais_lattices(x)) as PlaneBravaisLattice[],
    ),
  compare: (a: PlaneLatticeSystem, b: PlaneLatticeSystem) =>
    call(() => native.plane_lattice_system_compare(a, b)),
  holohedry: (x: PlaneLatticeSystem) =>
    planePointGroupOf(call(() => native.plane_lattice_system_holohedry(x))),
});

/**
 * A monoclinic cell choice, 1 (the standard), 2 or 3, by the name of its variant (ITA 2016
 * § 1.5.4.3 and Table 1.5.1.1, p. 77).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.CellChoice.html |
 * CellChoice} of the crate.
 * @example
 * ```ts
 * import { CellChoice } from 'symcrys';
 *
 * const choice: CellChoice = 'Two';
 * CellChoice.number(choice); // => 2
 * ```
 */
export type CellChoice = 'One' | 'Two' | 'Three';

/** The functions of {@link CellChoice}, each the crate's. */
export const CellChoice: {
  /**
   * The three cell choices, 1, 2 and 3.
   *
   * @example
   * ```ts
   * import { CellChoice } from 'symcrys';
   *
   * CellChoice.ALL.map(CellChoice.number); // => [1, 2, 3]
   * ```
   */
  readonly ALL: readonly CellChoice[];
  /**
   * The number of the cell choice, 1, 2 or 3.
   *
   * @throws TypeError where `x` is no `CellChoice`.
   * @example
   * ```ts
   * import { CellChoice } from 'symcrys';
   *
   * CellChoice.number('Three'); // => 3
   * ```
   */
  number(x: CellChoice): number;
  /**
   * The cell choice of a number 1, 2 or 3.
   *
   * @throws TypeError where `n` is no integer; a {@link SymcrysError} of the kind `Overflow` for an
   * integer beyond ±(2⁵³ − 1); for any other integer than 1, 2 and 3 an error whose text names the
   * cell choices 1, 2 and 3: a {@link SymcrysError} of the kind `InvalidInput` where the crate reads
   * the number, a `RangeError` otherwise.
   * @example
   * ```ts
   * import { CellChoice } from 'symcrys';
   *
   * CellChoice.from(1); // => 'One'
   * ```
   */
  from(n: number): CellChoice;
  /**
   * The text form, the number, which {@link CellChoice.parse} reads.
   *
   * @throws TypeError where `x` is no `CellChoice`.
   * @example
   * ```ts
   * import { CellChoice } from 'symcrys';
   *
   * CellChoice.format('Two'); // => '2'
   * ```
   */
  format(x: CellChoice): string;
  /**
   * The cell choice of `1`, `2` or `3`, spaces around it allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { CellChoice } from 'symcrys';
   *
   * CellChoice.parse('3'); // => 'Three'
   * ```
   */
  parse(text: string): CellChoice;
  /**
   * The standard, cell choice 1.
   *
   * @example
   * ```ts
   * import { CellChoice } from 'symcrys';
   *
   * CellChoice.default(); // => 'One'
   * ```
   */
  default(): CellChoice;
} = Object.freeze({
  ALL: members.CellChoice,
  number: (x: CellChoice) => call(() => native.cell_choice_number(x)),
  from: (n: number) => call(() => native.cell_choice_from(n)) as CellChoice,
  format: (x: CellChoice) => call(() => native.cell_choice_format(x)),
  parse: (text: string) => call(() => native.cell_choice_parse(text)) as CellChoice,
  default: () => call(() => native.cell_choice_default()) as CellChoice,
});

/**
 * The unique axis of a monoclinic setting, a, b (the standard) or c, by the name of its variant.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.UniqueAxis.html |
 * UniqueAxis} of the crate.
 * @example
 * ```ts
 * import { UniqueAxis } from 'symcrys';
 *
 * const axis: UniqueAxis = 'C';
 * UniqueAxis.letter(axis); // => 'c'
 * ```
 */
export type UniqueAxis = 'A' | 'B' | 'C';

/** The functions of {@link UniqueAxis}, each the crate's. */
export const UniqueAxis: {
  /**
   * The three unique axes, a, b and c.
   *
   * @example
   * ```ts
   * import { UniqueAxis } from 'symcrys';
   *
   * UniqueAxis.ALL.map(UniqueAxis.letter); // => ['a', 'b', 'c']
   * ```
   */
  readonly ALL: readonly UniqueAxis[];
  /**
   * The letter of the axis, `a`, `b` or `c`.
   *
   * @throws TypeError where `x` is no `UniqueAxis`.
   * @example
   * ```ts
   * import { UniqueAxis } from 'symcrys';
   *
   * UniqueAxis.letter('A'); // => 'a'
   * ```
   */
  letter(x: UniqueAxis): string;
  /**
   * The text form, the letter, which {@link UniqueAxis.parse} reads.
   *
   * @throws TypeError where `x` is no `UniqueAxis`.
   * @example
   * ```ts
   * import { UniqueAxis } from 'symcrys';
   *
   * UniqueAxis.format('B'); // => 'b'
   * ```
   */
  format(x: UniqueAxis): string;
  /**
   * The axis of `a`, `b` or `c`, in any case, spaces around it allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { UniqueAxis } from 'symcrys';
   *
   * UniqueAxis.parse(' c '); // => 'C'
   * ```
   */
  parse(text: string): UniqueAxis;
  /**
   * The standard, b.
   *
   * @example
   * ```ts
   * import { UniqueAxis } from 'symcrys';
   *
   * UniqueAxis.default(); // => 'B'
   * ```
   */
  default(): UniqueAxis;
} = Object.freeze({
  ALL: members.UniqueAxis,
  letter: (x: UniqueAxis) => call(() => native.unique_axis_letter(x)),
  format: (x: UniqueAxis) => call(() => native.unique_axis_format(x)),
  parse: (text: string) => call(() => native.unique_axis_parse(text)) as UniqueAxis,
  default: () => call(() => native.unique_axis_default()) as UniqueAxis,
});

/**
 * The six settings of an orthorhombic cell, by the names of their variants, written as ITA
 * writes them, `abc`, `ba-c`, `cab`, `-cba`, `bca`, `a-cb` (ITA 2016 Table 1.5.1.1, pp. 77–78).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.OrthorhombicSetting.html |
 * OrthorhombicSetting} of the crate.
 * @example
 * ```ts
 * import { OrthorhombicSetting } from 'symcrys';
 *
 * const setting: OrthorhombicSetting = 'BaMinusC';
 * OrthorhombicSetting.symbol(setting); // => 'ba-c'
 * ```
 */
export type OrthorhombicSetting = 'Abc' | 'BaMinusC' | 'Cab' | 'MinusCba' | 'Bca' | 'AMinusCb';

/** The functions of {@link OrthorhombicSetting}, each the crate's. */
export const OrthorhombicSetting: {
  /**
   * The six settings, in the order of ITA.
   *
   * @example
   * ```ts
   * import { OrthorhombicSetting } from 'symcrys';
   *
   * OrthorhombicSetting.ALL.map(OrthorhombicSetting.symbol); // => ['abc', 'ba-c', 'cab', '-cba', 'bca', 'a-cb']
   * ```
   */
  readonly ALL: readonly OrthorhombicSetting[];
  /**
   * The basis of the setting in the standard one, its vectors as columns (`ba-c`: a′ = b,
   * b′ = a, c′ = −c).
   *
   * @throws TypeError where `x` is no `OrthorhombicSetting`.
   * @example
   * ```ts
   * import { OrthorhombicSetting } from 'symcrys';
   *
   * OrthorhombicSetting.basis('BaMinusC'); // => [[0, 1, 0], [1, 0, 0], [0, 0, -1]]
   * ```
   */
  basis(x: OrthorhombicSetting): readonly (readonly number[])[];
  /**
   * The symbol of the setting, such as `cab`.
   *
   * @throws TypeError where `x` is no `OrthorhombicSetting`.
   * @example
   * ```ts
   * import { OrthorhombicSetting } from 'symcrys';
   *
   * OrthorhombicSetting.symbol('Cab'); // => 'cab'
   * ```
   */
  symbol(x: OrthorhombicSetting): string;
  /**
   * The text form, the symbol, which {@link OrthorhombicSetting.parse} reads.
   *
   * @throws TypeError where `x` is no `OrthorhombicSetting`.
   * @example
   * ```ts
   * import { OrthorhombicSetting } from 'symcrys';
   *
   * OrthorhombicSetting.format('MinusCba'); // => '-cba'
   * ```
   */
  format(x: OrthorhombicSetting): string;
  /**
   * The setting of a symbol such as `ba-c`, in any case, spaces around it allowed; its `-` is a
   * sign, for which no space stands.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { OrthorhombicSetting } from 'symcrys';
   *
   * OrthorhombicSetting.parse('a-cb'); // => 'AMinusCb'
   * ```
   */
  parse(text: string): OrthorhombicSetting;
  /**
   * The standard setting, `abc`.
   *
   * @example
   * ```ts
   * import { OrthorhombicSetting } from 'symcrys';
   *
   * OrthorhombicSetting.default(); // => 'Abc'
   * ```
   */
  default(): OrthorhombicSetting;
} = Object.freeze({
  ALL: members.OrthorhombicSetting,
  basis: (x: OrthorhombicSetting) =>
    Flat.read(call(() => native.orthorhombic_setting_basis(x)), (r) => r.rows()),
  symbol: (x: OrthorhombicSetting) => call(() => native.orthorhombic_setting_symbol(x)),
  format: (x: OrthorhombicSetting) => call(() => native.orthorhombic_setting_format(x)),
  parse: (text: string) =>
    call(() => native.orthorhombic_setting_parse(text)) as OrthorhombicSetting,
  default: () => call(() => native.orthorhombic_setting_default()) as OrthorhombicSetting,
});

/**
 * The setting of a rhombohedral lattice on hexagonal axes, obverse (the standard) or reverse
 * (ITA 2016 Table 1.5.1.1, p. 78), by the name of its variant.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.RhombohedralSetting.html |
 * RhombohedralSetting} of the crate.
 * @example
 * ```ts
 * import { RhombohedralSetting } from 'symcrys';
 *
 * const setting: RhombohedralSetting = 'Reverse';
 * RhombohedralSetting.format(setting); // => 'reverse'
 * ```
 */
export type RhombohedralSetting = 'Obverse' | 'Reverse';

/** The functions of {@link RhombohedralSetting}, each the crate's. */
export const RhombohedralSetting: {
  /**
   * The two settings, obverse and reverse.
   *
   * @example
   * ```ts
   * import { RhombohedralSetting } from 'symcrys';
   *
   * RhombohedralSetting.ALL; // => ['Obverse', 'Reverse']
   * ```
   */
  readonly ALL: readonly RhombohedralSetting[];
  /**
   * The text form, `obverse` or `reverse`, which {@link RhombohedralSetting.parse}
   * reads.
   *
   * @throws TypeError where `x` is no `RhombohedralSetting`.
   * @example
   * ```ts
   * import { RhombohedralSetting } from 'symcrys';
   *
   * RhombohedralSetting.format('Obverse'); // => 'obverse'
   * ```
   */
  format(x: RhombohedralSetting): string;
  /**
   * The setting of `obverse` or `reverse`, in any case, spaces around it allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { RhombohedralSetting } from 'symcrys';
   *
   * RhombohedralSetting.parse('Reverse'); // => 'Reverse'
   * ```
   */
  parse(text: string): RhombohedralSetting;
  /**
   * The standard setting, obverse.
   *
   * @example
   * ```ts
   * import { RhombohedralSetting } from 'symcrys';
   *
   * RhombohedralSetting.default(); // => 'Obverse'
   * ```
   */
  default(): RhombohedralSetting;
} = Object.freeze({
  ALL: members.RhombohedralSetting,
  format: (x: RhombohedralSetting) => call(() => native.rhombohedral_setting_format(x)),
  parse: (text: string) =>
    call(() => native.rhombohedral_setting_parse(text)) as RhombohedralSetting,
  default: () => call(() => native.rhombohedral_setting_default()) as RhombohedralSetting,
});

/**
 * A triple hexagonal cell R₁, R₂ or R₃ of a rhombohedral lattice (ITA 2016 Table 1.5.1.1,
 * p. 78), by the name of its variant.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.TripleHexagonalCell.html |
 * TripleHexagonalCell} of the crate.
 * @example
 * ```ts
 * import { TripleHexagonalCell } from 'symcrys';
 *
 * const cell: TripleHexagonalCell = 'R2';
 * cell === TripleHexagonalCell.default(); // => false
 * ```
 */
export type TripleHexagonalCell = 'R1' | 'R2' | 'R3';

/** The functions of {@link TripleHexagonalCell}, each the crate's. */
export const TripleHexagonalCell: {
  /**
   * The three triple hexagonal cells R₁, R₂, R₃ of an `hR` lattice.
   *
   * @example
   * ```ts
   * import { TripleHexagonalCell } from 'symcrys';
   *
   * TripleHexagonalCell.ALL; // => ['R1', 'R2', 'R3']
   * ```
   */
  readonly ALL: readonly TripleHexagonalCell[];
  /**
   * The standard cell, R₁.
   *
   * @example
   * ```ts
   * import { TripleHexagonalCell } from 'symcrys';
   *
   * TripleHexagonalCell.default(); // => 'R1'
   * ```
   */
  default(): TripleHexagonalCell;
  /**
   * The text form, the symbol of ITA 2016 Table 1.5.1.1 (p. 78) in ASCII: `R1`, `R2` or `R3`, which
   * {@link TripleHexagonalCell.parse} reads.
   *
   * @throws TypeError where `x` is no `TripleHexagonalCell`.
   * @example
   * ```ts
   * import { TripleHexagonalCell } from 'symcrys';
   *
   * TripleHexagonalCell.format('R2'); // => 'R2'
   * ```
   */
  format(x: TripleHexagonalCell): string;
  /**
   * The member whose text form {@link TripleHexagonalCell.format} writes, read in any case, spaces
   * around it allowed, and with the subscript of print (`R₁`).
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { TripleHexagonalCell } from 'symcrys';
   *
   * TripleHexagonalCell.parse('R₃'); // => 'R3'
   * ```
   */
  parse(text: string): TripleHexagonalCell;
} = Object.freeze({
  ALL: members.TripleHexagonalCell,
  format: (x: TripleHexagonalCell) => call(() => native.triple_hexagonal_cell_format(x)),
  parse: (text: string) =>
    call(() => native.triple_hexagonal_cell_parse(text)) as TripleHexagonalCell,
  default: () => call(() => native.triple_hexagonal_cell_default()) as TripleHexagonalCell,
});

/**
 * A cell of a primitive tetragonal lattice: the conventional one, or the C-centred cells C₁, C₂
 * (ITA 2016 Table 1.5.1.1, p. 78), by the name of its variant.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.PrimitiveTetragonalCell.html |
 * PrimitiveTetragonalCell} of the crate.
 * @example
 * ```ts
 * import { PrimitiveTetragonalCell } from 'symcrys';
 *
 * const cell: PrimitiveTetragonalCell = 'C1';
 * cell === PrimitiveTetragonalCell.default(); // => false
 * ```
 */
export type PrimitiveTetragonalCell = 'Conventional' | 'C1' | 'C2';

/** The functions of {@link PrimitiveTetragonalCell}, each the crate's. */
export const PrimitiveTetragonalCell: {
  /**
   * The three cells of a `tP` lattice, in the order of the variants.
   *
   * @example
   * ```ts
   * import { PrimitiveTetragonalCell } from 'symcrys';
   *
   * PrimitiveTetragonalCell.ALL; // => ['Conventional', 'C1', 'C2']
   * ```
   */
  readonly ALL: readonly PrimitiveTetragonalCell[];
  /**
   * The standard cell, the conventional one.
   *
   * @example
   * ```ts
   * import { PrimitiveTetragonalCell } from 'symcrys';
   *
   * PrimitiveTetragonalCell.default(); // => 'Conventional'
   * ```
   */
  default(): PrimitiveTetragonalCell;
  /**
   * The text form, `conventional`, or the symbol of ITA 2016 Table 1.5.1.1 (p. 78) in ASCII: `C1`
   * or `C2`, which {@link PrimitiveTetragonalCell.parse} reads.
   *
   * @throws TypeError where `x` is no `PrimitiveTetragonalCell`.
   * @example
   * ```ts
   * import { PrimitiveTetragonalCell } from 'symcrys';
   *
   * PrimitiveTetragonalCell.format('Conventional'); // => 'conventional'
   * ```
   */
  format(x: PrimitiveTetragonalCell): string;
  /**
   * The member whose text form {@link PrimitiveTetragonalCell.format} writes, read in any case,
   * spaces around it allowed, and with the subscript of print (`C₁`).
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { PrimitiveTetragonalCell } from 'symcrys';
   *
   * PrimitiveTetragonalCell.parse('C₂'); // => 'C2'
   * ```
   */
  parse(text: string): PrimitiveTetragonalCell;
} = Object.freeze({
  ALL: members.PrimitiveTetragonalCell,
  format: (x: PrimitiveTetragonalCell) => call(() => native.primitive_tetragonal_cell_format(x)),
  parse: (text: string) =>
    call(() => native.primitive_tetragonal_cell_parse(text)) as PrimitiveTetragonalCell,
  default: () =>
    call(() => native.primitive_tetragonal_cell_default()) as PrimitiveTetragonalCell,
});

/**
 * A cell of a body-centred tetragonal lattice: the conventional one, the F-centred cells F₁, F₂
 * (ITA 2016 Table 1.5.1.1, p. 78), or the primitive one, by the name of its variant.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.BodyCentredTetragonalCell.html |
 * BodyCentredTetragonalCell} of the crate.
 * @example
 * ```ts
 * import { BodyCentredTetragonalCell } from 'symcrys';
 *
 * const cell: BodyCentredTetragonalCell = 'F2';
 * cell === BodyCentredTetragonalCell.default(); // => false
 * ```
 */
export type BodyCentredTetragonalCell = 'Conventional' | 'F1' | 'F2' | 'Primitive';

/** The functions of {@link BodyCentredTetragonalCell}, each the crate's. */
export const BodyCentredTetragonalCell: {
  /**
   * The four cells of a `tI` lattice, in the order of the variants.
   *
   * @example
   * ```ts
   * import { BodyCentredTetragonalCell } from 'symcrys';
   *
   * BodyCentredTetragonalCell.ALL; // => ['Conventional', 'F1', 'F2', 'Primitive']
   * ```
   */
  readonly ALL: readonly BodyCentredTetragonalCell[];
  /**
   * The standard cell, the conventional one.
   *
   * @example
   * ```ts
   * import { BodyCentredTetragonalCell } from 'symcrys';
   *
   * BodyCentredTetragonalCell.default(); // => 'Conventional'
   * ```
   */
  default(): BodyCentredTetragonalCell;
  /**
   * The text form, `conventional` or `primitive`, or the symbol of ITA 2016 Table 1.5.1.1 (p. 78)
   * in ASCII: `F1` or `F2`, which {@link BodyCentredTetragonalCell.parse} reads.
   *
   * @throws TypeError where `x` is no `BodyCentredTetragonalCell`.
   * @example
   * ```ts
   * import { BodyCentredTetragonalCell } from 'symcrys';
   *
   * BodyCentredTetragonalCell.format('F1'); // => 'F1'
   * ```
   */
  format(x: BodyCentredTetragonalCell): string;
  /**
   * The member whose text form {@link BodyCentredTetragonalCell.format} writes, read in any case,
   * spaces around it allowed, and with the subscript of print (`F₁`).
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { BodyCentredTetragonalCell } from 'symcrys';
   *
   * BodyCentredTetragonalCell.parse('f2'); // => 'F2'
   * ```
   */
  parse(text: string): BodyCentredTetragonalCell;
} = Object.freeze({
  ALL: members.BodyCentredTetragonalCell,
  format: (x: BodyCentredTetragonalCell) =>
    call(() => native.body_centred_tetragonal_cell_format(x)),
  parse: (text: string) =>
    call(() => native.body_centred_tetragonal_cell_parse(text)) as BodyCentredTetragonalCell,
  default: () =>
    call(() => native.body_centred_tetragonal_cell_default()) as BodyCentredTetragonalCell,
});

/**
 * A cell of a hexagonal lattice: the conventional one, the orthohexagonal centred cells C₁ to C₃,
 * the triple hexagonal cells H₁ to H₃, or the rhombohedral cells D₁, D₂ (ITA 2016 Table 1.5.1.1,
 * p. 79), by the name of its variant.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.HexagonalCell.html |
 * HexagonalCell} of the crate.
 * @example
 * ```ts
 * import { HexagonalCell } from 'symcrys';
 *
 * const cell: HexagonalCell = 'H1';
 * cell === HexagonalCell.default(); // => false
 * ```
 */
export type HexagonalCell = 'Conventional' | 'C1' | 'C2' | 'C3' | 'H1' | 'H2' | 'H3' | 'D1' | 'D2';

/** The functions of {@link HexagonalCell}, each the crate's. */
export const HexagonalCell: {
  /**
   * The nine cells of an `hP` lattice, in the order of the variants.
   *
   * @example
   * ```ts
   * import { HexagonalCell } from 'symcrys';
   *
   * HexagonalCell.ALL.length; // => 9
   * ```
   */
  readonly ALL: readonly HexagonalCell[];
  /**
   * The standard cell, the conventional one.
   *
   * @example
   * ```ts
   * import { HexagonalCell } from 'symcrys';
   *
   * HexagonalCell.default(); // => 'Conventional'
   * ```
   */
  default(): HexagonalCell;
  /**
   * The text form, `conventional`, or the symbol of ITA 2016 Table 1.5.1.1 (pp. 78–79) in ASCII:
   * `C1` to `C3`, `H1` to `H3`, `D1` or `D2`, which {@link HexagonalCell.parse} reads.
   *
   * @throws TypeError where `x` is no `HexagonalCell`.
   * @example
   * ```ts
   * import { HexagonalCell } from 'symcrys';
   *
   * HexagonalCell.format('H3'); // => 'H3'
   * ```
   */
  format(x: HexagonalCell): string;
  /**
   * The member whose text form {@link HexagonalCell.format} writes, read in any case, spaces around
   * it allowed, and with the subscript of print (`H₁`).
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { HexagonalCell } from 'symcrys';
   *
   * HexagonalCell.parse('D₁'); // => 'D1'
   * ```
   */
  parse(text: string): HexagonalCell;
} = Object.freeze({
  ALL: members.HexagonalCell,
  format: (x: HexagonalCell) => call(() => native.hexagonal_cell_format(x)),
  parse: (text: string) => call(() => native.hexagonal_cell_parse(text)) as HexagonalCell,
  default: () => call(() => native.hexagonal_cell_default()) as HexagonalCell,
});

/**
 * A cell of a centred cubic lattice: the conventional one or the primitive one (ITA 2016 Table
 * 1.5.1.1, p. 77), by the name of its variant.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.CentredCubicCell.html |
 * CentredCubicCell} of the crate.
 * @example
 * ```ts
 * import { CentredCubicCell } from 'symcrys';
 *
 * const cell: CentredCubicCell = 'Primitive';
 * cell === CentredCubicCell.default(); // => false
 * ```
 */
export type CentredCubicCell = 'Conventional' | 'Primitive';

/** The functions of {@link CentredCubicCell}, each the crate's. */
export const CentredCubicCell: {
  /**
   * The two cells of a `cI` or `cF` lattice, conventional and primitive.
   *
   * @example
   * ```ts
   * import { CentredCubicCell } from 'symcrys';
   *
   * CentredCubicCell.ALL; // => ['Conventional', 'Primitive']
   * ```
   */
  readonly ALL: readonly CentredCubicCell[];
  /**
   * The standard cell, the conventional one.
   *
   * @example
   * ```ts
   * import { CentredCubicCell } from 'symcrys';
   *
   * CentredCubicCell.default(); // => 'Conventional'
   * ```
   */
  default(): CentredCubicCell;
  /**
   * The text form, `conventional` or `primitive`, which {@link CentredCubicCell.parse} reads.
   *
   * @throws TypeError where `x` is no `CentredCubicCell`.
   * @example
   * ```ts
   * import { CentredCubicCell } from 'symcrys';
   *
   * CentredCubicCell.format('Primitive'); // => 'primitive'
   * ```
   */
  format(x: CentredCubicCell): string;
  /**
   * The member whose text form {@link CentredCubicCell.format} writes, read in any case, spaces
   * around it allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { CentredCubicCell } from 'symcrys';
   *
   * CentredCubicCell.parse('Conventional'); // => 'Conventional'
   * ```
   */
  parse(text: string): CentredCubicCell;
} = Object.freeze({
  ALL: members.CentredCubicCell,
  format: (x: CentredCubicCell) => call(() => native.centred_cubic_cell_format(x)),
  parse: (text: string) => call(() => native.centred_cubic_cell_parse(text)) as CentredCubicCell,
  default: () => call(() => native.centred_cubic_cell_default()) as CentredCubicCell,
});

/**
 * A cell of a monoclinic lattice: its unique axis and cell choice. It has no text form: print
 * gives no symbol for all of its cells, and the crate makes up none.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/struct.MonoclinicCell.html |
 * MonoclinicCell} of the crate.
 * @example
 * ```ts
 * import type { MonoclinicCell } from 'symcrys';
 *
 * const cell: MonoclinicCell = { uniqueAxis: 'C', cellChoice: 'Two' };
 * cell.uniqueAxis; // => 'C'
 * ```
 */
export interface MonoclinicCell {
  /** The unique axis, standard b. */
  readonly uniqueAxis: UniqueAxis;
  /** The cell choice, standard 1. */
  readonly cellChoice: CellChoice;
}

/** The functions of {@link MonoclinicCell}, each the crate's. */
export const MonoclinicCell: {
  /**
   * The standard cell, unique axis b and cell choice 1.
   *
   * @example
   * ```ts
   * import { MonoclinicCell } from 'symcrys';
   *
   * MonoclinicCell.default(); // => { uniqueAxis: 'B', cellChoice: 'One' }
   * ```
   */
  default(): MonoclinicCell;
} = Object.freeze({
  default: () => frozen(call(() => native.monoclinic_cell_default()) as MonoclinicCell),
});

/**
 * A cell of a centred orthorhombic lattice: the conventional cell in one of the six settings, or
 * the primitive cell (ITA 2016 Table 1.5.1.1, p. 77). Its variants are told apart by `kind`. It
 * has no text form: print gives no symbol for all of its cells, and the crate makes up none.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.CentredOrthorhombicCell.html |
 * CentredOrthorhombicCell} of the crate.
 * @example
 * ```ts
 * import type { CentredOrthorhombicCell } from 'symcrys';
 *
 * const cell: CentredOrthorhombicCell = { kind: 'Conventional', orthorhombicSetting: 'Cab' };
 * cell.kind; // => 'Conventional'
 * ```
 */
export type CentredOrthorhombicCell =
  | {
      /** The conventional cell in a setting. */
      readonly kind: 'Conventional';
      /** The setting. */
      readonly orthorhombicSetting: OrthorhombicSetting;
    }
  | {
      /** The primitive cell. */
      readonly kind: 'Primitive';
    };

/** The functions of {@link CentredOrthorhombicCell}, each the crate's. */
export const CentredOrthorhombicCell: {
  /**
   * The standard cell, the conventional one in the setting `abc`.
   *
   * @example
   * ```ts
   * import { CentredOrthorhombicCell } from 'symcrys';
   *
   * CentredOrthorhombicCell.default(); // => { kind: 'Conventional', orthorhombicSetting: 'Abc' }
   * ```
   */
  default(): CentredOrthorhombicCell;
} = Object.freeze({
  default: () =>
    frozen(call(() => native.centred_orthorhombic_cell_default()) as CentredOrthorhombicCell),
});

/**
 * A cell of a rhombohedral lattice: the primitive rhombohedral cell, a triple hexagonal cell in
 * the obverse or the reverse setting, or a monoclinic cell C₁ to C₃, A₁ to A₃ (ITA 2016 Table
 * 1.5.1.1, pp. 78–80). Its variants are told apart by `kind`. It has no text form: print gives
 * no symbol for all of its cells, and the crate makes up none.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.RhombohedralCell.html |
 * RhombohedralCell} of the crate.
 * @example
 * ```ts
 * import type { RhombohedralCell } from 'symcrys';
 *
 * const cell: RhombohedralCell = { kind: 'Hexagonal', tripleHexagonalCell: 'R2', rhombohedralSetting: 'Reverse' };
 * cell.kind; // => 'Hexagonal'
 * ```
 */
export type RhombohedralCell =
  | {
      /** The primitive rhombohedral cell. */
      readonly kind: 'Rhombohedral';
    }
  | {
      /** A triple hexagonal cell in a setting. */
      readonly kind: 'Hexagonal';
      /** The cell. */
      readonly tripleHexagonalCell: TripleHexagonalCell;
      /** The setting. */
      readonly rhombohedralSetting: RhombohedralSetting;
    }
  | {
      /** The monoclinic cell C₁. */
      readonly kind: 'C1';
    }
  | {
      /** The monoclinic cell C₂. */
      readonly kind: 'C2';
    }
  | {
      /** The monoclinic cell C₃. */
      readonly kind: 'C3';
    }
  | {
      /** The monoclinic cell A₁. */
      readonly kind: 'A1';
    }
  | {
      /** The monoclinic cell A₂. */
      readonly kind: 'A2';
    }
  | {
      /** The monoclinic cell A₃. */
      readonly kind: 'A3';
    };

/** The functions of {@link RhombohedralCell}, each the crate's. */
export const RhombohedralCell: {
  /**
   * The standard cell, the triple hexagonal cell R₁ in the obverse setting.
   *
   * @example
   * ```ts
   * import { RhombohedralCell } from 'symcrys';
   *
   * RhombohedralCell.default(); // => { kind: 'Hexagonal', tripleHexagonalCell: 'R1', rhombohedralSetting: 'Obverse' }
   * ```
   */
  default(): RhombohedralCell;
} = Object.freeze({
  default: () => frozen(call(() => native.rhombohedral_cell_default()) as RhombohedralCell),
});

/**
 * A cell of a Bravais lattice of three dimensions: the variant is the lattice, its field the
 * cell, named after its type; the variants are told apart by `kind`. Each cell has its basis in
 * the conventional cell of the standard setting, and the change from one cell to another is
 * computed exactly (ITA 2016 Table 1.5.1.1, pp. 77–80). It has no text form: print gives no
 * symbol for all of its cells, and the crate makes up none.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/lattices/enum.LatticeCell.html |
 * LatticeCell} of the crate.
 * @example
 * ```ts
 * import { LatticeCell } from 'symcrys';
 *
 * const cell: LatticeCell = { kind: 'CF', centredCubicCell: 'Primitive' };
 * LatticeCell.lattice(cell); // => 'CF'
 * ```
 */
export type LatticeCell =
  | {
      /** The triclinic lattice aP. */
      readonly kind: 'AP';
    }
  | {
      /** The primitive monoclinic lattice mP. */
      readonly kind: 'MP';
      /** The cell. */
      readonly monoclinicCell: MonoclinicCell;
    }
  | {
      /** The centred monoclinic lattice mS. */
      readonly kind: 'MS';
      /** The cell. */
      readonly monoclinicCell: MonoclinicCell;
    }
  | {
      /** The primitive orthorhombic lattice oP. */
      readonly kind: 'OP';
      /** The setting. */
      readonly orthorhombicSetting: OrthorhombicSetting;
    }
  | {
      /** The base-centred orthorhombic lattice oS. */
      readonly kind: 'OS';
      /** The setting. */
      readonly orthorhombicSetting: OrthorhombicSetting;
    }
  | {
      /** The body-centred orthorhombic lattice oI. */
      readonly kind: 'OI';
      /** The cell. */
      readonly centredOrthorhombicCell: CentredOrthorhombicCell;
    }
  | {
      /** The face-centred orthorhombic lattice oF. */
      readonly kind: 'OF';
      /** The cell. */
      readonly centredOrthorhombicCell: CentredOrthorhombicCell;
    }
  | {
      /** The primitive tetragonal lattice tP. */
      readonly kind: 'TP';
      /** The cell. */
      readonly primitiveTetragonalCell: PrimitiveTetragonalCell;
    }
  | {
      /** The body-centred tetragonal lattice tI. */
      readonly kind: 'TI';
      /** The cell. */
      readonly bodyCentredTetragonalCell: BodyCentredTetragonalCell;
    }
  | {
      /** The hexagonal lattice hP. */
      readonly kind: 'HP';
      /** The cell. */
      readonly hexagonalCell: HexagonalCell;
    }
  | {
      /** The rhombohedral lattice hR. */
      readonly kind: 'HR';
      /** The cell. */
      readonly rhombohedralCell: RhombohedralCell;
    }
  | {
      /** The primitive cubic lattice cP. */
      readonly kind: 'CP';
    }
  | {
      /** The body-centred cubic lattice cI. */
      readonly kind: 'CI';
      /** The cell. */
      readonly centredCubicCell: CentredCubicCell;
    }
  | {
      /** The face-centred cubic lattice cF. */
      readonly kind: 'CF';
      /** The cell. */
      readonly centredCubicCell: CentredCubicCell;
    };

/** The functions of {@link LatticeCell}, each the crate's. */
export const LatticeCell: {
  /**
   * The Bravais lattice of the cell.
   *
   * @throws TypeError where `x` is no `LatticeCell`.
   * @example
   * ```ts
   * import { LatticeCell } from 'symcrys';
   *
   * LatticeCell.lattice({ kind: 'TI', bodyCentredTetragonalCell: 'F1' }); // => 'TI'
   * ```
   */
  lattice(x: LatticeCell): BravaisLattice;
  /**
   * The basis of the cell in the conventional cell of the standard setting, its vectors as
   * columns.
   *
   * @throws TypeError where `x` is no `LatticeCell`.
   * @example
   * ```ts
   * import { LatticeCell } from 'symcrys';
   *
   * // The primitive cell of cF: (b + c)/2, (a + c)/2, (a + b)/2 (ITA 2016 Table 1.5.1.1, p. 77).
   * const basis = LatticeCell.basis({ kind: 'CF', centredCubicCell: 'Primitive' });
   * basis.map((row) => row.map(String)); // => [['0', '1/2', '1/2'], ['1/2', '0', '1/2'], ['1/2', '1/2', '0']]
   * ```
   */
  basis(x: LatticeCell): readonly (readonly Rational[])[];
  /**
   * The change of basis from the cell `x` to the cell `to` of the same lattice, P = B⁻¹·B′ of
   * their bases, exact.
   *
   * @throws TypeError where `x` or `to` is no `LatticeCell`; a {@link SymcrysError} of the kind
   * `InvalidInput` for cells of different lattices.
   * @example
   * ```ts
   * import { LatticeCell } from 'symcrys';
   *
   * // Primitive rhombohedral cell → triple hexagonal cell R₁, obverse (ITA 2016 Table 1.5.1.1,
   * // row 16, p. 78).
   * const change = LatticeCell.changeTo(
   *   { kind: 'HR', rhombohedralCell: { kind: 'Rhombohedral' } },
   *   { kind: 'HR', rhombohedralCell: { kind: 'Hexagonal', tripleHexagonalCell: 'R1', rhombohedralSetting: 'Obverse' } },
   * );
   * change.linearPart().map((row) => row.map(String)); // => [['1', '0', '1'], ['-1', '1', '1'], ['0', '-1', '1']]
   * ```
   */
  changeTo(x: LatticeCell, to: LatticeCell): CoordinateChange;
} = Object.freeze({
  lattice: (x: LatticeCell) => call(() => native.lattice_cell_lattice(x)) as BravaisLattice,
  basis: (x: LatticeCell) => Flat.read(call(() => native.lattice_cell_basis(x)), (r) => r.rationalRows()),
  changeTo: (x: LatticeCell, to: LatticeCell) =>
    Flat.read(call(() => native.lattice_cell_change_to(x, to)), readChange),
});

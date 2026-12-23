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
 * A parameter of a unit cell: the length of an edge, a, b or c, or an angle between two edges, α
 * between b and c, β between a and c, γ between a and b.
 *
 * A string, `'A'`, `'B'`, `'C'`, `'Alpha'`, `'Beta'` or `'Gamma'`; {@link CellParameter.parse}
 * makes it from its symbol or, for an angle, its name, `α` or `alpha`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-parameters-of-a-cell-and-their-restrictions | The parameters of a cell and their restrictions}.
 *
 * @example
 * ```ts
 * import { CellParameter } from 'symcrys';
 *
 * const parameter: CellParameter = 'Gamma';
 * CellParameter.symbol(parameter); // => 'γ'
 * ```
 */
export type CellParameter = 'A' | 'B' | 'C' | 'Alpha' | 'Beta' | 'Gamma';

/** The functions of {@link CellParameter}. */
export const CellParameter: {
  /**
   * The six parameters: a, b, c, α, β, γ.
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
   * The symbol: `a`, `b`, `c`, `α`, `β` or `γ`.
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
   * Writes the parameter as its symbol, which {@link CellParameter.parse} reads.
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
   * Reads the symbol, `a`, `b`, `c`, `α`, `β` or `γ`, or the name of an angle, `alpha`, `beta` or
   * `gamma`, in any case and with white space around it.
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
   * Compares two parameters in the order of {@link CellParameter.ALL}: -1, 0 or 1.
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
 * An angle between two edges of a unit cell: α between b and c, β between a and c, γ between a and
 * b.
 *
 * A string, `'Alpha'`, `'Beta'` or `'Gamma'`, and a {@link CellParameter} as well;
 * {@link CellAngle.parse} makes it from its symbol or its name, `γ` or `gamma`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-parameters-of-a-cell-and-their-restrictions | The parameters of a cell and their restrictions}.
 *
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

/** The functions of {@link CellAngle}. */
export const CellAngle: {
  /**
   * The three angles: α, β, γ.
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
   * The symbol: `α`, `β` or `γ`.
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
   * Writes the angle as its symbol, which {@link CellAngle.parse} reads.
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
   * Reads the symbol, `α`, `β` or `γ`, or the name, `alpha`, `beta` or `gamma`, in any case and
   * with white space around it.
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
   * Compares two angles in the order of {@link CellAngle.ALL}: -1, 0 or 1.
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
 * What a point group in a setting fixes of the parameters of its conventional cell, and what is
 * left to be determined.
 *
 * For a tetragonal crystal, a and c are to be determined, a = b, and the three angles are 90°. The
 * cell is that of the axes of the setting, for a trigonal group hexagonal or rhombohedral ones.
 * Each list is in the order a, b, c, α, β, γ. Given by {@link Setting.cellRestrictions}.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-parameters-of-a-cell-and-their-restrictions | The parameters of a cell and their restrictions}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#classifications | Classifications}.
 *
 * @example
 * ```ts
 * import { CrystalClass } from 'symcrys';
 * import type { CellRestrictions } from 'symcrys';
 *
 * const tetragonal: CellRestrictions = CrystalClass.of('4/mmm').standardSetting().cellRestrictions();
 * tetragonal.parameters; // => ['A', 'C']
 * tetragonal.equalParameters; // => [['A', 'B']]
 * tetragonal.fixedAngles; // => [['Alpha', 90], ['Beta', 90], ['Gamma', 90]]
 * ```
 */
export interface CellRestrictions {
  /** The parameters left to be determined, such as a and c of a tetragonal cell. */
  readonly parameters: readonly CellParameter[];
  /** The sets of parameters that are equal, such as a and b of a tetragonal cell. */
  readonly equalParameters: readonly (readonly CellParameter[])[];
  /**
   * The angles that are fixed, each with its value in degrees, such as γ = 120° of a hexagonal
   * cell.
   */
  readonly fixedAngles: readonly (readonly [CellAngle, number])[];
  /**
   * The angles that by convention are chosen to be at least 90°, such as β of a monoclinic cell
   * with unique axis b.
   */
  readonly nonAcuteAngles: readonly CellAngle[];
}

/**
 * One of the 14 Bravais lattices of space, by its symbol, such as `hR` or `cF`: a letter for the
 * crystal family and a letter for the centring.
 *
 * The first letter is `a` triclinic, `m` monoclinic, `o` orthorhombic, `t` tetragonal, `h`
 * hexagonal or `c` cubic; the second `P` primitive, `S` centred on one pair of faces, `I` body
 * centred, `F` centred on all faces or `R` rhombohedral. A string, the symbol in upper case, such
 * as `'HR'`; {@link BravaisLattice.symbol} gives the symbol, {@link BravaisLattice.parse} reads it.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices | Lattice systems and Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#classifications | Classifications}.
 *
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

/** The functions of {@link BravaisLattice}. */
export const BravaisLattice: {
  /**
   * The 14 lattices, from triclinic to cubic.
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
   * The symbol, such as `mS`.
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
   * Whether the conventional cell holds lattice points besides its corners: `false` for `aP`, `mP`,
   * `oP`, `tP`, `hP` and `cP`, `true` for the others.
   *
   * The conventional cell of `hR` is the triple hexagonal cell R₁, so that `hR` is centred.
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
   * The conventional cell of the lattice in its standard setting: for a monoclinic lattice with
   * unique axis b and cell choice 1, for `hR` the triple hexagonal cell R₁, obverse.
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
   * Writes the lattice as its symbol, which {@link BravaisLattice.parse} reads.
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
   * Reads the symbol, such as `hR`, with white space around it. Its case counts: `mP` is a lattice
   * of space, `mp` one of the plane.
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
 * One of the 5 Bravais lattices of the plane, by its symbol: `mp` oblique, `op` rectangular, `oc`
 * rectangular and centred, `tp` square, `hp` hexagonal.
 *
 * {@link PlaneGroup.bravaisLattice} gives the lattice of a plane group. A string, the symbol with
 * its first letter in upper case, such as `'Oc'`; {@link PlaneBravaisLattice.symbol} gives the
 * symbol, {@link PlaneBravaisLattice.parse} reads it.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices | Lattice systems and Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#classifications | Classifications}.
 *
 * @example
 * ```ts
 * import { PlaneBravaisLattice } from 'symcrys';
 *
 * const lattice: PlaneBravaisLattice = 'Oc';
 * PlaneBravaisLattice.isCentred(lattice); // => true
 * ```
 */
export type PlaneBravaisLattice = 'Mp' | 'Op' | 'Oc' | 'Tp' | 'Hp';

/** The functions of {@link PlaneBravaisLattice}. */
export const PlaneBravaisLattice: {
  /**
   * The 5 lattices, `mp`, `op`, `oc`, `tp` and `hp`.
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
   * The symbol, such as `oc`.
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
   * Whether the conventional cell holds a lattice point at its centre: `true` for `oc` alone.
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
   * Writes the lattice as its symbol, which {@link PlaneBravaisLattice.parse} reads.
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
   * Reads the symbol, such as `oc`, with white space around it. Its case counts: `mp` is a lattice
   * of the plane, `mP` one of space.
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
 * The axes on which a setting describes a trigonal or hexagonal group of space: hexagonal or
 * rhombohedral ones.
 *
 * Hexagonal axes have c along the threefold or sixfold axis, and a and b of equal length normal to
 * it, at 120° to each other. Rhombohedral axes have equal lengths and equal angles, and the
 * threefold axis turns them into one another; only trigonal groups have settings on them. It
 * selects a setting (`settingWith({ axes })`). A string, `'Hexagonal'` or `'Rhombohedral'`;
 * {@link AxialSystem.parse} makes it from its text, `rhombohedral axes`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-conventional-coordinate-system-of-a-setting | The conventional coordinate system of a setting}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#classifications | Classifications}.
 *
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

/** The functions of {@link AxialSystem}. */
export const AxialSystem: {
  /**
   * The two kinds of axes, hexagonal and rhombohedral.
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
   * Writes `hexagonal axes` or `rhombohedral axes`, as the text of a setting does, which
   * {@link AxialSystem.parse} reads.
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
   * Reads `hexagonal axes` or `rhombohedral axes`, in any case, with any white space around the
   * words and white space or a `-` between them.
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
 * A lattice system of space: the Bravais lattices that have the same point symmetry, the holohedry.
 *
 * It belongs to a lattice, not to the axes on which it is described: a lattice `hR` is rhombohedral
 * on hexagonal axes too. A crystal is classified by its own symmetry, in a {@link CrystalSystem}; a
 * trigonal crystal has a hexagonal or a rhombohedral lattice ({@link CrystalClass.latticeSystems}).
 * A string such as `'Rhombohedral'`; {@link LatticeSystem.parse} makes it from its name,
 * `rhombohedral`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices | Lattice systems and Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#classifications | Classifications}.
 *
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

/** The functions of {@link LatticeSystem}. */
export const LatticeSystem: {
  /**
   * The seven lattice systems, from triclinic to cubic.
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
   * The Bravais lattices of the system, such as `cP`, `cI` and `cF` of the cubic one.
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
   * Compares two lattice systems in the order of {@link LatticeSystem.ALL}: -1, 0 or 1.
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
   * The holohedry, the point symmetry of the lattices of the system: `-1`, `2/m`, `mmm`, `4/mmm`,
   * `6/mmm`, `-3m` (rhombohedral) or `m-3m`.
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
   * Writes the name in lower case, `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`,
   * `hexagonal`, `rhombohedral` or `cubic`, which {@link LatticeSystem.parse} reads.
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
   * Reads the name, such as `rhombohedral`, and `anorthic` for the triclinic system, in any case
   * and with white space around it.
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
 * A lattice system of the plane: the Bravais lattices that have the same point symmetry, the
 * holohedry.
 *
 * A crystal of the plane is classified by its own symmetry, in a {@link PlaneCrystalSystem}; it has
 * a lattice of the lattice system of the same name. A string such as `'Rectangular'`;
 * {@link PlaneLatticeSystem.parse} makes it from its name, `rectangular`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#lattice-systems-and-bravais-lattices | Lattice systems and Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#classifications | Classifications}.
 *
 * @example
 * ```ts
 * import { PlaneLatticeSystem } from 'symcrys';
 *
 * const system: PlaneLatticeSystem = 'Rectangular';
 * PlaneLatticeSystem.bravaisLattices(system); // => ['Op', 'Oc']
 * ```
 */
export type PlaneLatticeSystem = 'Oblique' | 'Rectangular' | 'Square' | 'Hexagonal';

/** The functions of {@link PlaneLatticeSystem}. */
export const PlaneLatticeSystem: {
  /**
   * The four lattice systems, from oblique to hexagonal.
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
   * The Bravais lattices of the system, such as `op` and `oc` of the rectangular one.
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
   * Compares two lattice systems in the order of {@link PlaneLatticeSystem.ALL}: -1, 0 or 1.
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
   * The holohedry, the point symmetry of the lattices of the system: `2`, `2mm`, `4mm` or `6mm`.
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
   * Writes the name in lower case, `oblique`, `rectangular`, `square` or `hexagonal`, which
   * {@link PlaneLatticeSystem.parse} reads.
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
   * Reads the name, such as `rectangular`, in any case and with white space around it.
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
 * One of the three choices of the edges normal to the unique axis of a monoclinic cell, numbered 1
 * (the standard), 2 and 3.
 *
 * They give the centred lattice `mS` a cell of another centring each: C, A and I with unique axis
 * b; A, B and I with unique axis c; B, C and I with unique axis a. A string, `'One'`, `'Two'` or
 * `'Three'`; {@link CellChoice.from} makes it from its number, {@link CellChoice.parse} from the
 * number as a text.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
 * @example
 * ```ts
 * import { CellChoice } from 'symcrys';
 *
 * const choice: CellChoice = 'Two';
 * CellChoice.number(choice); // => 2
 * ```
 */
export type CellChoice = 'One' | 'Two' | 'Three';

/** The functions of {@link CellChoice}. */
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
   * The number: 1, 2 or 3.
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
   * The cell choice of the number 1, 2 or 3.
   *
   * @throws TypeError where `n` is no integer; a `RangeError` for any other integer.
   * @example
   * ```ts
   * import { CellChoice } from 'symcrys';
   *
   * CellChoice.from(1); // => 'One'
   * ```
   */
  from(n: number): CellChoice;
  /**
   * Writes the number, `1`, `2` or `3`, which {@link CellChoice.parse} reads.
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
   * Reads the number, `1`, `2` or `3`, with white space around it.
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
 * The unique axis of a monoclinic cell, the one along the twofold axis or normal to the mirror
 * plane: a, b (the standard) or c.
 *
 * It selects a setting of a monoclinic group (`settingWith({ uniqueAxis })`) and a cell of a
 * monoclinic lattice ({@link MonoclinicCell}). A string, `'A'`, `'B'` or `'C'`;
 * {@link UniqueAxis.parse} makes it from its letter, `c`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
 * @example
 * ```ts
 * import { UniqueAxis } from 'symcrys';
 *
 * const axis: UniqueAxis = 'C';
 * UniqueAxis.letter(axis); // => 'c'
 * ```
 */
export type UniqueAxis = 'A' | 'B' | 'C';

/** The functions of {@link UniqueAxis}. */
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
   * The letter: `a`, `b` or `c`.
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
   * Writes the letter, `a`, `b` or `c`, which {@link UniqueAxis.parse} reads.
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
   * Reads the letter, `a`, `b` or `c`, in any case and with white space around it.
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
   * The standard, unique axis b.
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
 * One of the six ways to name the axes of an orthorhombic cell.
 *
 * Its symbol gives the new axes a′, b′, c′ in the standard axes a, b, c, a reversed one with `-`:
 * `cab` is a′ = c, b′ = a, c′ = b, and `ba-c` is a′ = b, b′ = a, c′ = −c. A string, such as
 * `'BaMinusC'` for `ba-c`; {@link OrthorhombicSetting.symbol} gives the symbol,
 * {@link OrthorhombicSetting.parse} reads it.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
 * @example
 * ```ts
 * import { OrthorhombicSetting } from 'symcrys';
 *
 * const setting: OrthorhombicSetting = 'BaMinusC';
 * OrthorhombicSetting.symbol(setting); // => 'ba-c'
 * ```
 */
export type OrthorhombicSetting = 'Abc' | 'BaMinusC' | 'Cab' | 'MinusCba' | 'Bca' | 'AMinusCb';

/** The functions of {@link OrthorhombicSetting}. */
export const OrthorhombicSetting: {
  /**
   * The six settings, the standard `abc` first.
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
   * The matrix whose columns are the axes a′, b′, c′ of the setting in the standard axes a, b, c.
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
   * The symbol, such as `ba-c`.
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
   * Writes the setting as its symbol, which {@link OrthorhombicSetting.parse} reads.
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
   * Reads the symbol, such as `ba-c`, in any case and with white space around it, but none in place
   * of its `-`, which is a sign.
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
 * How the triple hexagonal cell of a rhombohedral lattice `hR` is centred: obverse (the standard)
 * or reverse.
 *
 * The obverse cell has lattice points at 0, 0, 0; 2/3, 1/3, 1/3 and 1/3, 2/3, 2/3, the reverse one,
 * with the axes −a, −b, c of the obverse cell, at 0, 0, 0; 1/3, 2/3, 1/3 and 2/3, 1/3, 2/3. A
 * string, `'Obverse'` or `'Reverse'`; {@link RhombohedralSetting.parse} makes it from its name,
 * `reverse`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
 * @example
 * ```ts
 * import { RhombohedralSetting } from 'symcrys';
 *
 * const setting: RhombohedralSetting = 'Reverse';
 * RhombohedralSetting.format(setting); // => 'reverse'
 * ```
 */
export type RhombohedralSetting = 'Obverse' | 'Reverse';

/** The functions of {@link RhombohedralSetting}. */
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
   * Writes `obverse` or `reverse`, which {@link RhombohedralSetting.parse} reads.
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
   * Reads `obverse` or `reverse`, in any case and with white space around it.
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
 * One of the three triple hexagonal cells R₁, R₂, R₃ of a rhombohedral lattice `hR`, which have the
 * axis c in common.
 *
 * In the axes of R₁ (the standard), R₂ has a′ = b, b′ = −a − b and R₃ a′ = −a − b, b′ = a. Whether
 * the cell is obverse or reverse, a {@link RhombohedralSetting} says. A string, `'R1'`, `'R2'` or
 * `'R3'`; {@link TripleHexagonalCell.parse} makes it from its name, `R1`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
 * @example
 * ```ts
 * import { TripleHexagonalCell } from 'symcrys';
 *
 * const cell: TripleHexagonalCell = 'R2';
 * cell === TripleHexagonalCell.default(); // => false
 * ```
 */
export type TripleHexagonalCell = 'R1' | 'R2' | 'R3';

/** The functions of {@link TripleHexagonalCell}. */
export const TripleHexagonalCell: {
  /**
   * The three cells, R₁, R₂ and R₃.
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
   * Writes `R1`, `R2` or `R3`, which {@link TripleHexagonalCell.parse} reads.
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
   * Reads `R1`, `R2` or `R3`, in any case and with white space around it, the number also as a
   * subscript (`R₁`).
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
 * A cell of a primitive tetragonal lattice `tP`: the conventional cell, or a C-centred cell C₁ or
 * C₂ of twice its volume.
 *
 * C₁ has the axes a′ = a − b, b′ = a + b, c′ = c, C₂ a′ = a + b, b′ = −a + b, c′ = c. A string,
 * `'Conventional'`, `'C1'` or `'C2'`; {@link PrimitiveTetragonalCell.parse} makes it from its name,
 * `conventional` or `C1`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
 * @example
 * ```ts
 * import { PrimitiveTetragonalCell } from 'symcrys';
 *
 * const cell: PrimitiveTetragonalCell = 'C1';
 * cell === PrimitiveTetragonalCell.default(); // => false
 * ```
 */
export type PrimitiveTetragonalCell = 'Conventional' | 'C1' | 'C2';

/** The functions of {@link PrimitiveTetragonalCell}. */
export const PrimitiveTetragonalCell: {
  /**
   * The three cells, the conventional one first.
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
   * Writes `conventional`, `C1` or `C2`, which {@link PrimitiveTetragonalCell.parse} reads.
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
   * Reads `conventional`, `C1` or `C2`, in any case and with white space around it, the number also
   * as a subscript (`C₁`).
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
 * A cell of a body-centred tetragonal lattice `tI`: the conventional cell, an F-centred cell F₁ or
 * F₂ of twice its volume, or a primitive cell.
 *
 * F₁ has the axes a′ = a − b, b′ = a + b, c′ = c, F₂ a′ = a + b, b′ = −a + b, c′ = c; the primitive
 * cell has a′ = (−a + b + c)/2, b′ = (a − b + c)/2, c′ = (a + b − c)/2. A string, `'Conventional'`,
 * `'F1'`, `'F2'` or `'Primitive'`; {@link BodyCentredTetragonalCell.parse} makes it from its name,
 * `conventional` or `F1`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
 * @example
 * ```ts
 * import { BodyCentredTetragonalCell } from 'symcrys';
 *
 * const cell: BodyCentredTetragonalCell = 'F2';
 * cell === BodyCentredTetragonalCell.default(); // => false
 * ```
 */
export type BodyCentredTetragonalCell = 'Conventional' | 'F1' | 'F2' | 'Primitive';

/** The functions of {@link BodyCentredTetragonalCell}. */
export const BodyCentredTetragonalCell: {
  /**
   * The four cells, the conventional one first.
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
   * Writes `conventional`, `F1`, `F2` or `primitive`, which {@link BodyCentredTetragonalCell.parse}
   * reads.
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
   * Reads `conventional`, `F1`, `F2` or `primitive`, in any case and with white space around it,
   * the number also as a subscript (`F₁`).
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
 * A cell of a hexagonal lattice `hP`: the conventional cell, or one of the larger cells C₁ to C₃,
 * H₁ to H₃, D₁ and D₂.
 *
 * - C₁, C₂ and C₃ are orthohexagonal, C-centred with right angles, and have c′ = c:
 *   C₁ a′ = a, b′ = a + 2b; C₂ a′ = a + b, b′ = −a + b; C₃ a′ = b, b′ = −2a − b.
 * - H₁, H₂ and H₃ are triple hexagonal and have c′ = c:
 *   H₁ a′ = a − b, b′ = a + 2b; H₂ a′ = 2a + b, b′ = −a + b; H₃ a′ = a + 2b, b′ = −2a − b.
 * - D₁ and D₂ are triple rhombohedral:
 *   D₁ a′ = a + c, b′ = b + c, c′ = −a − b + c; D₂ a′ = −a + c, b′ = −b + c, c′ = a + b + c.
 *
 * A string such as `'Conventional'` or `'H1'`; {@link HexagonalCell.parse} makes it from its name,
 * `conventional` or `H1`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
 * @example
 * ```ts
 * import { HexagonalCell } from 'symcrys';
 *
 * const cell: HexagonalCell = 'H1';
 * cell === HexagonalCell.default(); // => false
 * ```
 */
export type HexagonalCell = 'Conventional' | 'C1' | 'C2' | 'C3' | 'H1' | 'H2' | 'H3' | 'D1' | 'D2';

/** The functions of {@link HexagonalCell}. */
export const HexagonalCell: {
  /**
   * The nine cells, the conventional one first.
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
   * Writes `conventional`, `C1` to `C3`, `H1` to `H3`, `D1` or `D2`, which
   * {@link HexagonalCell.parse} reads.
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
   * Reads `conventional`, `C1` to `C3`, `H1` to `H3`, `D1` or `D2`, in any case and with white
   * space around it, the number also as a subscript (`H₁`).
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
 * A cell of a centred cubic lattice, `cI` or `cF`: the conventional cell or a primitive cell.
 *
 * The primitive cell has for `cI` the axes a′ = (−a + b + c)/2, b′ = (a − b + c)/2,
 * c′ = (a + b − c)/2, for `cF` a′ = (b + c)/2, b′ = (a + c)/2, c′ = (a + b)/2. A string,
 * `'Conventional'` or `'Primitive'`; {@link CentredCubicCell.parse} makes it from its name,
 * `primitive`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
 * @example
 * ```ts
 * import { CentredCubicCell } from 'symcrys';
 *
 * const cell: CentredCubicCell = 'Primitive';
 * cell === CentredCubicCell.default(); // => false
 * ```
 */
export type CentredCubicCell = 'Conventional' | 'Primitive';

/** The functions of {@link CentredCubicCell}. */
export const CentredCubicCell: {
  /**
   * The two cells, conventional and primitive.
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
   * Writes `conventional` or `primitive`, which {@link CentredCubicCell.parse} reads.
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
   * Reads `conventional` or `primitive`, in any case and with white space around it.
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
 * A cell of a monoclinic lattice, given by its unique axis and its cell choice.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
 * @example
 * ```ts
 * import type { MonoclinicCell } from 'symcrys';
 *
 * const cell: MonoclinicCell = { uniqueAxis: 'C', cellChoice: 'Two' };
 * cell.uniqueAxis; // => 'C'
 * ```
 */
export interface MonoclinicCell {
  /** The unique axis. */
  readonly uniqueAxis: UniqueAxis;
  /** The cell choice. */
  readonly cellChoice: CellChoice;
}

/** The functions of {@link MonoclinicCell}. */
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
 * A cell of a centred orthorhombic lattice, `oI` or `oF`: the conventional cell in one of the six
 * settings, or a primitive cell.
 *
 * The primitive cell is that of the setting `abc`: for `oI` a′ = (−a + b + c)/2,
 * b′ = (a − b + c)/2, c′ = (a + b − c)/2, for `oF` a′ = (b + c)/2, b′ = (a + c)/2, c′ = (a + b)/2.
 * The `kind` of the object tells the two apart.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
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
      /** The primitive cell of the setting `abc`. */
      readonly kind: 'Primitive';
    };

/** The functions of {@link CentredOrthorhombicCell}. */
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
 * A cell of a rhombohedral lattice `hR`: the primitive cell of rhombohedral axes, a triple
 * hexagonal cell R₁ to R₃, or a centred monoclinic cell C₁ to C₃, A₁ to A₃.
 *
 * In the axes a, b, c of the triple hexagonal cell R₁, obverse, the primitive cell has
 * a′ = (2a + b + c)/3, b′ = (−a + b + c)/3, c′ = (−a − 2b + c)/3, and the C-centred cells with
 * unique axis b have c′ = c and
 *
 * - C₁: a′ = (2a + b − 2c)/3, b′ = b;
 * - C₂: a′ = (−a + b − 2c)/3, b′ = −a − b;
 * - C₃: a′ = (−a − 2b − 2c)/3, b′ = a.
 *
 * The A-centred cells A₁ to A₃, with unique axis c, are C₁ to C₃ with the axes c′, a′, b′. The
 * International Tables call the three cells of a centring cell choices 1 to 3; unlike those of a
 * {@link CellChoice}, they are centred alike.
 *
 * The `kind` of the object tells the cells apart.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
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
      /** The primitive cell of rhombohedral axes. */
      readonly kind: 'Rhombohedral';
    }
  | {
      /** A triple hexagonal cell, obverse or reverse. */
      readonly kind: 'Hexagonal';
      /** The cell, R₁, R₂ or R₃. */
      readonly tripleHexagonalCell: TripleHexagonalCell;
      /** Whether it is obverse or reverse. */
      readonly rhombohedralSetting: RhombohedralSetting;
    }
  | {
      /** The C-centred monoclinic cell C₁, unique axis b: a′ = (2a + b − 2c)/3, b′ = b, c′ = c. */
      readonly kind: 'C1';
    }
  | {
      /**
       * The C-centred monoclinic cell C₂, unique axis b: a′ = (−a + b − 2c)/3, b′ = −a − b, c′ = c.
       */
      readonly kind: 'C2';
    }
  | {
      /** The C-centred monoclinic cell C₃, unique axis b: a′ = (−a − 2b − 2c)/3, b′ = a, c′ = c. */
      readonly kind: 'C3';
    }
  | {
      /** The A-centred monoclinic cell A₁, unique axis c: the axes c′, a′, b′ of C₁. */
      readonly kind: 'A1';
    }
  | {
      /** The A-centred monoclinic cell A₂, unique axis c: the axes c′, a′, b′ of C₂. */
      readonly kind: 'A2';
    }
  | {
      /** The A-centred monoclinic cell A₃, unique axis c: the axes c′, a′, b′ of C₃. */
      readonly kind: 'A3';
    };

/** The functions of {@link RhombohedralCell}. */
export const RhombohedralCell: {
  /**
   * The standard cell, the triple hexagonal cell R₁, obverse.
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
 * A cell of a Bravais lattice of space: it names the lattice and one of its usual cells.
 *
 * One lattice is described in many cells, the conventional one, primitive ones and larger ones;
 * {@link LatticeCell.changeTo} gives the change of coordinates from one to another. The `kind` of
 * the object is the lattice, its other property the cell; {@link BravaisLattice.conventionalCell}
 * gives the conventional cell of a lattice.
 *
 * The cells are those of the International Tables, which list the main changes between them.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices | The cells of the Bravais lattices}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates | Changes of coordinates}.
 *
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

/** The functions of {@link LatticeCell}. */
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
   * The basis vectors of the cell, the columns of the matrix, in the axes a, b, c of the
   * conventional cell of the lattice in its standard setting.
   *
   * @throws TypeError where `x` is no `LatticeCell`.
   * @example
   * ```ts
   * import { LatticeCell } from 'symcrys';
   *
   * // The primitive cell of cF: (b + c)/2, (a + c)/2, (a + b)/2.
   * const basis = LatticeCell.basis({ kind: 'CF', centredCubicCell: 'Primitive' });
   * basis.map((row) => row.map(String)); // => [['0', '1/2', '1/2'], ['1/2', '0', '1/2'], ['1/2', '1/2', '0']]
   * ```
   */
  basis(x: LatticeCell): readonly (readonly Rational[])[];
  /**
   * The change of coordinates from the cell `x` to the cell `to` of the same lattice, exact and
   * with the same origin.
   *
   * Its linear part P gives the axes of `to` in those of `x`, (a′, b′, c′) = (a, b, c)·P; the
   * change back is `LatticeCell.changeTo(to, x)`.
   *
   * @throws TypeError where `x` or `to` is no `LatticeCell`; a {@link SymcrysError} of the kind
   * `InvalidInput` for cells of different lattices.
   * @example
   * ```ts
   * import { LatticeCell } from 'symcrys';
   *
   * // From the primitive rhombohedral cell to the triple hexagonal cell R₁, obverse.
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

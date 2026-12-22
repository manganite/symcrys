// The vocabulary of the point groups (`crates/MAPPING.md`, the modules `crystal_classes`,
// `plane_point_groups` and `line_point_groups`, and `TensorProperty`): the crystal systems and
// crystal families of space and of the plane, the types of crystal forms, the condition on (hhl)
// and the tensor properties, enumerations of rule E, unions of the names of the variants of the
// crate, generated from it (`scripts/members.mjs`), with their functions; the eigensymmetry of
// rule D, a union told apart by `kind`. Every function is the crate's. The vocabulary of the
// lattices (`crates/MAPPING.md`, the module `lattices`) is that of `cells.ts`.

import * as native from '../pkg/symcrys_wasm.js';
import type { LatticeSystem, PlaneLatticeSystem } from './cells.js';
import { call } from './errors.js';
import type { CrystalClass, LinePointGroup, PlanePointGroup } from './keys.js';
import { CrystalClass as CrystalClassType, crystalClassOf, keyArgument, linePointGroupOf, planePointGroupOf } from './keys.js';
import * as members from './members.js';
import { specOf } from './tensors.js';
import type { TensorSpec } from './tensors.js';
import { jsonObject } from './values.js';

/**
 * A crystal system of three dimensions (ITA 2016 § 1.3.4.4.3 and Table 1.3.4.2, p. 39; Table
 * 2.1.1.1, p. 143), by the name of its variant: a classification of the point groups by the Bravais
 * types of lattices on which they act.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.CrystalSystem.html |
 * CrystalSystem} of the crate.
 * @example
 * ```ts
 * import { CrystalSystem } from 'symcrys';
 *
 * const system: CrystalSystem = 'Trigonal';
 * CrystalSystem.crystalFamily(system); // => 'Hexagonal'
 * ```
 */
export type CrystalSystem =
  | 'Triclinic' | 'Monoclinic' | 'Orthorhombic' | 'Tetragonal' | 'Trigonal' | 'Hexagonal' | 'Cubic';

/** The functions of {@link CrystalSystem}, each the crate's. */
export const CrystalSystem: {
  /**
   * The seven crystal systems, in the order of ITA 2016 Table 3.2.2.1 (p. 738), which
   * {@link CrystalSystem.compare} follows.
   *
   * @example
   * ```ts
   * import { CrystalSystem } from 'symcrys';
   *
   * CrystalSystem.ALL.length; // => 7
   * ```
   */
  readonly ALL: readonly CrystalSystem[];
  /**
   * The crystal family of the system (ITA 2016 Table 2.1.1.1, p. 143): the trigonal and the
   * hexagonal systems form the hexagonal crystal family.
   *
   * @throws TypeError where `x` is no `CrystalSystem`.
   * @example
   * ```ts
   * import { CrystalSystem } from 'symcrys';
   *
   * CrystalSystem.crystalFamily('Cubic'); // => 'Cubic'
   * ```
   */
  crystalFamily(x: CrystalSystem): CrystalFamily;
  /**
   * The lattice systems on whose lattices the classes of the system act (ITA 2016 § 1.3.4.4.2):
   * the hexagonal and the rhombohedral one for the trigonal system.
   *
   * @throws TypeError where `x` is no `CrystalSystem`.
   * @example
   * ```ts
   * import { CrystalSystem } from 'symcrys';
   *
   * CrystalSystem.latticeSystems('Trigonal'); // => ['Hexagonal', 'Rhombohedral']
   * ```
   */
  latticeSystems(x: CrystalSystem): readonly LatticeSystem[];
  /**
   * Compares two systems in the order of Table 3.2.2.1: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `CrystalSystem`.
   * @example
   * ```ts
   * import { CrystalSystem } from 'symcrys';
   *
   * CrystalSystem.compare('Trigonal', 'Hexagonal'); // => -1
   * ```
   */
  compare(a: CrystalSystem, b: CrystalSystem): -1 | 0 | 1;
  /**
   * The text form, `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`, `trigonal`, `hexagonal`
   * or `cubic`, the name that ITA 2016 Table 2.1.1.1 (p. 143) prints, in lower case, which {@link
   * CrystalSystem.parse} reads.
   *
   * @throws TypeError where `x` is no `CrystalSystem`.
   * @example
   * ```ts
   * import { CrystalSystem } from 'symcrys';
   *
   * CrystalSystem.format('Trigonal'); // => 'trigonal'
   * ```
   */
  format(x: CrystalSystem): string;
  /**
   * The member whose text form {@link CrystalSystem.format} writes, read in any case, spaces around
   * it allowed, and the second name that ITA 2016 Table 1.4.1.1 (p. 45) prints beside it,
   * `anorthic` for the triclinic system.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { CrystalSystem } from 'symcrys';
   *
   * CrystalSystem.parse('anorthic'); // => 'Triclinic'
   * ```
   */
  parse(text: string): CrystalSystem;
} = Object.freeze({
  ALL: members.CrystalSystem,
  format: (x: CrystalSystem) => call(() => native.crystal_system_format(x)),
  parse: (text: string) => call(() => native.crystal_system_parse(text)) as CrystalSystem,
  crystalFamily: (x: CrystalSystem) => call(() => native.crystal_system_crystal_family(x)) as CrystalFamily,
  latticeSystems: (x: CrystalSystem) =>
    Object.freeze(call(() => native.crystal_system_lattice_systems(x)) as LatticeSystem[]),
  compare: (a: CrystalSystem, b: CrystalSystem) => call(() => native.crystal_system_compare(a, b)),
});

/**
 * A crystal family of three dimensions (ITA 2016 Table 2.1.1.1, p. 143), by the name of its
 * variant: one per crystal system, but the hexagonal crystal family, which holds the trigonal and
 * the hexagonal crystal system.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.CrystalFamily.html |
 * CrystalFamily} of the crate.
 * @example
 * ```ts
 * import { CrystalFamily } from 'symcrys';
 *
 * const family: CrystalFamily = 'Hexagonal';
 * CrystalFamily.compare(family, 'Cubic'); // => -1
 * ```
 */
export type CrystalFamily =
  | 'Triclinic' | 'Monoclinic' | 'Orthorhombic' | 'Tetragonal' | 'Hexagonal' | 'Cubic';

/** The functions of {@link CrystalFamily}, each the crate's. */
export const CrystalFamily: {
  /**
   * The six crystal families of space, in the order of ITA 2016 Table 2.1.1.1 (p. 143), which
   * {@link CrystalFamily.compare} follows.
   *
   * @example
   * ```ts
   * import { CrystalFamily } from 'symcrys';
   *
   * CrystalFamily.ALL.map(CrystalFamily.symbol); // => ['a', 'm', 'o', 't', 'h', 'c']
   * ```
   */
  readonly ALL: readonly CrystalFamily[];
  /**
   * The symbol of the crystal family (ITA 2016 Table 2.1.1.1, p. 143): `a`, `m`, `o`, `t`, `h` or
   * `c`, the first letter of the symbols of its Bravais lattices.
   *
   * @throws TypeError where `x` is no `CrystalFamily`.
   * @example
   * ```ts
   * import { CrystalFamily } from 'symcrys';
   *
   * CrystalFamily.symbol('Triclinic'); // => 'a'
   * ```
   */
  symbol(x: CrystalFamily): string;
  /**
   * Compares two families in the order of Table 2.1.1.1: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `CrystalFamily`.
   * @example
   * ```ts
   * import { CrystalFamily } from 'symcrys';
   *
   * CrystalFamily.compare('Triclinic', 'Triclinic'); // => 0
   * ```
   */
  compare(a: CrystalFamily, b: CrystalFamily): -1 | 0 | 1;
  /**
   * The text form, `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`, `hexagonal` or `cubic`,
   * the first name that ITA 2016 Table 2.1.1.1 (p. 143) prints, in lower case, which {@link
   * CrystalFamily.parse} reads.
   *
   * @throws TypeError where `x` is no `CrystalFamily`.
   * @example
   * ```ts
   * import { CrystalFamily } from 'symcrys';
   *
   * CrystalFamily.format('Triclinic'); // => 'triclinic'
   * ```
   */
  format(x: CrystalFamily): string;
  /**
   * The member whose text form {@link CrystalFamily.format} writes, read in any case, spaces around
   * it allowed, and the second name that the table prints beside it, `anorthic` for the triclinic
   * family.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { CrystalFamily } from 'symcrys';
   *
   * CrystalFamily.parse('anorthic'); // => 'Triclinic'
   * ```
   */
  parse(text: string): CrystalFamily;
} = Object.freeze({
  ALL: members.CrystalFamily,
  format: (x: CrystalFamily) => call(() => native.crystal_family_format(x)),
  parse: (text: string) => call(() => native.crystal_family_parse(text)) as CrystalFamily,
  symbol: (x: CrystalFamily) => call(() => native.crystal_family_symbol(x)),
  compare: (a: CrystalFamily, b: CrystalFamily) => call(() => native.crystal_family_compare(a, b)),
});

/**
 * A crystal system of the plane (ITA 2016 § 1.3.4.4.3, p. 39; Table 2.1.1.1, p. 143), by the name
 * of its variant: a classification of the plane point groups by the Bravais types of lattices on
 * which they act.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/plane_point_groups/enum.PlaneCrystalSystem.html |
 * PlaneCrystalSystem} of the crate.
 * @example
 * ```ts
 * import { PlanePointGroup } from 'symcrys';
 * import type { PlaneCrystalSystem } from 'symcrys';
 *
 * const system: PlaneCrystalSystem = PlanePointGroup.of('3m').crystalSystem();
 * system; // => 'Hexagonal'
 * ```
 */
export type PlaneCrystalSystem = 'Oblique' | 'Rectangular' | 'Square' | 'Hexagonal';

/** The functions of {@link PlaneCrystalSystem}, each the crate's. */
export const PlaneCrystalSystem: {
  /**
   * The four crystal systems of the plane, in the order of ITA 2016 Table 2.1.1.1 (p. 143), which
   * {@link PlaneCrystalSystem.compare} follows.
   *
   * @example
   * ```ts
   * import { PlaneCrystalSystem } from 'symcrys';
   *
   * PlaneCrystalSystem.ALL; // => ['Oblique', 'Rectangular', 'Square', 'Hexagonal']
   * ```
   */
  readonly ALL: readonly PlaneCrystalSystem[];
  /**
   * Compares two systems of the plane in the order of Table 2.1.1.1: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `PlaneCrystalSystem`.
   * @example
   * ```ts
   * import { PlaneCrystalSystem } from 'symcrys';
   *
   * PlaneCrystalSystem.compare('Square', 'Oblique'); // => 1
   * ```
   */
  compare(a: PlaneCrystalSystem, b: PlaneCrystalSystem): -1 | 0 | 1;
  /**
   * The crystal family of the system of the plane (ITA 2016 Table 2.1.1.1, p. 143): in the plane
   * the family of the name of the system.
   *
   * @throws TypeError where `x` is no `PlaneCrystalSystem`.
   * @example
   * ```ts
   * import { PlaneCrystalSystem } from 'symcrys';
   *
   * PlaneCrystalSystem.crystalFamily('Square'); // => 'Square'
   * ```
   */
  crystalFamily(x: PlaneCrystalSystem): PlaneCrystalFamily;
  /**
   * The lattice systems on whose lattices the groups of the system act (ITA 2016 § 1.3.4.4.2): the
   * one of the name of the system.
   *
   * @throws TypeError where `x` is no `PlaneCrystalSystem`.
   * @example
   * ```ts
   * import { PlaneCrystalSystem } from 'symcrys';
   *
   * PlaneCrystalSystem.latticeSystems('Square'); // => ['Square']
   * ```
   */
  latticeSystems(x: PlaneCrystalSystem): readonly PlaneLatticeSystem[];
  /**
   * The text form, `oblique`, `rectangular`, `square` or `hexagonal`, the name that ITA 2016 Table
   * 2.1.1.1 (p. 143, block "Two dimensions") prints, in lower case, which {@link
   * PlaneCrystalSystem.parse} reads.
   *
   * @throws TypeError where `x` is no `PlaneCrystalSystem`.
   * @example
   * ```ts
   * import { PlaneCrystalSystem } from 'symcrys';
   *
   * PlaneCrystalSystem.format('Rectangular'); // => 'rectangular'
   * ```
   */
  format(x: PlaneCrystalSystem): string;
  /**
   * The member whose text form {@link PlaneCrystalSystem.format} writes, read in any case, spaces
   * around it allowed; the table prints no second name of a crystal system of the plane.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { PlaneCrystalSystem } from 'symcrys';
   *
   * PlaneCrystalSystem.parse('Square'); // => 'Square'
   * ```
   */
  parse(text: string): PlaneCrystalSystem;
} = Object.freeze({
  ALL: members.PlaneCrystalSystem,
  format: (x: PlaneCrystalSystem) => call(() => native.plane_crystal_system_format(x)),
  parse: (text: string) =>
    call(() => native.plane_crystal_system_parse(text)) as PlaneCrystalSystem,
  compare: (a: PlaneCrystalSystem, b: PlaneCrystalSystem) =>
    call(() => native.plane_crystal_system_compare(a, b)),
  crystalFamily: (x: PlaneCrystalSystem) =>
    call(() => native.plane_crystal_system_crystal_family(x)) as PlaneCrystalFamily,
  latticeSystems: (x: PlaneCrystalSystem) =>
    Object.freeze(
      call(() => native.plane_crystal_system_lattice_systems(x)) as PlaneLatticeSystem[],
    ),
});

/**
 * A crystal family of the plane (ITA 2016 Table 2.1.1.1, p. 143), by the name of its variant: in
 * the plane one per crystal system (ITA 2016 § 1.3.4.4.4, p. 40).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/plane_point_groups/enum.PlaneCrystalFamily.html |
 * PlaneCrystalFamily} of the crate.
 * @example
 * ```ts
 * import { PlaneCrystalFamily } from 'symcrys';
 *
 * const family: PlaneCrystalFamily = 'Rectangular';
 * PlaneCrystalFamily.compare(family, 'Hexagonal'); // => -1
 * ```
 */
export type PlaneCrystalFamily = 'Oblique' | 'Rectangular' | 'Square' | 'Hexagonal';

/** The functions of {@link PlaneCrystalFamily}, each the crate's. */
export const PlaneCrystalFamily: {
  /**
   * The four crystal families of the plane, in the order of ITA 2016 Table 2.1.1.1 (p. 143), which
   * {@link PlaneCrystalFamily.compare} follows.
   *
   * @example
   * ```ts
   * import { PlaneCrystalFamily } from 'symcrys';
   *
   * PlaneCrystalFamily.ALL.map(PlaneCrystalFamily.symbol); // => ['m', 'o', 't', 'h']
   * ```
   */
  readonly ALL: readonly PlaneCrystalFamily[];
  /**
   * The symbol of the crystal family of the plane (ITA 2016 Table 2.1.1.1, p. 143, block "Two
   * dimensions"): `m`, `o`, `t` or `h`, the first letter of the symbols of its Bravais lattices.
   *
   * @throws TypeError where `x` is no `PlaneCrystalFamily`.
   * @example
   * ```ts
   * import { PlaneCrystalFamily } from 'symcrys';
   *
   * PlaneCrystalFamily.symbol('Oblique'); // => 'm'
   * ```
   */
  symbol(x: PlaneCrystalFamily): string;
  /**
   * Compares two families of the plane in the order of Table 2.1.1.1: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `PlaneCrystalFamily`.
   * @example
   * ```ts
   * import { PlaneCrystalFamily } from 'symcrys';
   *
   * PlaneCrystalFamily.compare('Square', 'Square'); // => 0
   * ```
   */
  compare(a: PlaneCrystalFamily, b: PlaneCrystalFamily): -1 | 0 | 1;
  /**
   * The text form, `oblique`, `rectangular`, `square` or `hexagonal`, the first name that ITA 2016
   * Table 2.1.1.1 (p. 143, block "Two dimensions") prints, in lower case, which {@link
   * PlaneCrystalFamily.parse} reads.
   *
   * @throws TypeError where `x` is no `PlaneCrystalFamily`.
   * @example
   * ```ts
   * import { PlaneCrystalFamily } from 'symcrys';
   *
   * PlaneCrystalFamily.format('Oblique'); // => 'oblique'
   * ```
   */
  format(x: PlaneCrystalFamily): string;
  /**
   * The member whose text form {@link PlaneCrystalFamily.format} writes, read in any case, spaces
   * around it allowed, and the second name that the table prints beside it, that of the crystal
   * family of space (`monoclinic`, `orthorhombic`, `tetragonal`).
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { PlaneCrystalFamily } from 'symcrys';
   *
   * PlaneCrystalFamily.parse('monoclinic'); // => 'Oblique'
   * ```
   */
  parse(text: string): PlaneCrystalFamily;
} = Object.freeze({
  ALL: members.PlaneCrystalFamily,
  format: (x: PlaneCrystalFamily) => call(() => native.plane_crystal_family_format(x)),
  parse: (text: string) =>
    call(() => native.plane_crystal_family_parse(text)) as PlaneCrystalFamily,
  symbol: (x: PlaneCrystalFamily) => call(() => native.plane_crystal_family_symbol(x)),
  compare: (a: PlaneCrystalFamily, b: PlaneCrystalFamily) =>
    call(() => native.plane_crystal_family_compare(a, b)),
});

/**
 * The condition on the indices of (hhl) that tells apart two types of cubic form of equal faces
 * and eigensymmetry (ITA 2016 Table 3.2.3.2, pp. 762–769), by the name of its variant: |h| < |l|
 * or |h| > |l|.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.HhlCondition.html |
 * HhlCondition} of the crate.
 * @example
 * ```ts
 * import { HhlCondition } from 'symcrys';
 *
 * const condition: HhlCondition = 'HSmaller';
 * HhlCondition.format(condition); // => '|h|<|l|'
 * ```
 */
export type HhlCondition = 'HSmaller' | 'HLarger';

/** The functions of {@link HhlCondition}, each the crate's. */
export const HhlCondition: {
  /**
   * The two conditions, |h| < |l| first, as print lists the forms.
   *
   * @example
   * ```ts
   * import { HhlCondition } from 'symcrys';
   *
   * HhlCondition.ALL.map(HhlCondition.format); // => ['|h|<|l|', '|h|>|l|']
   * ```
   */
  readonly ALL: readonly HhlCondition[];
  /**
   * The text form, `|h|<|l|` or `|h|>|l|`, which {@link HhlCondition.parse} reads.
   *
   * @throws TypeError where `x` is no `HhlCondition`.
   * @example
   * ```ts
   * import { HhlCondition } from 'symcrys';
   *
   * HhlCondition.format('HLarger'); // => '|h|>|l|'
   * ```
   */
  format(x: HhlCondition): string;
  /**
   * The condition of `|h|<|l|` or `|h|>|l|`, spaces allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { HhlCondition } from 'symcrys';
   *
   * HhlCondition.parse('|h| < |l|'); // => 'HSmaller'
   * ```
   */
  parse(text: string): HhlCondition;
} = Object.freeze({
  ALL: members.HhlCondition,
  format: (x: HhlCondition) => call(() => native.hhl_condition_format(x)),
  parse: (text: string) => call(() => native.hhl_condition_parse(text)) as HhlCondition,
});

/**
 * The eigensymmetry of a type of crystal form, the point group of the form as a figure of its own
 * (ITA 2016 § 3.2.1.2.4, p. 723), told apart by `kind`: that of a crystal class, or of a cone
 * (`∞m`, the pedion) or a cylinder (`∞/mm`, the pinacoid).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.Eigensymmetry.html |
 * Eigensymmetry} of the crate.
 * @example
 * ```ts
 * import { CrystalFormType } from 'symcrys';
 *
 * const symmetry = CrystalFormType.eigensymmetry('Cube');
 * symmetry.kind === 'Class' && symmetry.crystalClass.toString(); // => 'm-3m'
 * ```
 */
export type Eigensymmetry =
  | { readonly kind: 'Class'; readonly crystalClass: CrystalClass }
  | { readonly kind: 'Cone' }
  | { readonly kind: 'Cylinder' };

/** An eigensymmetry as the native module writes it, the class by its ordinal; it reads the
 * class by its symbol, as the JSON form writes it. */
type EigensymmetryParts =
  | { readonly kind: 'Class'; readonly crystalClass: number }
  | { readonly kind: 'Cone' }
  | { readonly kind: 'Cylinder' };

/** The eigensymmetry of the parts the crate gave, frozen. */
function eigensymmetryOf(parts: EigensymmetryParts): Eigensymmetry {
  return Object.freeze(
    parts.kind === 'Class'
      ? { kind: 'Class', crystalClass: crystalClassOf(parts.crystalClass) }
      : { kind: parts.kind },
  );
}

/** The parts of an eigensymmetry that a caller passes to `operation`, the class by its symbol: a
 * `TypeError` for a class that is no `CrystalClass`; any other value as it is, for the native
 * module to refuse. */
function eigensymmetryParts(x: unknown, operation: string): unknown {
  if (typeof x === 'object' && x !== null && 'crystalClass' in x) {
    const { crystalClass } = x as { crystalClass: unknown };
    return { ...x, crystalClass: String(keyArgument(crystalClass, CrystalClassType, 'crystalClass of x', operation)) };
  }
  return x;
}

/** The functions of {@link Eigensymmetry}, each the crate's. */
export const Eigensymmetry: {
  /**
   * The text form, the symbol of the class, or `∞m` and `∞/mm`, which
   * {@link Eigensymmetry.parse} reads.
   *
   * @throws TypeError where `x` is no `Eigensymmetry`.
   * @example
   * ```ts
   * import { Eigensymmetry } from 'symcrys';
   *
   * Eigensymmetry.format({ kind: 'Cylinder' }); // => '∞/mm'
   * ```
   */
  format(x: Eigensymmetry): string;
  /**
   * The eigensymmetry of `∞m`, `∞/mm` or the symbol of a crystal class in any orientation
   * (`-62m` is the class `-6m2`).
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { Eigensymmetry } from 'symcrys';
   *
   * const symmetry = Eigensymmetry.parse('-62m');
   * symmetry.kind === 'Class' && String(symmetry.crystalClass); // => '-6m2'
   * Eigensymmetry.parse('∞m'); // => { kind: 'Cone' }
   * ```
   */
  parse(text: string): Eigensymmetry;
  /**
   * Reads the JSON form, the object of its variant with the class by its symbol, back as the
   * eigensymmetry, the class as its singleton.
   *
   * @throws TypeError where `json` is no object of a variant named by `kind` with its fields.
   * @example
   * ```ts
   * import { CrystalClass, Eigensymmetry } from 'symcrys';
   *
   * const json = JSON.stringify({ kind: 'Class', crystalClass: CrystalClass.of('m-3m') });
   * const symmetry = Eigensymmetry.fromJSON(JSON.parse(json));
   * symmetry.kind === 'Class' && symmetry.crystalClass === CrystalClass.of('m-3m'); // => true
   * ```
   */
  fromJSON(json: unknown): Eigensymmetry;
} = Object.freeze({
  format: (x: Eigensymmetry) =>
    call(() => native.eigensymmetry_format(eigensymmetryParts(x, 'Eigensymmetry.format'))),
  parse: (text: string) =>
    eigensymmetryOf(call(() => native.eigensymmetry_parse(text)) as EigensymmetryParts),
  fromJSON: (json: unknown) => {
    const fields = jsonObject(json, 'Eigensymmetry', 'of a variant named by kind', 'Eigensymmetry.fromJSON');
    return eigensymmetryOf(call(() => native.eigensymmetry_from_json(fields)) as EigensymmetryParts);
  },
});

/**
 * One of the 47 types of crystal form of three dimensions (ITA 2016 Table 3.2.1.3, pp. 724–726),
 * by the name of its variant; its text form is the first of its names in the table, in lower case.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.CrystalFormType.html |
 * CrystalFormType} of the crate.
 * @example
 * ```ts
 * import { CrystalFormType } from 'symcrys';
 *
 * const formType: CrystalFormType = 'TetragonalPrism';
 * CrystalFormType.format(formType); // => 'tetragonal prism'
 * CrystalFormType.faces(formType); // => 4
 * ```
 */
export type CrystalFormType =
  | 'Pedion' | 'Pinacoid' | 'Sphenoid' | 'RhombicDisphenoid' | 'RhombicPyramid' | 'RhombicPrism'
  | 'RhombicDipyramid' | 'TetragonalPyramid' | 'TetragonalDisphenoid' | 'TetragonalPrism'
  | 'TetragonalTrapezohedron' | 'DitetragonalPyramid' | 'TetragonalScalenohedron'
  | 'TetragonalDipyramid' | 'DitetragonalPrism' | 'DitetragonalDipyramid' | 'TrigonalPyramid'
  | 'TrigonalPrism' | 'TrigonalTrapezohedron' | 'DitrigonalPyramid' | 'Rhombohedron'
  | 'DitrigonalPrism' | 'HexagonalPyramid' | 'TrigonalDipyramid' | 'HexagonalPrism'
  | 'DitrigonalScalenohedron' | 'HexagonalTrapezohedron' | 'DihexagonalPyramid'
  | 'DitrigonalDipyramid' | 'DihexagonalPrism' | 'HexagonalDipyramid' | 'DihexagonalDipyramid'
  | 'Tetrahedron' | 'Cube' | 'Octahedron' | 'PentagonTritetrahedron' | 'PentagonDodecahedron'
  | 'TetragonTritetrahedron' | 'TrigonTritetrahedron' | 'RhombDodecahedron' | 'Didodecahedron'
  | 'TrigonTrioctahedron' | 'TetragonTrioctahedron' | 'PentagonTrioctahedron' | 'Hexatetrahedron'
  | 'Tetrahexahedron' | 'Hexaoctahedron';

/** The functions of {@link CrystalFormType}, each the crate's. */
export const CrystalFormType: {
  /**
   * The 47 types, in the order of ITA 2016 Table 3.2.1.3.
   *
   * @example
   * ```ts
   * import { CrystalFormType } from 'symcrys';
   *
   * CrystalFormType.ALL.length; // => 47
   * CrystalFormType.ALL[0]; // => 'Pedion'
   * ```
   */
  readonly ALL: readonly CrystalFormType[];
  /**
   * The usual English names, in lower case, in ITA's order, the first the one the type is named
   * after.
   *
   * @throws TypeError where `x` is no `CrystalFormType`.
   * @example
   * ```ts
   * import { CrystalFormType } from 'symcrys';
   *
   * CrystalFormType.names('Cube'); // => ['cube', 'hexahedron']
   * ```
   */
  names(x: CrystalFormType): readonly string[];
  /**
   * The number of faces.
   *
   * @throws TypeError where `x` is no `CrystalFormType`.
   * @example
   * ```ts
   * import { CrystalFormType } from 'symcrys';
   *
   * CrystalFormType.faces('Hexaoctahedron'); // => 48
   * ```
   */
  faces(x: CrystalFormType): number;
  /**
   * The eigensymmetry of the type (ITA 2016 Table 3.2.1.3).
   *
   * @throws TypeError where `x` is no `CrystalFormType`.
   * @example
   * ```ts
   * import { CrystalFormType } from 'symcrys';
   *
   * CrystalFormType.eigensymmetry('Pinacoid'); // => { kind: 'Cylinder' }
   * ```
   */
  eigensymmetry(x: CrystalFormType): Eigensymmetry;
  /**
   * The condition on (hhl) that tells the type apart from another of equal faces and
   * eigensymmetry; `undefined` for most types.
   *
   * @throws TypeError where `x` is no `CrystalFormType`.
   * @example
   * ```ts
   * import { CrystalFormType } from 'symcrys';
   *
   * CrystalFormType.hhlCondition('TrigonTrioctahedron'); // => 'HLarger'
   * CrystalFormType.hhlCondition('Cube'); // => undefined
   * ```
   */
  hhlCondition(x: CrystalFormType): HhlCondition | undefined;
  /**
   * The text form, the key, which {@link CrystalFormType.parse} reads.
   *
   * @throws TypeError where `x` is no `CrystalFormType`.
   * @example
   * ```ts
   * import { CrystalFormType } from 'symcrys';
   *
   * CrystalFormType.format('RhombDodecahedron'); // => 'rhomb-dodecahedron'
   * ```
   */
  format(x: CrystalFormType): string;
  /**
   * The type of one of its names ({@link CrystalFormType.names}), and the pentagon-trioctahedron
   * also of `pentagon-icositetrahedron`, its third name in ITA 2016 Table 3.2.3.2 (p. 767), which
   * is only read; in any case and with any spaces or a `-` between its words, spaces around it
   * allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { CrystalFormType } from 'symcrys';
   *
   * CrystalFormType.parse('Tetragonal prism'); // => 'TetragonalPrism'
   * CrystalFormType.parse('hexahedron'); // => 'Cube'
   * ```
   */
  parse(text: string): CrystalFormType;
  /**
   * Compares two types in the order of {@link CrystalFormType.ALL}: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `CrystalFormType`.
   * @example
   * ```ts
   * import { CrystalFormType } from 'symcrys';
   *
   * CrystalFormType.compare('Cube', 'Pedion'); // => 1
   * ```
   */
  compare(a: CrystalFormType, b: CrystalFormType): -1 | 0 | 1;
} = Object.freeze({
  ALL: members.CrystalFormType,
  names: (x: CrystalFormType) => Object.freeze(call(() => native.crystal_form_type_names(x))),
  faces: (x: CrystalFormType) => call(() => native.crystal_form_type_faces(x)),
  eigensymmetry: (x: CrystalFormType) =>
    eigensymmetryOf(call(() => native.crystal_form_type_eigensymmetry(x)) as EigensymmetryParts),
  hhlCondition: (x: CrystalFormType) =>
    call(() => native.crystal_form_type_hhl_condition(x)) as HhlCondition | undefined,
  format: (x: CrystalFormType) => call(() => native.crystal_form_type_format(x)),
  parse: (text: string) => call(() => native.crystal_form_type_parse(text)) as CrystalFormType,
  compare: (a: CrystalFormType, b: CrystalFormType) =>
    call(() => native.crystal_form_type_compare(a, b)),
});

/**
 * One of the 10 types of edge form of the plane (ITA 2016 Table 3.2.3.1, pp. 742–744), by the
 * name of its variant; its text form is its name in the table, in lower case.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/plane_point_groups/enum.PlaneCrystalFormType.html |
 * PlaneCrystalFormType} of the crate.
 * @example
 * ```ts
 * import { PlaneCrystalFormType } from 'symcrys';
 *
 * const formType: PlaneCrystalFormType = 'Ditrigon';
 * PlaneCrystalFormType.edges(formType); // => 6
 * ```
 */
export type PlaneCrystalFormType =
  | 'SingleEdge' | 'PairOfParallelEdges' | 'PairOfEdges' | 'Rhomb' | 'Square' | 'Ditetragon'
  | 'Trigon' | 'Ditrigon' | 'Hexagon' | 'Dihexagon';

/** The functions of {@link PlaneCrystalFormType}, each the crate's. */
export const PlaneCrystalFormType: {
  /**
   * The 10 types of edge form, in the order of the crate.
   *
   * @example
   * ```ts
   * import { PlaneCrystalFormType } from 'symcrys';
   *
   * PlaneCrystalFormType.ALL.length; // => 10
   * ```
   */
  readonly ALL: readonly PlaneCrystalFormType[];
  /**
   * The usual English names, in lower case, one per type.
   *
   * @throws TypeError where `x` is no `PlaneCrystalFormType`.
   * @example
   * ```ts
   * import { PlaneCrystalFormType } from 'symcrys';
   *
   * PlaneCrystalFormType.names('PairOfParallelEdges'); // => ['pair of parallel edges']
   * ```
   */
  names(x: PlaneCrystalFormType): readonly string[];
  /**
   * The number of edges.
   *
   * @throws TypeError where `x` is no `PlaneCrystalFormType`.
   * @example
   * ```ts
   * import { PlaneCrystalFormType } from 'symcrys';
   *
   * PlaneCrystalFormType.edges('Dihexagon'); // => 12
   * ```
   */
  edges(x: PlaneCrystalFormType): number;
  /**
   * The eigensymmetry of the type, a plane point group.
   *
   * @throws TypeError where `x` is no `PlaneCrystalFormType`.
   * @example
   * ```ts
   * import { PlaneCrystalFormType } from 'symcrys';
   *
   * PlaneCrystalFormType.eigensymmetry('Square').toString(); // => '4mm'
   * ```
   */
  eigensymmetry(x: PlaneCrystalFormType): PlanePointGroup;
  /**
   * The text form, the name, which {@link PlaneCrystalFormType.parse} reads.
   *
   * @throws TypeError where `x` is no `PlaneCrystalFormType`.
   * @example
   * ```ts
   * import { PlaneCrystalFormType } from 'symcrys';
   *
   * PlaneCrystalFormType.format('SingleEdge'); // => 'single edge'
   * ```
   */
  format(x: PlaneCrystalFormType): string;
  /**
   * The type of its name, in any case and with any spaces or a `-` between its words, spaces around
   * it allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { PlaneCrystalFormType } from 'symcrys';
   *
   * PlaneCrystalFormType.parse('Pair of parallel edges'); // => 'PairOfParallelEdges'
   * ```
   */
  parse(text: string): PlaneCrystalFormType;
  /**
   * Compares two types in the order of {@link PlaneCrystalFormType.ALL}: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `PlaneCrystalFormType`.
   * @example
   * ```ts
   * import { PlaneCrystalFormType } from 'symcrys';
   *
   * PlaneCrystalFormType.compare('Square', 'Rhomb'); // => 1
   * ```
   */
  compare(a: PlaneCrystalFormType, b: PlaneCrystalFormType): -1 | 0 | 1;
} = Object.freeze({
  ALL: members.PlaneCrystalFormType,
  names: (x: PlaneCrystalFormType) =>
    Object.freeze(call(() => native.plane_crystal_form_type_names(x))),
  edges: (x: PlaneCrystalFormType) => call(() => native.plane_crystal_form_type_edges(x)),
  eigensymmetry: (x: PlaneCrystalFormType) =>
    planePointGroupOf(call(() => native.plane_crystal_form_type_eigensymmetry(x))),
  format: (x: PlaneCrystalFormType) => call(() => native.plane_crystal_form_type_format(x)),
  parse: (text: string) =>
    call(() => native.plane_crystal_form_type_parse(text)) as PlaneCrystalFormType,
  compare: (a: PlaneCrystalFormType, b: PlaneCrystalFormType) =>
    call(() => native.plane_crystal_form_type_compare(a, b)),
});

/**
 * A type of crystal form of the line, by the name of its variant: the pedion, one point, or the
 * pinacoid, two; its text form is its name.
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/line_point_groups/enum.LineCrystalFormType.html |
 * LineCrystalFormType} of the crate.
 * @example
 * ```ts
 * import { LineCrystalFormType } from 'symcrys';
 *
 * const formType: LineCrystalFormType = 'Pinacoid';
 * LineCrystalFormType.faces(formType); // => 2
 * ```
 */
export type LineCrystalFormType = 'Pedion' | 'Pinacoid';

/** The functions of {@link LineCrystalFormType}, each the crate's. */
export const LineCrystalFormType: {
  /**
   * The 2 types, the pedion and the pinacoid.
   *
   * @example
   * ```ts
   * import { LineCrystalFormType } from 'symcrys';
   *
   * LineCrystalFormType.ALL; // => ['Pedion', 'Pinacoid']
   * ```
   */
  readonly ALL: readonly LineCrystalFormType[];
  /**
   * The names, in lower case, one per type.
   *
   * @throws TypeError where `x` is no `LineCrystalFormType`.
   * @example
   * ```ts
   * import { LineCrystalFormType } from 'symcrys';
   *
   * LineCrystalFormType.names('Pedion'); // => ['pedion']
   * ```
   */
  names(x: LineCrystalFormType): readonly string[];
  /**
   * The number of faces, points of the line.
   *
   * @throws TypeError where `x` is no `LineCrystalFormType`.
   * @example
   * ```ts
   * import { LineCrystalFormType } from 'symcrys';
   *
   * LineCrystalFormType.faces('Pedion'); // => 1
   * ```
   */
  faces(x: LineCrystalFormType): number;
  /**
   * The eigensymmetry of the type, a point group of the line.
   *
   * @throws TypeError where `x` is no `LineCrystalFormType`.
   * @example
   * ```ts
   * import { LineCrystalFormType } from 'symcrys';
   *
   * LineCrystalFormType.eigensymmetry('Pinacoid').toString(); // => 'm'
   * ```
   */
  eigensymmetry(x: LineCrystalFormType): LinePointGroup;
  /**
   * The text form, the key, which {@link LineCrystalFormType.parse} reads.
   *
   * @throws TypeError where `x` is no `LineCrystalFormType`.
   * @example
   * ```ts
   * import { LineCrystalFormType } from 'symcrys';
   *
   * LineCrystalFormType.format('Pinacoid'); // => 'pinacoid'
   * ```
   */
  format(x: LineCrystalFormType): string;
  /**
   * The type of its name, in any case, spaces around it allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { LineCrystalFormType } from 'symcrys';
   *
   * LineCrystalFormType.parse('Pedion'); // => 'Pedion'
   * ```
   */
  parse(text: string): LineCrystalFormType;
  /**
   * Compares two types in the order of {@link LineCrystalFormType.ALL}: -1, 0 or 1.
   *
   * @throws TypeError where `a` or `b` is no `LineCrystalFormType`.
   * @example
   * ```ts
   * import { LineCrystalFormType } from 'symcrys';
   *
   * LineCrystalFormType.compare('Pedion', 'Pinacoid'); // => -1
   * ```
   */
  compare(a: LineCrystalFormType, b: LineCrystalFormType): -1 | 0 | 1;
} = Object.freeze({
  ALL: members.LineCrystalFormType,
  names: (x: LineCrystalFormType) =>
    Object.freeze(call(() => native.line_crystal_form_type_names(x))),
  faces: (x: LineCrystalFormType) => call(() => native.line_crystal_form_type_faces(x)),
  eigensymmetry: (x: LineCrystalFormType) =>
    linePointGroupOf(call(() => native.line_crystal_form_type_eigensymmetry(x))),
  format: (x: LineCrystalFormType) => call(() => native.line_crystal_form_type_format(x)),
  parse: (text: string) =>
    call(() => native.line_crystal_form_type_parse(text)) as LineCrystalFormType,
  compare: (a: LineCrystalFormType, b: LineCrystalFormType) =>
    call(() => native.line_crystal_form_type_compare(a, b)),
});

/**
 * A property of a crystal class that is the question whether a time-even tensor is allowed, by
 * the name of its variant: pyroelectricity, the ferroaxial order, gyrotropy and piezoelectricity
 * (the classes that allow them: ITA 2016 Table 3.2.2.1, p. 738).
 *
 * @see {@link https://docs.rs/symcrys/latest/symcrys/enum.TensorProperty.html | TensorProperty}
 * of the crate.
 * @example
 * ```ts
 * import { CrystalClass, TensorProperty } from 'symcrys';
 *
 * const property: TensorProperty = 'Gyrotropic';
 * CrystalClass.of('432').allowsProperty(property); // => true
 * TensorProperty.format(property); // => 'gyrotropic'
 * ```
 */
export type TensorProperty = 'Pyroelectric' | 'Ferroaxial' | 'Gyrotropic' | 'Piezoelectric';

/** The functions of {@link TensorProperty}, each the crate's. */
export const TensorProperty: {
  /**
   * The 4 properties, in the order of the crate.
   *
   * @example
   * ```ts
   * import { TensorProperty } from 'symcrys';
   *
   * TensorProperty.ALL; // => ['Pyroelectric', 'Ferroaxial', 'Gyrotropic', 'Piezoelectric']
   * ```
   */
  readonly ALL: readonly TensorProperty[];
  /**
   * The text form, the name in lower case, which {@link TensorProperty.parse} reads.
   *
   * @throws TypeError where `x` is no `TensorProperty`.
   * @example
   * ```ts
   * import { TensorProperty } from 'symcrys';
   *
   * TensorProperty.format('Piezoelectric'); // => 'piezoelectric'
   * ```
   */
  format(x: TensorProperty): string;
  /**
   * The property of its name, in any case, spaces around it allowed.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * any other text.
   * @example
   * ```ts
   * import { TensorProperty } from 'symcrys';
   *
   * TensorProperty.parse('ferroaxial'); // => 'Ferroaxial'
   * ```
   */
  parse(text: string): TensorProperty;
  /**
   * The specification of the tensor of the property.
   *
   * @throws TypeError where `x` is no `TensorProperty`.
   * @example
   * ```ts
   * import { TensorProperty } from 'symcrys';
   *
   * // The piezoelectric d_ijk: polar, of rank 3, symmetric in j and k (ITC Vol. D § 1.1.4.10.3,
   * // p. 24).
   * const spec = TensorProperty.spec('Piezoelectric');
   * [spec.rank(), spec.kind(), spec.intrinsicSymmetry()]; // => ['Three', 'Polar', 'SymmetricLastPair']
   * ```
   */
  spec(x: TensorProperty): TensorSpec;
} = Object.freeze({
  ALL: members.TensorProperty,
  spec: (x: TensorProperty) => specOf(call(() => native.tensor_property_spec(x))),
  format: (x: TensorProperty) => call(() => native.tensor_property_format(x)),
  parse: (text: string) => call(() => native.tensor_property_parse(text)) as TensorProperty,
});

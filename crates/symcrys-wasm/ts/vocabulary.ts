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
 * A crystal system of space: the crystal classes that act on the same kinds of lattices.
 *
 * It belongs to a class, not to the axes or to the lattice of a crystal: `-3m` is trigonal on
 * hexagonal axes and on a hexagonal lattice too. {@link CrystalClass.crystalSystem} gives the
 * crystal system of a class. A string such as `'Trigonal'`; {@link CrystalSystem.parse} makes it
 * from its name, `trigonal`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families | Crystal systems and crystal families}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#classifications | Classifications}.
 *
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

/** The functions of {@link CrystalSystem}. */
export const CrystalSystem: {
  /**
   * The seven crystal systems, from triclinic to cubic.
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
   * The crystal family: the hexagonal one for the trigonal and the hexagonal crystal system, the
   * one of the same name for every other.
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
   * The lattice systems on whose lattices the classes of the system act: the hexagonal and the
   * rhombohedral one for the trigonal crystal system, the one of the same name for every other.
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
   * Compares two crystal systems in the order of {@link CrystalSystem.ALL}: -1, 0 or 1.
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
   * Writes the name in lower case, `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`,
   * `trigonal`, `hexagonal` or `cubic`, which {@link CrystalSystem.parse} reads.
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
   * Reads the name, such as `trigonal`, and `anorthic` for the triclinic system, in any case and
   * with white space around it.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that is none of its names.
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
 * A crystal family of space: the crystal systems whose classes share a lattice system.
 *
 * The trigonal and the hexagonal crystal system form the hexagonal crystal family, since trigonal
 * and hexagonal crystals can both have a hexagonal lattice; every other crystal family is one
 * crystal system. A string such as `'Hexagonal'`; {@link CrystalFamily.parse} makes it from its
 * name, `hexagonal`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families | Crystal systems and crystal families}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#classifications | Classifications}.
 *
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

/** The functions of {@link CrystalFamily}. */
export const CrystalFamily: {
  /**
   * The six crystal families, from triclinic to cubic.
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
   * The symbol, `a`, `m`, `o`, `t`, `h` or `c`, with which the symbols of its Bravais lattices
   * begin.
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
   * Compares two crystal families in the order of {@link CrystalFamily.ALL}: -1, 0 or 1.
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
   * Writes the name in lower case, `triclinic`, `monoclinic`, `orthorhombic`, `tetragonal`,
   * `hexagonal` or `cubic`, which {@link CrystalFamily.parse} reads.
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
   * Reads the name, such as `hexagonal`, and `anorthic` for the triclinic family, in any case and
   * with white space around it.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that is none of its names.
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
 * A crystal system of the plane: the plane point groups that act on the same kinds of lattices.
 *
 * {@link PlanePointGroup.crystalSystem} gives the crystal system of a plane point group,
 * {@link PlaneGroup.crystalSystem} that of a plane group. A string, `'Oblique'`, `'Rectangular'`,
 * `'Square'` or `'Hexagonal'`; {@link PlaneCrystalSystem.parse} makes it from its name,
 * `rectangular`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families | Crystal systems and crystal families}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#classifications | Classifications}.
 *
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

/** The functions of {@link PlaneCrystalSystem}. */
export const PlaneCrystalSystem: {
  /**
   * The four crystal systems of the plane, from oblique to hexagonal.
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
   * Compares two crystal systems in the order of {@link PlaneCrystalSystem.ALL}: -1, 0 or 1.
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
   * The crystal family, in the plane the one of the same name.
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
   * The lattice systems on whose lattices the groups of the system act: in the plane one, of the
   * same name.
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
   * Writes the name in lower case, `oblique`, `rectangular`, `square` or `hexagonal`, which
   * {@link PlaneCrystalSystem.parse} reads.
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
   * Reads the name, such as `rectangular`, in any case and with white space around it.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that is none of its names.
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
 * A crystal family of the plane, which is one crystal system of the same name.
 *
 * A string, `'Oblique'`, `'Rectangular'`, `'Square'` or `'Hexagonal'`;
 * {@link PlaneCrystalFamily.parse} makes it from its name, `rectangular`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/lattices.html#crystal-systems-and-crystal-families | Crystal systems and crystal families}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#classifications | Classifications}.
 *
 * @example
 * ```ts
 * import { PlaneCrystalFamily } from 'symcrys';
 *
 * const family: PlaneCrystalFamily = 'Rectangular';
 * PlaneCrystalFamily.compare(family, 'Hexagonal'); // => -1
 * ```
 */
export type PlaneCrystalFamily = 'Oblique' | 'Rectangular' | 'Square' | 'Hexagonal';

/** The functions of {@link PlaneCrystalFamily}. */
export const PlaneCrystalFamily: {
  /**
   * The four crystal families of the plane, from oblique to hexagonal.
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
   * The symbol, `m`, `o`, `t` or `h`, with which the symbols of its Bravais lattices begin.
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
   * Compares two crystal families in the order of {@link PlaneCrystalFamily.ALL}: -1, 0 or 1.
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
   * Writes the name in lower case, `oblique`, `rectangular`, `square` or `hexagonal`, which
   * {@link PlaneCrystalFamily.parse} reads.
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
   * Reads the name, such as `rectangular`, in any case and with white space around it;
   * `monoclinic`, `orthorhombic` and `tetragonal`, the names of the corresponding crystal families
   * of space, are read as oblique, rectangular and square.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that is none of its names.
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
 * The condition on the indices of a cubic form `{hhl}` that decides between two types: |h| < |l| or
 * |h| > |l|.
 *
 * In the class `m-3m`, `{hhl}` is a tetragon-trioctahedron for |h| < |l| and a trigon-trioctahedron
 * for |h| > |l|; in `-43m`, it is a trigon-tritetrahedron for |h| < |l| and a
 * tetragon-tritetrahedron for |h| > |l|. A string, `'HSmaller'` or `'HLarger'`;
 * {@link HhlCondition.parse} makes it from its text, `|h|<|l|`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/point-groups.html#types-of-crystal-forms | Types of crystal forms}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#crystal-forms | Crystal forms}.
 *
 * @example
 * ```ts
 * import { HhlCondition } from 'symcrys';
 *
 * const condition: HhlCondition = 'HSmaller';
 * HhlCondition.format(condition); // => '|h|<|l|'
 * ```
 */
export type HhlCondition = 'HSmaller' | 'HLarger';

/** The functions of {@link HhlCondition}. */
export const HhlCondition: {
  /**
   * The two conditions, |h| < |l| first.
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
   * Writes `|h|<|l|` or `|h|>|l|`, which {@link HhlCondition.parse} reads.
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
   * Reads `|h|<|l|` or `|h|>|l|`, white space anywhere.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that is neither of the two.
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
 * The symmetry of a type of crystal form as a figure of its own: that of a crystal class, or for
 * the pedion that of a cone, ∞m, and for the pinacoid that of a cylinder, ∞/mm.
 *
 * The `kind` of the object tells the three apart.
 *
 * Guide: {@link https://manganite.github.io/symcrys/point-groups.html#types-of-crystal-forms | Types of crystal forms}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#crystal-forms | Crystal forms}.
 *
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
 * `TypeError` for a class that is missing or no `CrystalClass`; any other value as it is, for the
 * native module to refuse. */
function eigensymmetryParts(x: unknown, operation: string): unknown {
  if (typeof x === 'object' && x !== null) {
    const { kind, crystalClass } = x as { kind?: unknown; crystalClass?: unknown };
    if (kind !== 'Class' && !('crystalClass' in x)) return x;
    return { ...x, crystalClass: String(keyArgument(crystalClass, CrystalClassType, 'crystalClass of x', operation)) };
  }
  return x;
}

/** The functions of {@link Eigensymmetry}. */
export const Eigensymmetry: {
  /**
   * Writes the symbol: that of the crystal class, `∞m` or `∞/mm`, which {@link Eigensymmetry.parse}
   * reads.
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
   * Reads the symbol of a crystal class, as {@link CrystalClass.of} reads it, or `∞m` or `∞/mm`.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that is none of these symbols.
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
   * Reads the JSON form, the object with the crystal class as its symbol.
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
 * One of the 47 types of crystal form, such as the cube or the tetragonal prism: the figure formed
 * by all the faces that the operations of a crystal class make from one face.
 *
 * A string such as `'TetragonalPrism'`; {@link CrystalFormType.parse} makes it from one of its
 * names, `tetragonal prism`.
 *
 * The literature has different names for the types; {@link CrystalFormType.format} writes the first
 * of those that the International Tables give.
 *
 * Guide: {@link https://manganite.github.io/symcrys/point-groups.html#types-of-crystal-forms | Types of crystal forms}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#crystal-forms | Crystal forms}.
 *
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

/** The functions of {@link CrystalFormType}. */
export const CrystalFormType: {
  /**
   * The 47 types, from those of triclinic to those of cubic crystals.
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
   * The English names of the type, in lower case, first the one that {@link CrystalFormType.format}
   * writes.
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
   * The number of faces of a form of the type.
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
   * The symmetry of a form of the type as a figure of its own, which can be higher than that of the
   * crystal: `m-3m` for the cube, also in a crystal of the class `23`.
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
   * The condition on the indices of a cubic form `{hhl}` that tells the type from another with as
   * many faces and the same symmetry; `undefined` for all types but the trigon- and the
   * tetragon-trioctahedron, the trigon- and the tetragon-tritetrahedron.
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
   * Writes the first of the names of the type, which {@link CrystalFormType.parse} reads.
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
   * Reads one of the names of the type, such as `tetragonal prism`, `cube` or `hexahedron`, in any
   * case and with white space around it, its words also joined by `-`; `pentagon-icositetrahedron`,
   * which {@link CrystalFormType.names} does not list, is read as pentagon-trioctahedron.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that is none of its names.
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
 * One of the 10 types of edge form of the plane, such as the square or the ditrigon: the figure
 * formed by all the edges that the operations of a plane point group make from one edge.
 *
 * A type is told by its number of edges and its symmetry. A string such as `'PairOfParallelEdges'`;
 * {@link PlaneCrystalFormType.parse} makes it from its name, `pair of parallel edges`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/point-groups.html#edge-forms-and-the-forms-of-the-line | Edge forms and the forms of the line}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#crystal-forms | Crystal forms}.
 *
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

/** The functions of {@link PlaneCrystalFormType}. */
export const PlaneCrystalFormType: {
  /**
   * The 10 types, from the single edge to the dihexagon.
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
   * The English names of the type, in lower case: one, such as `pair of parallel edges`.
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
   * The number of edges of a form of the type.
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
   * The symmetry of a form of the type as a figure of its own: `4mm` for the square, `3m` for the
   * ditrigon.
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
   * Writes the name of the type, which {@link PlaneCrystalFormType.parse} reads.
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
   * Reads the name, such as `pair of parallel edges`, in any case and with white space around it,
   * its words also joined by `-`.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that is none of its names.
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
 * One of the 2 types of crystal form of the line: the pedion, one point, or the pinacoid, two.
 *
 * The faces of a crystal of the line are points. The types are named after those of space with one
 * face and with two parallel ones, since they have no names of their own. A string, `'Pedion'` or
 * `'Pinacoid'`; {@link LineCrystalFormType.parse} makes it from its name, `pinacoid`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/point-groups.html#edge-forms-and-the-forms-of-the-line | Edge forms and the forms of the line}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#groups-of-one-dimension | Groups of one dimension}.
 *
 * @example
 * ```ts
 * import { LineCrystalFormType } from 'symcrys';
 *
 * const formType: LineCrystalFormType = 'Pinacoid';
 * LineCrystalFormType.faces(formType); // => 2
 * ```
 */
export type LineCrystalFormType = 'Pedion' | 'Pinacoid';

/** The functions of {@link LineCrystalFormType}. */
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
   * The names of the type, in lower case: one, `pedion` or `pinacoid`.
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
   * The number of faces, points of the line: 1 for the pedion, 2 for the pinacoid.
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
   * The symmetry of a form of the type as a figure of its own: `1` for the pedion, `m` for the
   * pinacoid.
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
   * Writes the name of the type, which {@link LineCrystalFormType.parse} reads.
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
   * Reads the name, `pedion` or `pinacoid`, in any case and with white space around it.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that is none of its names.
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
 * A property that a crystal has only if its symmetry leaves the tensor of the property different
 * from zero: pyroelectricity, ferroaxial order, gyrotropy (optical activity) or piezoelectricity.
 *
 * - `'Pyroelectric'`: a spontaneous electric polarization, which changes with the temperature, a
 *   polar vector;
 * - `'Ferroaxial'`: ferroaxial order, a net rotation of structural units about an axis, described by
 *   an axial vector, the axial toroidal moment;
 * - `'Gyrotropic'`: optical activity, the rotation of the plane of polarized light, described by the
 *   gyration tensor `g_ij`, axial, of rank 2 and symmetric;
 * - `'Piezoelectric'`: a polarization linear in the stress, `P_i = d_ijk T_jk`, a polar tensor of
 *   rank 3, symmetric in j and k. The susceptibility of second-harmonic generation is a tensor of
 *   the same kind, so that the same classes allow it, with a tensor of the same form.
 *
 * {@link CrystalClass.allowsProperty} answers whether a crystal class has it; how large the effect
 * is, symmetry does not say. The tensors of all four are time-even. A string;
 * {@link TensorProperty.parse} makes it from its name, `piezoelectric`.
 *
 * Guide: {@link https://manganite.github.io/symcrys/tensors.html#the-properties-that-a-group-allows | The properties that a group allows}.
 *
 * Conventions: {@link https://manganite.github.io/symcrys/conventions.html#named-properties | Named properties}.
 *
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

/** The functions of {@link TensorProperty}. */
export const TensorProperty: {
  /**
   * The 4 properties, by the rank of their tensors.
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
   * Writes the name in lower case, such as `piezoelectric`, which {@link TensorProperty.parse}
   * reads.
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
   * Reads the name, such as `piezoelectric`, in any case and with white space around it.
   *
   * @throws TypeError where `text` is no string; a {@link SymcrysError} of the kind `Parse` for
   * a text that is none of its names.
   * @example
   * ```ts
   * import { TensorProperty } from 'symcrys';
   *
   * TensorProperty.parse('ferroaxial'); // => 'Ferroaxial'
   * ```
   */
  parse(text: string): TensorProperty;
  /**
   * What kind of tensor describes the property: a polar vector for pyroelectricity, an axial vector
   * for ferroaxial order, an axial tensor of rank 2, symmetric, for gyrotropy, and a polar tensor
   * of rank 3, symmetric in its last two indices, for piezoelectricity.
   *
   * @throws TypeError where `x` is no `TensorProperty`.
   * @example
   * ```ts
   * import { TensorProperty } from 'symcrys';
   *
   * // The piezoelectric tensor d_ijk: polar, of rank 3, symmetric in j and k.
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

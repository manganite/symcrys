// The entry for browsers, bundlers and CDNs: it fetches the WebAssembly module next to the
// generated glue and initialises it by a top-level `await`, so that every function is
// synchronous once the import has resolved.

import init from '../pkg/symcrys_wasm.js';
import { initialise } from './tolerances.js';

await init();
initialise();

/**
 * Crystallographic symmetry in one, two and three dimensions, following the International Tables
 * for Crystallography.
 *
 * A group is named by its Hermann–Mauguin symbol, read as a key of its family,
 * `CrystalClass.of('m-3m')`; a setting of it ({@link Setting}) has its operations and answers what
 * follows from them: Wyckoff positions, site symmetry and orbits, symmetry elements, crystal forms
 * and the forms of property tensors. Operations in the basis of a lattice are exact, integer
 * matrices with fractions as translations.
 *
 * - The keys of the families: {@link CrystalClass}, the 32 crystal classes,
 *   {@link MagneticPointGroup}, the 122 magnetic point groups, {@link PlanePointGroup},
 *   {@link PlaneGroup} and {@link FriezeGroup}, the 10 point groups, 17 plane groups and 7 frieze
 *   groups of the plane, {@link LinePointGroup} and {@link LineGroup}, the 2 point groups and 2
 *   space groups of one dimension.
 * - Groups given by their operations: {@link AffineGroup} in the basis of a lattice,
 *   {@link CartesianGroup} as Cartesian matrices; the point group of a group with translations is a
 *   {@link PointGroupMap}.
 * - Operations: {@link SymOp}, without or with a translation, and {@link CartesianOp}.
 * - Directions and faces: {@link Uvw} and {@link Hkl}, with four indices {@link Uvtw} and
 *   {@link Hkil}; the crystal form of a face, all faces equivalent to it: {@link CrystalForm}.
 * - Positions: {@link WyckoffPosition}, {@link SiteSymmetry}, {@link OrbitEntry},
 *   {@link WyckoffDistance}, {@link SymmetryElement}, {@link AsymmetricUnit}.
 * - Changes of coordinates: {@link CoordinateChange}.
 * - Lattices: {@link CellParameters}, {@link LatticeBasis}, {@link BravaisLattice},
 *   {@link LatticeCell}.
 * - Property tensors: {@link TensorProperty} and {@link TensorSpec} say which tensor is asked,
 *   {@link TensorForm} is the answer, {@link Tensor} a tensor with its values.
 *
 * The space, rod and layer groups have no symbols and settings here; a space group can be given by
 * its operations.
 *
 * Matrices and vectors are arrays, of `number` in floating point and of {@link Rational} for
 * fractions. Where a function compares numbers in floating point, its option `tolerance` is
 * {@link EPSILON}, 10⁻⁵, unless it is given; {@link tolerances} holds the fixed bounds. A value that
 * symcrys refuses throws a {@link SymcrysError}, its `kind` the reason. Once the import has
 * resolved, every function is synchronous.
 *
 * The conventions, each with its source, are stated in {@link
 * https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md | the conventions of the
 * package}; those of the lattices and cells in its sections "Classifications", "Changes of
 * coordinates", "Cartesian frame" and "Metric of a cell".
 *
 * Guide: {@link https://manganite.github.io/symcrys/ | symcrys}.
 *
 * @example
 * ```ts
 * import { CrystalClass, Uvw } from 'symcrys';
 *
 * const group = CrystalClass.of('m-3m');
 * group.order(); // => 48
 * group.standardSetting().siteSymmetry(new Uvw(1, 1, 0)).multiplicity; // => 12
 * ```
 *
 * @packageDocumentation
 */
export * from './symcrys.js';
